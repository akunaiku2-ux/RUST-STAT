//! `purity pkg`: a portable package holds the program and the listed text files only (A.14.5,
//! D.7). Installer payloads join with the installer (P-036).

use std::collections::BTreeSet;
use std::path::Path;

use miniz_oxide::inflate::decompress_to_vec_with_limit;

use super::Check;

const PROGRAM: &str = "Nalar.exe";
const LISTED: [&str; 5] = [
    PROGRAM,
    "portable.mode",
    "LICENSE",
    "THIRD_PARTY_LICENSES.txt",
    "README-portable.txt",
];
/// Larger entries are rejected instead of decompressed.
const MAX_ENTRY: usize = 512 * 1024 * 1024;

/// (name, content); directories of a folder package end in `/`.
pub(crate) type Entries = Vec<(String, Vec<u8>)>;

pub fn check(path: &Path) -> Result<Check, String> {
    let entries = read_entries(path)?;
    Ok(inspect(&entries))
}

/// Reads bytes through the independent miniz-based reader so a writer can be checked without
/// relying on the zip crate that produced them.
pub(crate) fn read_entries(path: &Path) -> Result<Entries, String> {
    let name = path.display();
    if path.is_dir() {
        directory(path)
    } else {
        let data = std::fs::read(path).map_err(|error| format!("cannot read {name}: {error}"))?;
        zip_entries(&data).map_err(|error| format!("{name}: {error}"))
    }
}

fn inspect(entries: &[(String, Vec<u8>)]) -> Check {
    let mut check = Check::default();
    let mut seen = BTreeSet::new();
    for (name, content) in entries {
        let program = content.starts_with(b"MZ");
        let mut problems = Vec::new();
        if !seen.insert(name.as_str()) {
            problems.push("appears twice");
        }
        if !LISTED.contains(&name.as_str()) {
            problems.push("is not a listed package file");
        }
        if name == PROGRAM && !program {
            problems.push("is not a Windows program");
        }
        if name != PROGRAM && (program || content.starts_with(b"#!")) {
            problems.push("holds a program or script");
        }
        for problem in problems {
            check.problem(Some(name), format!("`{name}` {problem}"));
        }
        let size = content.len();
        check.details.push(format!("- `{name}` ({size} bytes)"));
    }
    for required in LISTED {
        if !seen.contains(required) {
            check.problem(None, format!("`{required}` is missing"));
        }
    }
    if let Some((_, marker)) = entries.iter().find(|(name, _)| name == "portable.mode")
        && !marker.is_empty()
    {
        check.problem(
            Some("portable.mode"),
            "`portable.mode` must be an empty marker file".to_string(),
        );
    }
    check
        .notes
        .push(format!("purity pkg: {} entries", entries.len()));
    check
}

fn directory(root: &Path) -> Result<Entries, String> {
    let failed = |error: std::io::Error| format!("cannot read {}: {error}", root.display());
    let mut entries = Vec::new();
    for item in std::fs::read_dir(root).map_err(failed)? {
        let item = item.map_err(failed)?;
        let name = item.file_name().to_string_lossy().into_owned();
        if item.path().is_dir() {
            entries.push((format!("{name}/"), Vec::new()));
        } else {
            entries.push((name, std::fs::read(item.path()).map_err(failed)?));
        }
    }
    entries.sort();
    Ok(entries)
}

/// The files of a zip archive as its central directory lists them.
fn zip_entries(data: &[u8]) -> Result<Entries, String> {
    // The end record is 22 bytes plus a comment of at most 65535 bytes.
    let end = (0..=data.len().saturating_sub(22))
        .rev()
        .take(65_536)
        .find(|&at| {
            data[at..].starts_with(b"PK\x05\x06")
                && u16_at(data, at + 20).is_ok_and(|comment| at + 22 + comment == data.len())
        })
        .ok_or("not a zip archive")?;
    let count = u16_at(data, end + 10)?;
    let size = u32_at(data, end + 12)?;
    let start = u32_at(data, end + 16)?;
    if count == 0xffff || size == 0xffff_ffff || start == 0xffff_ffff {
        return Err("zip64 is not supported".to_string());
    }
    if start.checked_add(size) != Some(end) {
        return Err("the central directory does not end the archive".to_string());
    }
    let mut entries = Vec::new();
    let mut at = start;
    for _ in 0..count {
        if bytes(data, at, 4)? != b"PK\x01\x02" {
            return Err("broken central directory".to_string());
        }
        let flags = u16_at(data, at + 8)?;
        let method = u16_at(data, at + 10)?;
        let compressed = u32_at(data, at + 20)?;
        let size = u32_at(data, at + 24)?;
        let name_len = u16_at(data, at + 28)?;
        let skip = u16_at(data, at + 30)? + u16_at(data, at + 32)?;
        let local = u32_at(data, at + 42)?;
        let raw_name = bytes(data, at + 46, name_len)?;
        let name = String::from_utf8(raw_name.to_vec())
            .map_err(|_| "an entry name is not UTF-8".to_string())?;
        if flags & 1 != 0 {
            return Err(format!("`{name}` is encrypted"));
        }
        // The local header must agree, so that no tool extracts another name.
        if bytes(data, local, 4)? != b"PK\x03\x04"
            || u16_at(data, local + 26)? != name_len
            || bytes(data, local + 30, name_len)? != raw_name
        {
            return Err(format!("`{name}` has a different local header"));
        }
        let content_at = local + 30 + name_len + u16_at(data, local + 28)?;
        let stored = bytes(data, content_at, compressed)?;
        let content = match method {
            0 => stored.to_vec(),
            8 if size <= MAX_ENTRY => decompress_to_vec_with_limit(stored, size)
                .map_err(|_| format!("`{name}` does not decompress"))?,
            _ => return Err(format!("`{name}` uses unsupported compression")),
        };
        if content.len() != size {
            return Err(format!("`{name}` has the wrong size"));
        }
        entries.push((name, content));
        at += 46 + name_len + skip;
    }
    Ok(entries)
}

fn bytes(data: &[u8], at: usize, len: usize) -> Result<&[u8], String> {
    at.checked_add(len)
        .and_then(|end| data.get(at..end))
        .ok_or_else(|| "truncated zip archive".to_string())
}

fn u16_at(data: &[u8], at: usize) -> Result<usize, String> {
    let value = bytes(data, at, 2)?;
    Ok(usize::from(u16::from_le_bytes([value[0], value[1]])))
}

fn u32_at(data: &[u8], at: usize) -> Result<usize, String> {
    let value = bytes(data, at, 4)?;
    Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]) as usize)
}

#[cfg(test)]
mod tests {
    use miniz_oxide::deflate::compress_to_vec;

    use super::*;

    /// A zip archive of (name, content, deflate).
    fn zip(files: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let (mut archive, mut central) = (Vec::new(), Vec::new());
        for (name, content, deflate) in files {
            let stored = if *deflate {
                compress_to_vec(content, 6)
            } else {
                content.to_vec()
            };
            let method: u16 = if *deflate { 8 } else { 0 };
            let local = archive.len() as u32;
            // Version, flags, method, time, date, CRC, sizes, name and extra lengths.
            let mut fields = Vec::new();
            for value in [20, 0, method, 0, 0] {
                fields.extend_from_slice(&value.to_le_bytes());
            }
            for value in [0, stored.len() as u32, content.len() as u32] {
                fields.extend_from_slice(&value.to_le_bytes());
            }
            fields.extend_from_slice(&(name.len() as u16).to_le_bytes());
            fields.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(b"PK\x03\x04");
            archive.extend_from_slice(&fields);
            archive.extend_from_slice(name.as_bytes());
            archive.extend_from_slice(&stored);
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&fields);
            // Comment length, disk, internal and external attributes.
            central.extend_from_slice(&[0; 10]);
            central.extend_from_slice(&local.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let start = archive.len() as u32;
        archive.extend_from_slice(&central);
        archive.extend_from_slice(b"PK\x05\x06\0\0\0\0");
        for _ in 0..2 {
            archive.extend_from_slice(&(files.len() as u16).to_le_bytes());
        }
        archive.extend_from_slice(&(central.len() as u32).to_le_bytes());
        archive.extend_from_slice(&start.to_le_bytes());
        archive.extend_from_slice(&[0; 2]);
        archive
    }

    fn problems(files: &[(&str, &[u8], bool)]) -> Vec<String> {
        let entries = zip_entries(&zip(files)).expect("zip");
        inspect(&entries)
            .findings
            .into_iter()
            .map(|finding| finding.message)
            .collect()
    }

    #[test]
    fn accepts_the_listed_files() {
        let program: &[u8] = b"MZ program program program";
        let found = problems(&[
            ("Nalar.exe", program, true),
            ("portable.mode", b"", false),
            ("LICENSE", b"Apache License", true),
            ("THIRD_PARTY_LICENSES.txt", b"MIT License", true),
            ("README-portable.txt", b"Run Nalar.exe", true),
        ]);
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn rejects_foreign_files_and_hidden_programs() {
        let found = problems(&[
            ("LICENSE", b"MZ\x90", true),
            ("evil.dll", b"MZ\x90", false),
            ("README-portable.txt", b"#!/bin/sh", false),
            ("sub/LICENSE", b"", false),
        ])
        .join("\n");
        for expected in [
            "`LICENSE` holds a program",
            "`evil.dll` is not a listed",
            "`README-portable.txt` holds a program",
            "`sub/LICENSE` is not a listed",
            "`Nalar.exe` is missing",
        ] {
            assert!(found.contains(expected), "{expected}: {found}");
        }
    }

    #[test]
    fn rejects_broken_and_deceptive_archives() {
        assert!(zip_entries(b"MZ").is_err());
        let mut archive = zip(&[("LICENSE", b"text", false)]);
        // Rename the entry in its local header only.
        archive[30] = b'X';
        assert!(zip_entries(&archive).unwrap_err().contains("local header"));
        let mut truncated = zip(&[("LICENSE", b"text", false)]);
        truncated.pop();
        assert!(zip_entries(&truncated).is_err());
    }

    #[test]
    fn reads_a_folder_package() {
        let dir = std::env::temp_dir().join(format!("xtask-pkg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("extra")).expect("dirs");
        std::fs::write(dir.join("Nalar.exe"), b"MZ").expect("write");
        for name in [
            "portable.mode",
            "LICENSE",
            "THIRD_PARTY_LICENSES.txt",
            "README-portable.txt",
        ] {
            std::fs::write(dir.join(name), b"text").expect("write");
        }
        std::fs::write(dir.join("portable.mode"), b"").expect("empty marker");
        let found = check(&dir).expect("check").findings;
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found.len(), 1, "{found:?}");
    }

    #[test]
    fn requires_every_listed_file_and_an_empty_marker() {
        let found = problems(&[("Nalar.exe", b"MZ", false), ("portable.mode", b"x", false)])
            .join("\n");
        for expected in [
            "`LICENSE` is missing",
            "`THIRD_PARTY_LICENSES.txt` is missing",
            "`README-portable.txt` is missing",
            "`portable.mode` must be an empty marker file",
        ] {
            assert!(found.contains(expected), "missing {expected}: {found}");
        }
    }
}
