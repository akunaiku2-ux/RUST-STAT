//! Minimal, deterministic `VS_VERSION_INFO` encoder for Nalar's build-time metadata.
//!
//! Lengths are bytes except for text values, whose lengths are UTF-16 code units including the
//! trailing null. Every node starts DWORD-aligned and its recorded length excludes trailing padding.

use crate::res::{LANGUAGE_NEUTRAL, ResourceError, numeric_version};

const MAX_PACKAGE_VERSION_BYTES: usize = 255;
const FIXED_FILE_INFO_BYTES: u16 = 52;
const FILE_FLAG_MASK: u32 = 0x3F;
const VOS_NT_WINDOWS32: u32 = 0x0004_0004;
const VFT_APP: u32 = 1;
const UTF16_CODE_PAGE: u16 = 1200;

/// Encodes Nalar's product/file strings and numeric version from Cargo's semantic version.
pub fn encode(package_version: &str) -> Result<Vec<u8>, ResourceError> {
    if package_version.len() > MAX_PACKAGE_VERSION_BYTES || !package_version.is_ascii() {
        return Err(ResourceError::new(
            "Cargo package version must be at most 255 ASCII bytes",
        ));
    }
    let fields = numeric_version(package_version)?;
    let number = format!("{}.{}.{}.0", fields[0], fields[1], fields[2]);
    let strings = [
        (
            "Comments",
            format!("Cargo package version {package_version}"),
        ),
        ("CompanyName", "Nalar contributors".to_string()),
        (
            "FileDescription",
            "Nalar statistical desktop — Rust Windows hello".to_string(),
        ),
        ("FileVersion", number.clone()),
        ("InternalName", "Nalar".to_string()),
        (
            "LegalCopyright",
            "Copyright © 2026 Nalar contributors".to_string(),
        ),
        ("OriginalFilename", "Nalar.exe".to_string()),
        ("ProductName", "Nalar".to_string()),
        ("ProductVersion", number),
    ];
    for (key, value) in &strings {
        validate_text(key, value)?;
    }

    let mut output = Vec::with_capacity(1024);
    write_node(
        &mut output,
        "VS_VERSION_INFO",
        0,
        FIXED_FILE_INFO_BYTES,
        |out| {
            put_u32(out, 0xFEEF_04BD);
            put_u32(out, 0x0001_0000);
            write_version(out, fields);
            write_version(out, fields);
            put_u32(out, FILE_FLAG_MASK);
            put_u32(out, 0); // No debug/prerelease/private/special-build flags.
            put_u32(out, VOS_NT_WINDOWS32);
            put_u32(out, VFT_APP);
            put_u32(out, 0); // dwFileSubtype
            put_u32(out, 0); // dwFileDateMS
            put_u32(out, 0); // dwFileDateLS

            write_node(out, "StringFileInfo", 1, 0, |out| {
                let table = format!("{LANGUAGE_NEUTRAL:04X}04B0");
                write_node(out, &table, 1, 0, |out| {
                    for (key, value) in &strings {
                        write_text_node(out, key, value)?;
                    }
                    Ok(())
                })
            })?;
            write_node(out, "VarFileInfo", 1, 0, |out| {
                write_node(out, "Translation", 0, 4, |out| {
                    put_u16(out, LANGUAGE_NEUTRAL);
                    put_u16(out, UTF16_CODE_PAGE);
                    Ok(())
                })
            })?;
            Ok(())
        },
    )?;
    Ok(output)
}

fn validate_text(key: &str, value: &str) -> Result<(), ResourceError> {
    if value.is_empty() {
        return Err(ResourceError::new(format!("version string {key} is empty")));
    }
    if let Some(character) = value
        .chars()
        .find(|character| character.is_control() || is_bidi_control(*character))
    {
        return Err(ResourceError::new(format!(
            "version string {key} contains forbidden control {character:?}"
        )));
    }
    Ok(())
}

fn is_bidi_control(character: char) -> bool {
    matches!(character, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

fn write_version(output: &mut Vec<u8>, fields: [u16; 3]) {
    // FILEVERSION/PRODUCTVERSION are two DWORDs: major.minor, then patch.build (build is zero).
    put_u32(output, (u32::from(fields[0]) << 16) | u32::from(fields[1]));
    put_u32(output, u32::from(fields[2]) << 16);
}

fn write_text_node(output: &mut Vec<u8>, key: &str, value: &str) -> Result<(), ResourceError> {
    let units = value
        .encode_utf16()
        .count()
        .checked_add(1)
        .and_then(|units| u16::try_from(units).ok())
        .ok_or_else(|| ResourceError::new("version text is too long"))?;
    write_node(output, key, 1, units, |output| {
        put_utf16z(output, value);
        Ok(())
    })
}

fn write_node(
    output: &mut Vec<u8>,
    key: &str,
    node_type: u16,
    value_length: u16,
    body: impl FnOnce(&mut Vec<u8>) -> Result<(), ResourceError>,
) -> Result<(), ResourceError> {
    pad(output);
    let start = output.len();
    put_u16(output, 0); // wLength, patched after the body.
    put_u16(output, value_length);
    put_u16(output, node_type);
    put_utf16z(output, key);
    pad(output);
    body(output)?;
    let length = output
        .len()
        .checked_sub(start)
        .and_then(|length| u16::try_from(length).ok())
        .ok_or_else(|| ResourceError::new("version information exceeds 65535 bytes"))?;
    output[start..start + 2].copy_from_slice(&length.to_le_bytes());
    Ok(())
}

fn put_utf16z(output: &mut Vec<u8>, text: &str) {
    for unit in text.encode_utf16().chain([0]) {
        put_u16(output, unit);
    }
}

fn put_u16(output: &mut Vec<u8>, value: u16) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(output: &mut Vec<u8>, value: u32) {
    output.extend_from_slice(&value.to_le_bytes());
}

fn pad(output: &mut Vec<u8>) {
    let padded = output.len().next_multiple_of(4);
    output.resize(padded, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Node {
        length: usize,
        value_length: u16,
        kind: u16,
        key: String,
        value: Vec<u8>,
        children: Vec<Node>,
    }

    impl Node {
        fn child(&self, key: &str) -> &Self {
            self.children
                .iter()
                .find(|child| child.key == key)
                .unwrap_or_else(|| panic!("missing child {key}"))
        }

        fn text(&self) -> String {
            assert_eq!(self.kind, 1);
            let units: Vec<u16> = self
                .value
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            assert_eq!(units.last(), Some(&0));
            String::from_utf16(&units[..units.len() - 1]).expect("UTF-16 version text")
        }
    }

    fn word(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    }

    /// Independent bounded reader used only by tests; it does not call the encoder's helpers.
    fn parse_node(bytes: &[u8]) -> Node {
        let length = usize::from(word(bytes, 0));
        assert!(length >= 6 && length <= bytes.len());
        let value_length = word(bytes, 2);
        let kind = word(bytes, 4);
        let mut position = 6_usize;
        let mut key = Vec::new();
        loop {
            let unit = word(bytes, position);
            position += 2;
            if unit == 0 {
                break;
            }
            key.push(unit);
            assert!(position < length);
        }
        let key = String::from_utf16(&key).expect("UTF-16 node key");
        position = position.next_multiple_of(4);
        let value_size = if kind == 1 {
            usize::from(value_length) * 2
        } else {
            usize::from(value_length)
        };
        let value_end = position + value_size;
        assert!(value_end <= length);
        let value = bytes[position..value_end].to_vec();
        position = value_end.next_multiple_of(4);
        let mut children = Vec::new();
        while position < length {
            let child = parse_node(&bytes[position..length]);
            position = (position + child.length).next_multiple_of(4);
            children.push(child);
        }
        Node {
            length,
            value_length,
            kind,
            key,
            value,
            children,
        }
    }

    #[test]
    fn encodes_fixed_info_strings_translation_and_aligned_children() {
        let data = encode("1.2.3-rc.1+build").expect("version resource");
        let root = parse_node(&data);
        assert_eq!(root.length, data.len());
        assert_eq!(root.key, "VS_VERSION_INFO");
        assert_eq!((root.value_length, root.kind), (52, 0));
        assert_eq!(root.value.len(), 52);
        assert_eq!(&root.value[0..4], &[0xBD, 0x04, 0xEF, 0xFE]);
        assert_eq!(&root.value[4..8], &[0, 0, 1, 0]);
        // 1.2.3.0 as two little-endian DWORDs, for both file and product version.
        let numeric = [2, 0, 1, 0, 0, 0, 3, 0];
        assert_eq!(&root.value[8..16], &numeric);
        assert_eq!(&root.value[16..24], &numeric);

        let table = &root.child("StringFileInfo").children[0];
        assert_eq!(table.key, "000004B0");
        let strings: Vec<(String, String)> = table
            .children
            .iter()
            .map(|node| (node.key.clone(), node.text()))
            .collect();
        for (key, value) in [
            ("FileVersion", "1.2.3.0"),
            ("ProductVersion", "1.2.3.0"),
            ("ProductName", "Nalar"),
            ("OriginalFilename", "Nalar.exe"),
            ("CompanyName", "Nalar contributors"),
            ("InternalName", "Nalar"),
        ] {
            assert!(
                strings
                    .iter()
                    .any(|(candidate, text)| candidate == key && text == value),
                "missing {key}={value}"
            );
        }
        let translation = root.child("VarFileInfo").child("Translation");
        assert_eq!((translation.value_length, translation.kind), (4, 0));
        assert_eq!(translation.value, [0, 0, 0xB0, 0x04]);
    }

    #[test]
    fn encoding_is_deterministic_and_rejects_invalid_input() {
        assert_eq!(
            encode("0.1.0").expect("first encoding"),
            encode("0.1.0").expect("second encoding")
        );
        assert!(encode("1.2").is_err());
        assert!(encode("1.2.65536").is_err());
        assert!(encode("1.2.3-\n").is_err());
        assert!(encode(&"1".repeat(256)).is_err());
        assert!(encode("1.2.3-\u{202E}").is_err());
    }
}
