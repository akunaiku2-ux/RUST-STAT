//! Minimal, deterministic Win32 `.res` packaging for Nalar's generated resources.
//!
//! The typed manifest and version payloads come from `win-resource-builder` without its `images`
//! feature. This module supplies the small missing piece: ordinal `.res` entries and PNG-backed
//! ICO images. It does not invoke a resource compiler and contains no unsafe code.

use std::error::Error;
use std::fmt::{Display, Formatter};

pub const RT_ICON: u16 = 3;
pub const RT_GROUP_ICON: u16 = 14;
pub const RT_VERSION: u16 = 16;
pub const RT_MANIFEST: u16 = 24;
pub const MOVEABLE: u16 = 0x0010;
pub const PURE: u16 = 0x0020;
pub const DISCARDABLE: u16 = 0x1000;
pub const LANGUAGE_NEUTRAL: u16 = 0;

const MAX_ICONS: usize = 256;
const HEADER_SIZE: u32 = 32;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resource {
    pub kind: u16,
    pub name: u16,
    pub language: u16,
    pub flags: u16,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceError {
    message: String,
}

impl ResourceError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for ResourceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for ResourceError {}

/// A collection that is encoded as one binary resource file.
#[derive(Default)]
pub struct ResourceFile {
    entries: Vec<Resource>,
}

impl ResourceFile {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn entries(&self) -> &[Resource] {
        &self.entries
    }

    /// Adds one ordinal resource, rejecting duplicate type/name/language keys.
    pub fn push(
        &mut self,
        kind: u16,
        name: u16,
        language: u16,
        flags: u16,
        data: &[u8],
    ) -> Result<(), ResourceError> {
        let entry = Resource {
            kind,
            name,
            language,
            flags,
            data: data.to_vec(),
        };
        validate(&entry)?;
        if self
            .entries
            .iter()
            .any(|existing| same_key(existing, &entry))
        {
            return Err(ResourceError::new(format!(
                "duplicate resource type {kind}, name {name}, language {language}"
            )));
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Adds every ICO image as `RT_ICON`, followed by its `RT_GROUP_ICON` directory.
    /// The operation is transactional: malformed input or a duplicate leaves `self` unchanged.
    pub fn add_icon(&mut self, ico: &[u8], language: u16) -> Result<usize, ResourceError> {
        if ico.get(..4) != Some(&[0, 0, 1, 0]) {
            return Err(ResourceError::new("invalid ICO header"));
        }
        let count = usize::from(read_u16(ico, 4)?);
        if count == 0 || count > MAX_ICONS {
            return Err(ResourceError::new("ICO image count is outside 1..=256"));
        }
        let directory_end = 6_usize
            .checked_add(
                count
                    .checked_mul(16)
                    .ok_or_else(|| ResourceError::new("ICO directory overflow"))?,
            )
            .ok_or_else(|| ResourceError::new("ICO directory overflow"))?;
        if directory_end > ico.len() {
            return Err(ResourceError::new("truncated ICO directory"));
        }

        let mut additions = ResourceFile::new();
        let mut group = Vec::with_capacity(6 + count * 14);
        group.extend_from_slice(&[0, 0, 1, 0]);
        group.extend_from_slice(&(count as u16).to_le_bytes());
        let mut ranges: Vec<(usize, usize)> = Vec::with_capacity(count);
        for index in 0..count {
            let at = 6 + index * 16;
            let entry = ico
                .get(at..at + 16)
                .ok_or_else(|| ResourceError::new("truncated ICO directory entry"))?;
            let length = u32::from_le_bytes(
                entry[8..12]
                    .try_into()
                    .map_err(|_| ResourceError::new("invalid ICO image length"))?,
            ) as usize;
            let offset = u32::from_le_bytes(
                entry[12..16]
                    .try_into()
                    .map_err(|_| ResourceError::new("invalid ICO image offset"))?,
            ) as usize;
            let end = offset
                .checked_add(length)
                .ok_or_else(|| ResourceError::new("ICO image range overflow"))?;
            if length == 0 || offset < directory_end || end > ico.len() {
                return Err(ResourceError::new(format!(
                    "ICO image {index} has an invalid range"
                )));
            }
            if ranges
                .iter()
                .any(|&(other_start, other_end)| offset < other_end && other_start < end)
            {
                return Err(ResourceError::new("ICO image ranges overlap"));
            }
            ranges.push((offset, end));
            let planes = u16::from_le_bytes([entry[4], entry[5]]);
            let bit_count = u16::from_le_bytes([entry[6], entry[7]]);
            if planes != 1 || bit_count == 0 {
                return Err(ResourceError::new(format!(
                    "ICO image {index} has invalid planes or bit count"
                )));
            }

            let id = u16::try_from(index + 1)
                .map_err(|_| ResourceError::new("ICO image identifier overflow"))?;
            additions.push(
                RT_ICON,
                id,
                language,
                MOVEABLE | DISCARDABLE,
                &ico[offset..end],
            )?;
            group.extend_from_slice(&entry[..12]);
            group.extend_from_slice(&id.to_le_bytes());
        }
        additions.push(
            RT_GROUP_ICON,
            1,
            language,
            MOVEABLE | PURE | DISCARDABLE,
            &group,
        )?;

        if self.entries.iter().any(|existing| {
            additions
                .entries
                .iter()
                .any(|addition| same_key(existing, addition))
        }) {
            return Err(ResourceError::new("icon resource key already exists"));
        }
        self.entries.extend(additions.entries);
        Ok(count)
    }

    /// Encodes the empty marker entry and all resources with DWORD-aligned payloads.
    pub fn to_res(&self) -> Result<Vec<u8>, ResourceError> {
        let mut output = Vec::new();
        write_header(&mut output, 0, 0, 0, 0, 0)?;
        for entry in &self.entries {
            validate(entry)?;
            if self
                .entries
                .iter()
                .filter(|other| same_key(other, entry))
                .count()
                != 1
            {
                return Err(ResourceError::new("duplicate resource key"));
            }
            write_header(
                &mut output,
                u32::try_from(entry.data.len())
                    .map_err(|_| ResourceError::new("resource exceeds 4 GiB"))?,
                entry.kind,
                entry.name,
                entry.language,
                entry.flags,
            )?;
            output.extend_from_slice(&entry.data);
            pad(&mut output);
        }
        Ok(output)
    }
}

fn same_key(left: &Resource, right: &Resource) -> bool {
    (left.kind, left.name, left.language) == (right.kind, right.name, right.language)
}

fn validate(entry: &Resource) -> Result<(), ResourceError> {
    if entry.kind == 0 || entry.name == 0 {
        return Err(ResourceError::new("resource type and name must be nonzero"));
    }
    u32::try_from(entry.data.len()).map_err(|_| ResourceError::new("resource exceeds 4 GiB"))?;
    Ok(())
}

fn write_header(
    output: &mut Vec<u8>,
    data_size: u32,
    kind: u16,
    name: u16,
    language: u16,
    flags: u16,
) -> Result<(), ResourceError> {
    if !output.len().is_multiple_of(4) {
        return Err(ResourceError::new("resource header is not DWORD-aligned"));
    }
    output.extend_from_slice(&data_size.to_le_bytes());
    output.extend_from_slice(&HEADER_SIZE.to_le_bytes());
    output.extend_from_slice(&0xFFFF_u16.to_le_bytes());
    output.extend_from_slice(&kind.to_le_bytes());
    output.extend_from_slice(&0xFFFF_u16.to_le_bytes());
    output.extend_from_slice(&name.to_le_bytes());
    output.extend_from_slice(&0_u32.to_le_bytes()); // DataVersion.
    output.extend_from_slice(&flags.to_le_bytes());
    output.extend_from_slice(&language.to_le_bytes());
    output.extend_from_slice(&0_u32.to_le_bytes()); // Version.
    output.extend_from_slice(&0_u32.to_le_bytes()); // Characteristics.
    Ok(())
}

fn pad(output: &mut Vec<u8>) {
    let padded = output.len().next_multiple_of(4);
    output.resize(padded, 0);
}

fn read_u16(data: &[u8], at: usize) -> Result<u16, ResourceError> {
    let bytes = data
        .get(at..at + 2)
        .ok_or_else(|| ResourceError::new("truncated 16-bit value"))?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// Converts the numeric core of a Cargo semantic version to three Windows version fields.
pub fn numeric_version(version: &str) -> Result<[u16; 3], ResourceError> {
    let core = version
        .split_once(['-', '+'])
        .map_or(version, |(core, _)| core);
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return Err(ResourceError::new(format!(
            "Cargo version {version:?} does not have three numeric components"
        )));
    }
    let mut fields = [0_u16; 3];
    for (field, part) in fields.iter_mut().zip(parts) {
        *field = part
            .parse::<u16>()
            .map_err(|_| ResourceError::new(format!("invalid Cargo version {version:?}")))?;
    }
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon(images: &[&[u8]]) -> Vec<u8> {
        let mut output = vec![0, 0, 1, 0];
        output.extend_from_slice(&(images.len() as u16).to_le_bytes());
        let mut offset = 6 + images.len() * 16;
        for (index, image) in images.iter().enumerate() {
            let size = if index == 0 { 16 } else { 32 };
            output.extend_from_slice(&[size, size, 0, 0]);
            output.extend_from_slice(&1_u16.to_le_bytes());
            output.extend_from_slice(&32_u16.to_le_bytes());
            output.extend_from_slice(&(image.len() as u32).to_le_bytes());
            output.extend_from_slice(&(offset as u32).to_le_bytes());
            offset += image.len();
        }
        for image in images {
            output.extend_from_slice(image);
        }
        output
    }

    #[test]
    fn writes_the_marker_and_aligned_ordinal_entries() {
        let mut file = ResourceFile::new();
        file.push(RT_MANIFEST, 1, 0, MOVEABLE | PURE, b"<a/>")
            .expect("manifest");
        let bytes = file.to_res().expect("resource file");
        assert_eq!(&bytes[..8], &[0, 0, 0, 0, 32, 0, 0, 0]);
        assert_eq!(&bytes[8..16], &[0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0]);
        assert_eq!(&bytes[32..36], &4_u32.to_le_bytes());
        assert_eq!(&bytes[36..40], &32_u32.to_le_bytes());
        assert_eq!(&bytes[40..44], &[0xFF, 0xFF, RT_MANIFEST as u8, 0]);
        assert_eq!(&bytes[64..68], b"<a/>");
        assert_eq!(bytes.len() % 4, 0);
        assert_eq!(bytes, file.to_res().expect("deterministic output"));
    }

    #[test]
    fn packages_icon_images_and_their_group() {
        let ico = icon(&[b"abc", b"defgh"]);
        let mut file = ResourceFile::new();
        assert_eq!(file.add_icon(&ico, 0x0409).expect("icon"), 2);
        let entries = file.entries();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].data, b"abc");
        assert_eq!(entries[1].data, b"defgh");
        assert_eq!((entries[0].kind, entries[0].name), (RT_ICON, 1));
        assert_eq!((entries[1].kind, entries[1].name), (RT_ICON, 2));
        let group = &entries[2];
        assert_eq!(
            (group.kind, group.name, group.language),
            (RT_GROUP_ICON, 1, 0x0409)
        );
        assert_eq!(group.data.len(), 6 + 2 * 14);
        assert_eq!(&group.data[..6], &[0, 0, 1, 0, 2, 0]);
        assert_eq!(&group.data[6..18], &ico[6..18]);
        assert_eq!(&group.data[18..20], &1_u16.to_le_bytes());
        assert_eq!(&group.data[20..32], &ico[22..34]);
        assert_eq!(&group.data[32..34], &2_u16.to_le_bytes());
        assert_eq!(file.to_res().expect("resource bytes").len() % 4, 0);
    }

    #[test]
    fn rejects_bad_icons_without_partial_insertion() {
        let mut file = ResourceFile::new();
        assert!(file.add_icon(b"not an icon", 0).is_err());
        assert!(file.entries().is_empty());
        let mut truncated = icon(&[b"abc"]);
        truncated.truncate(12);
        assert!(file.add_icon(&truncated, 0).is_err());
        assert!(file.entries().is_empty());
        let mut overlapping = icon(&[b"abc", b"def"]);
        let second_offset = 6 + 2 * 16 + 3;
        overlapping[6 + 16 + 12..6 + 16 + 16]
            .copy_from_slice(&(second_offset as u32).to_le_bytes());
        assert!(file.add_icon(&overlapping, 0).is_err());
        assert!(file.entries().is_empty());
    }

    #[test]
    fn reads_cargo_versions() {
        assert_eq!(numeric_version("1.2.3").expect("version"), [1, 2, 3]);
        assert_eq!(
            numeric_version("0.1.0-rc.1+build").expect("prerelease"),
            [0, 1, 0]
        );
        assert!(numeric_version("1.2").is_err());
        assert!(numeric_version("1.2.65536").is_err());
    }

    #[test]
    fn rejects_duplicate_resource_keys() {
        let mut file = ResourceFile::new();
        file.push(RT_VERSION, 1, 0, MOVEABLE | PURE, b"one")
            .expect("first");
        assert!(
            file.push(RT_VERSION, 1, 0, MOVEABLE | PURE, b"two")
                .is_err()
        );
        assert_eq!(file.entries().len(), 1);
        assert_eq!(file.entries()[0].data, b"one");
    }
}
