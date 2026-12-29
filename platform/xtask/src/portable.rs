//! `cargo xtask portable`: assemble and independently inspect the five-file D.7 package.
//!
//! The zip crate writes the archive; the separate miniz-based `purity pkg` reader checks its
//! central directory, entry names, order and exact bytes. No installer or extracted script is used.

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::ci;
use crate::purity::pkg;
use crate::report::{self, Finding, Level, Step};

const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];
const ENTRY_NAMES: [&str; 5] = [
    "Nalar.exe",
    "portable.mode",
    "LICENSE",
    "THIRD_PARTY_LICENSES.txt",
    "README-portable.txt",
];
const USAGE: &str = "usage: cargo xtask portable --target <windows-triple> --channel <nightly|development> [--exe <file>] [--notices <file>] [--output-dir <dir>]";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Channel {
    Nightly,
    Development,
}

impl Channel {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "nightly" => Ok(Self::Nightly),
            "development" => Ok(Self::Development),
            _ => Err(format!("unsupported package channel `{value}`")),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Nightly => "nightly",
            Self::Development => "development",
        }
    }
}

#[derive(Debug)]
struct Options {
    target: String,
    channel: Channel,
    executable: PathBuf,
    notices: PathBuf,
    output: PathBuf,
}

impl Options {
    fn parse(args: &[&str], root: &Path) -> Result<Self, String> {
        let mut target = None;
        let mut channel = None;
        let mut executable = None;
        let mut notices = None;
        let mut output = None;
        let mut arguments = args.iter();
        while let Some(argument) = arguments.next() {
            let value = arguments
                .next()
                .ok_or_else(|| format!("{argument} needs a value"))?;
            match *argument {
                "--target" => target = Some((*value).to_string()),
                "--channel" => channel = Some(Channel::parse(value)?),
                "--exe" => executable = Some(PathBuf::from(value)),
                "--notices" => notices = Some(PathBuf::from(value)),
                "--output-dir" => output = Some(PathBuf::from(value)),
                _ => {
                    return Err(format!(
                        "unknown `cargo xtask portable` argument: {argument}"
                    ));
                }
            }
        }
        let target = target.ok_or_else(|| USAGE.to_string())?;
        if !TARGETS.contains(&target.as_str()) {
            return Err(format!(
                "unsupported target {target}; expected one of {}",
                TARGETS.join(", ")
            ));
        }
        let channel = channel.ok_or_else(|| USAGE.to_string())?;
        let dist = root.join("target/dist").join(&target);
        Ok(Self {
            executable: executable.unwrap_or_else(|| dist.join("Nalar.exe")),
            notices: notices.unwrap_or_else(|| dist.join("THIRD_PARTY_LICENSES.txt")),
            output: output.unwrap_or(dist),
            target,
            channel,
        })
    }

    fn architecture(&self) -> &'static str {
        if self.target.starts_with("aarch64") {
            "arm64"
        } else {
            "x64"
        }
    }

    fn stem(&self) -> String {
        format!(
            "Nalar-{}-win-{}",
            self.channel.as_str(),
            self.architecture()
        )
    }
}

pub fn run(args: &[&str]) -> Result<ExitCode, String> {
    let root = ci::workspace_root();
    let options = Options::parse(args, &root)?;
    let step = package_step(&root, &options);
    Ok(report::publish("portable", &[step]))
}

fn package_step(root: &Path, options: &Options) -> Step {
    let started = Instant::now();
    let result = write_and_verify(root, options);
    let (success, findings, notes, tail) = match result {
        Ok(notes) => (true, Vec::new(), notes, Vec::new()),
        Err(message) => (
            false,
            vec![Finding {
                level: Level::Error,
                tool: "portable",
                code: None,
                message: message.clone(),
                file: None,
                line: None,
            }],
            Vec::new(),
            vec![message],
        ),
    };
    Step {
        name: "portable package and independent reader",
        command: format!(
            "cargo xtask portable --target {} --channel {}",
            options.target,
            options.channel.as_str()
        ),
        success,
        duration: started.elapsed(),
        findings,
        notes,
        tail,
    }
}

fn write_and_verify(root: &Path, options: &Options) -> Result<Vec<String>, String> {
    let inputs = Inputs::read(root, options)?;
    let stem = options.stem();
    let executable_path = options.output.join(format!("{stem}.exe"));
    let archive_path = options.output.join(format!("{stem}-portable.zip"));
    std::fs::create_dir_all(&options.output).map_err(|error| {
        format!(
            "cannot create package directory {}: {error}",
            options.output.display()
        )
    })?;
    std::fs::write(&executable_path, &inputs.executable)
        .map_err(|error| format!("cannot write {}: {error}", executable_path.display()))?;
    write_archive(&archive_path, &inputs.entries())?;

    // This read deliberately does not use zip::ZipArchive. It parses the central directory and
    // decompresses with miniz_oxide through the pre-existing independent purity reader.
    let found = pkg::read_entries(&archive_path)?;
    let expected: Vec<(String, Vec<u8>)> = inputs
        .entries()
        .into_iter()
        .map(|(name, bytes)| (name.to_string(), bytes.to_vec()))
        .collect();
    if found != expected {
        return Err(format!(
            "independent reader returned different entries or bytes for {}",
            archive_path.display()
        ));
    }
    let check = pkg::check(&archive_path)?;
    if !check.findings.is_empty() {
        let messages = check
            .findings
            .iter()
            .map(|finding| finding.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!(
            "purity pkg rejected {}: {messages}",
            archive_path.display()
        ));
    }
    if std::fs::read(&executable_path).map_err(|error| error.to_string())? != inputs.executable {
        return Err("standalone executable differs from the executable inside the ZIP".to_string());
    }
    Ok(vec![
        format!(
            "standalone: {} ({} bytes)",
            executable_path.display(),
            inputs.executable.len()
        ),
        format!(
            "ZIP: {} ({} bytes)",
            archive_path.display(),
            std::fs::metadata(&archive_path)
                .map_err(|error| error.to_string())?
                .len()
        ),
        "independent reader: exact five entries, stable order, empty marker and identical bytes"
            .to_string(),
    ])
}

struct Inputs {
    executable: Vec<u8>,
    license: Vec<u8>,
    notices: Vec<u8>,
    readme: Vec<u8>,
}

impl Inputs {
    fn read(root: &Path, options: &Options) -> Result<Self, String> {
        let read = |path: &Path| {
            std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
        };
        let inputs = Self {
            executable: read(&options.executable)?,
            license: read(&root.join("LICENSE"))?,
            notices: read(&options.notices)?,
            readme: readme().as_bytes().to_vec(),
        };
        if !inputs.executable.starts_with(b"MZ") {
            return Err(format!(
                "{} is not a Windows PE executable",
                options.executable.display()
            ));
        }
        let notices = std::str::from_utf8(&inputs.notices)
            .map_err(|error| format!("third-party notices are not UTF-8: {error}"))?;
        validate_notices(notices)?;
        Ok(inputs)
    }

    fn entries(&self) -> Vec<(&str, &[u8])> {
        vec![
            (ENTRY_NAMES[0], &self.executable),
            (ENTRY_NAMES[1], b""),
            (ENTRY_NAMES[2], &self.license),
            (ENTRY_NAMES[3], &self.notices),
            (ENTRY_NAMES[4], &self.readme),
        ]
    }
}

pub(crate) fn validate_notices(notices: &str) -> Result<(), String> {
    for required in [
        "Fluent System Icons",
        "Inter wordmark outlines",
        "MIT License",
        "SIL OPEN FONT LICENSE Version 1.1",
        "acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331",
        "353b61b9f4430d5f420d56605a6e7993e0941470",
    ] {
        if !notices.contains(required) {
            return Err(format!("third-party notices lack `{required}`"));
        }
    }
    let uppercase = notices.to_ascii_uppercase();
    for placeholder in [
        "TODO",
        "TBD",
        "PLACEHOLDER",
        "LICENSE UNKNOWN",
        "LICENSE: UNKNOWN",
    ] {
        if uppercase.contains(placeholder) {
            return Err(format!(
                "third-party notices contain placeholder `{placeholder}`"
            ));
        }
    }
    Ok(())
}

fn write_archive(path: &Path, entries: &[(&str, &[u8])]) -> Result<(), String> {
    if entries.len() != ENTRY_NAMES.len()
        || !entries
            .iter()
            .map(|(name, _)| *name)
            .eq(ENTRY_NAMES.iter().copied())
    {
        return Err(
            "portable writer requires the exact five D.7 entries in canonical order".to_string(),
        );
    }
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9))
        .last_modified_time(DateTime::default())
        .unix_permissions(0o644)
        .large_file(false);
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        archive
            .start_file(*name, options)
            .map_err(|error| format!("cannot start ZIP entry {name}: {error}"))?;
        archive
            .write_all(bytes)
            .map_err(|error| format!("cannot write ZIP entry {name}: {error}"))?;
    }
    let bytes = archive
        .finish()
        .map_err(|error| format!("cannot finish ZIP archive: {error}"))?
        .into_inner();
    std::fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn readme() -> &'static str {
    r#"NALAR NIGHTLY / DEVELOPMENT — PORTABLE WINDOWS HALO
============================================================

INDONESIA

Jalankan Nalar.exe langsung dari folder hasil ekstraksi. Tidak ada installer,
Visual C++ Redistributable, .NET, atau DLL pendamping yang dipasang oleh paket ini.
Berkas portable.mode yang kosong di samping Nalar.exe mengaktifkan mode portabel.
Pada berkas EXE tunggal tanpa penanda, jalankan `Nalar.exe --portable` untuk mode
yang sama. Argumen lain tidak diterima oleh halo saat ini.

Seluruh data aplikasi berada di folder NalarData di samping Nalar.exe. Tanpa
penanda atau argumen tersebut, mode standar memakai %APPDATA%\Nalar untuk
pengaturan dan %LOCALAPPDATA%\Nalar untuk state lokal. Jika NalarData tidak dapat
ditulis, aplikasi menampilkan peringatan dan kembali ke mode standar; periksa
lokasi aktif pada laporan runtime.json.

Untuk menghapus mode portabel, tutup Nalar lalu hapus folder hasil ekstraksi,
termasuk NalarData. Untuk menghapus data mode standar, tutup Nalar lalu hapus
%APPDATA%\Nalar dan %LOCALAPPDATA%\Nalar hanya jika Anda memang ingin menghapus
pengaturan dan data tersebut. Paket ini tidak membuat entri registri.

Cocokkan SHA-256 unduhan dengan SHA256SUMS sebelum menjalankan. Berkas belum
ditandatangani; peringatan SmartScreen harus ditangani sesuai docs/TESTING.md.

ENGLISH

Run Nalar.exe directly from the extracted folder. This package does not install
an installer, Visual C++ Redistributable, .NET, or companion DLLs. The empty
portable.mode file beside Nalar.exe selects portable mode. For a standalone EXE
without that marker, run `Nalar.exe --portable`. Other arguments are not accepted
by the current halo.

All application data stays in NalarData beside Nalar.exe. Without the marker or
argument, standard mode uses %APPDATA%\Nalar for settings and
%LOCALAPPDATA%\Nalar for local state. If NalarData is unwritable, Nalar shows a
clear warning and falls back to standard mode; inspect runtime.json for the
active location.

To remove portable mode, close Nalar and delete the extracted folder, including
NalarData. To remove standard data, close Nalar and delete %APPDATA%\Nalar and
%LOCALAPPDATA%\Nalar only when you intend to erase those settings and data.
This package creates no registry entries.

Verify the download's SHA-256 against SHA256SUMS before running it. The binary
is unsigned; handle SmartScreen warnings according to docs/TESTING.md.

CURRENT SCOPE / CAKUPAN SAAT INI

This is the Windows hello halo, not the completed statistical application.
Settings/About pages, Help diagnostics, statistical methods, installer, winget,
stable releases and code signing remain separate tasks. The window title and
runtime JSON carry the build identity. Full third-party notices are in
THIRD_PARTY_LICENSES.txt; Nalar's Apache-2.0 license is in LICENSE.

Ini adalah halo hello Windows, bukan aplikasi statistik yang sudah lengkap.
Halaman Settings/About, diagnostik Bantuan, metode statistik, installer, winget,
rilis stabil, dan penandatanganan kode tetap menjadi tugas terpisah. Judul jendela
dan JSON runtime memuat identitas build. Notice pihak ketiga lengkap ada di
THIRD_PARTY_LICENSES.txt; lisensi Apache-2.0 Nalar ada di LICENSE.
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("xtask-portable-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch directory");
        root
    }

    fn options(root: &Path) -> Options {
        Options::parse(&["--target", TARGETS[0], "--channel", "nightly"], root)
            .expect("valid options")
    }

    #[test]
    fn parses_canonical_names_and_rejects_ambiguous_requests() {
        let root = scratch("options");
        let options = options(&root);
        assert_eq!(options.stem(), "Nalar-nightly-win-x64");
        assert!(Options::parse(&["--target", "linux", "--channel", "nightly"], &root).is_err());
        assert!(Options::parse(&["--target", TARGETS[0]], &root).is_err());
        assert!(Options::parse(&["--target"], &root).is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn writer_is_deterministic_and_independent_reader_returns_exact_bytes() {
        let root = scratch("round-trip");
        let dist = root.join("target/dist").join(TARGETS[0]);
        std::fs::create_dir_all(&dist).expect("dist");
        std::fs::write(root.join("LICENSE"), b"Apache License 2.0").expect("license");
        std::fs::write(dist.join("Nalar.exe"), b"MZ\x90test executable").expect("exe");
        std::fs::write(
            dist.join("THIRD_PARTY_LICENSES.txt"),
            "Fluent System Icons\nacc9fdaa5aa29883ff9acf9b5c944c18d2eb7331\nMIT License\nInter wordmark outlines\n353b61b9f4430d5f420d56605a6e7993e0941470\nSIL OPEN FONT LICENSE Version 1.1",
        )
        .expect("notices");
        let options = options(&root);
        write_and_verify(&root, &options).expect("package round trip");
        let archive = options.output.join("Nalar-nightly-win-x64-portable.zip");
        let first = std::fs::read(&archive).expect("first archive");
        write_and_verify(&root, &options).expect("second package round trip");
        assert_eq!(std::fs::read(&archive).expect("second archive"), first);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_placeholder_or_incomplete_notices() {
        assert!(validate_notices("TODO").is_err());
        assert!(validate_notices("Fluent System Icons").is_err());
    }
}
