//! Deterministic PNG and ICO encoding for Nalar-generated artwork.
//!
//! PNG uses RGBA8, filter 0, and zlib stored (uncompressed) DEFLATE blocks. The matching decoder is
//! intentionally limited to that representation and exists for round-trip/artifact verification; it
//! is not a general PNG decoder. ICO entries contain those PNG images.

use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::RasterImage;

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
const MAX_STORED_BLOCK: usize = 65_535;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EncodeError {
    message: String,
}

impl EncodeError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for EncodeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for EncodeError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IcoEntry {
    pub width: u16,
    pub height: u16,
    pub planes: u16,
    pub bit_count: u16,
    pub png_offset: usize,
    pub png_length: usize,
}

/// Encodes straight-alpha RGBA as a deterministic PNG.
pub fn encode_png(image: &RasterImage) -> Result<Vec<u8>, EncodeError> {
    let mut raw = Vec::with_capacity(image.height() as usize * (1 + image.width() as usize * 4));
    for row in image.pixels().chunks_exact(image.width() as usize * 4) {
        raw.push(0); // PNG filter type None.
        raw.extend_from_slice(row);
    }
    let compressed = encode_zlib_stored(&raw);

    let mut output = Vec::new();
    output.extend_from_slice(PNG_SIGNATURE);
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&image.width().to_be_bytes());
    header.extend_from_slice(&image.height().to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]); // RGBA8, deflate, filter 0, no interlace.
    push_chunk(&mut output, b"IHDR", &header)?;
    push_chunk(&mut output, b"IDAT", &compressed)?;
    push_chunk(&mut output, b"IEND", &[])?;
    Ok(output)
}

/// Decodes only PNG images produced by `encode_png`, verifying chunk CRCs and zlib Adler-32.
pub fn decode_nalar_png(data: &[u8]) -> Result<RasterImage, EncodeError> {
    if data.get(..8) != Some(PNG_SIGNATURE) {
        return Err(EncodeError::new("invalid PNG signature"));
    }
    let mut cursor = 8_usize;
    let mut dimensions = None;
    let mut compressed = Vec::new();
    let mut ended = false;
    while cursor < data.len() {
        let length = read_u32(data, cursor)? as usize;
        let kind: &[u8; 4] = data
            .get(cursor + 4..cursor + 8)
            .and_then(|value| value.try_into().ok())
            .ok_or_else(|| EncodeError::new("truncated PNG chunk type"))?;
        let content_start = cursor + 8;
        let content_end = content_start
            .checked_add(length)
            .ok_or_else(|| EncodeError::new("PNG chunk length overflow"))?;
        let crc_end = content_end
            .checked_add(4)
            .ok_or_else(|| EncodeError::new("PNG chunk length overflow"))?;
        let content = data
            .get(content_start..content_end)
            .ok_or_else(|| EncodeError::new("truncated PNG chunk"))?;
        let expected_crc = read_u32(data, content_end)?;
        let actual_crc = crc32(data.get(cursor + 4..content_end).unwrap());
        if expected_crc != actual_crc {
            return Err(EncodeError::new("PNG chunk CRC mismatch"));
        }
        match kind {
            b"IHDR" => {
                if dimensions.is_some() || cursor != 8 || length != 13 {
                    return Err(EncodeError::new("invalid PNG IHDR"));
                }
                let width = read_u32(content, 0)?;
                let height = read_u32(content, 4)?;
                if content.get(8..13) != Some(&[8, 6, 0, 0, 0]) {
                    return Err(EncodeError::new(
                        "only non-interlaced RGBA8 PNG is supported",
                    ));
                }
                dimensions = Some((width, height));
            }
            b"IDAT" => {
                if dimensions.is_none() || ended {
                    return Err(EncodeError::new("PNG IDAT is out of order"));
                }
                compressed.extend_from_slice(content);
            }
            b"IEND" => {
                if length != 0 || dimensions.is_none() || compressed.is_empty() {
                    return Err(EncodeError::new("invalid PNG IEND"));
                }
                cursor = crc_end;
                ended = true;
                break;
            }
            _ => return Err(EncodeError::new("unsupported chunk in Nalar PNG")),
        }
        cursor = crc_end;
    }
    if !ended || cursor != data.len() {
        return Err(EncodeError::new("PNG must end immediately after IEND"));
    }
    let (width, height) = dimensions.ok_or_else(|| EncodeError::new("missing PNG IHDR"))?;
    let row_bytes = width as usize * 4;
    let expected_raw = height as usize * (row_bytes + 1);
    let raw = decode_zlib_stored(&compressed, expected_raw)?;
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for row in raw.chunks_exact(row_bytes + 1) {
        if row[0] != 0 {
            return Err(EncodeError::new("only PNG filter 0 is supported"));
        }
        pixels.extend_from_slice(&row[1..]);
    }
    RasterImage::new(width, height, pixels)
        .ok_or_else(|| EncodeError::new("decoded PNG has invalid dimensions"))
}

/// Encodes square RGBA images as PNG-backed ICO entries in the supplied order.
pub fn encode_ico(images: &[RasterImage]) -> Result<Vec<u8>, EncodeError> {
    if images.is_empty() || images.len() > 256 {
        return Err(EncodeError::new("ICO needs between 1 and 256 images"));
    }
    let mut encoded = Vec::with_capacity(images.len());
    for image in images {
        if image.width() != image.height() || image.width() == 0 || image.width() > 256 {
            return Err(EncodeError::new("ICO images must be square and in 1..=256"));
        }
        encoded.push(encode_png(image)?);
    }
    let directory_offset = 6_usize + images.len() * 16;
    let mut output = Vec::new();
    output.extend_from_slice(&[0, 0, 1, 0]);
    output.extend_from_slice(&(images.len() as u16).to_le_bytes());
    let mut payload_offset = directory_offset;
    for (image, png) in images.iter().zip(&encoded) {
        let dimension = if image.width() == 256 {
            0
        } else {
            image.width() as u8
        };
        output.extend_from_slice(&[dimension, dimension, 0, 0]);
        output.extend_from_slice(&1_u16.to_le_bytes());
        output.extend_from_slice(&32_u16.to_le_bytes());
        output.extend_from_slice(
            &u32::try_from(png.len())
                .map_err(|_| EncodeError::new("ICO image is too large"))?
                .to_le_bytes(),
        );
        output.extend_from_slice(
            &u32::try_from(payload_offset)
                .map_err(|_| EncodeError::new("ICO is too large"))?
                .to_le_bytes(),
        );
        payload_offset = payload_offset
            .checked_add(png.len())
            .ok_or_else(|| EncodeError::new("ICO length overflow"))?;
    }
    for png in encoded {
        output.extend_from_slice(&png);
    }
    Ok(output)
}

/// Validates an ICO header/directory and returns its PNG-backed image locations.
pub fn ico_entries(data: &[u8]) -> Result<Vec<IcoEntry>, EncodeError> {
    if data.get(..4) != Some(&[0, 0, 1, 0]) {
        return Err(EncodeError::new("invalid ICO header"));
    }
    let count = read_u16(data, 4)? as usize;
    if count == 0 || data.len() < 6 + count * 16 {
        return Err(EncodeError::new("invalid ICO directory length"));
    }
    let mut entries = Vec::with_capacity(count);
    for index in 0..count {
        let cursor = 6 + index * 16;
        let width = dimension(data[cursor])?;
        let height = dimension(data[cursor + 1])?;
        if width != height || data.get(cursor + 2..cursor + 4) != Some(&[0, 0]) {
            return Err(EncodeError::new(
                "ICO entries must be square with reserved bytes zero",
            ));
        }
        let planes = read_u16(data, cursor + 4)?;
        let bit_count = read_u16(data, cursor + 6)?;
        if planes != 1 || bit_count != 32 {
            return Err(EncodeError::new(
                "ICO entries must declare one 32-bpp plane",
            ));
        }
        let png_length = read_u32_le(data, cursor + 8)? as usize;
        let png_offset = read_u32_le(data, cursor + 12)? as usize;
        let end = png_offset
            .checked_add(png_length)
            .ok_or_else(|| EncodeError::new("ICO image range overflow"))?;
        let png = data
            .get(png_offset..end)
            .ok_or_else(|| EncodeError::new("ICO image range is out of bounds"))?;
        if png.get(..8) != Some(PNG_SIGNATURE) {
            return Err(EncodeError::new("ICO image is not PNG-backed"));
        }
        let ihdr_width = read_u32(png, 16)?;
        let ihdr_height = read_u32(png, 20)?;
        if ihdr_width != u32::from(width) || ihdr_height != u32::from(height) {
            return Err(EncodeError::new("ICO directory and PNG dimensions differ"));
        }
        entries.push(IcoEntry {
            width,
            height,
            planes,
            bit_count,
            png_offset,
            png_length,
        });
    }
    Ok(entries)
}

fn dimension(byte: u8) -> Result<u16, EncodeError> {
    if byte == 0 {
        Ok(256)
    } else {
        Ok(u16::from(byte))
    }
}

fn push_chunk(output: &mut Vec<u8>, kind: &[u8; 4], content: &[u8]) -> Result<(), EncodeError> {
    let length =
        u32::try_from(content.len()).map_err(|_| EncodeError::new("PNG chunk is too large"))?;
    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(kind);
    output.extend_from_slice(content);
    let crc = crc32(&output[output.len() - content.len() - 4..]);
    output.extend_from_slice(&crc.to_be_bytes());
    Ok(())
}

fn encode_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut output = vec![0x78, 0x01];
    let mut cursor = 0_usize;
    loop {
        let remaining = raw.len() - cursor;
        let length = remaining.min(MAX_STORED_BLOCK);
        let final_block = cursor + length == raw.len();
        output.push(u8::from(final_block));
        output.extend_from_slice(&(length as u16).to_le_bytes());
        output.extend_from_slice(&(!(length as u16)).to_le_bytes());
        output.extend_from_slice(&raw[cursor..cursor + length]);
        cursor += length;
        if final_block {
            break;
        }
    }
    output.extend_from_slice(&adler32(raw).to_be_bytes());
    output
}

fn decode_zlib_stored(data: &[u8], expected_length: usize) -> Result<Vec<u8>, EncodeError> {
    if data.len() < 6 {
        return Err(EncodeError::new("truncated zlib stream"));
    }
    let header = u16::from_be_bytes([data[0], data[1]]);
    if data[0] & 0x0f != 8 || data[0] >> 4 > 7 || !header.is_multiple_of(31) || data[1] & 0x20 != 0
    {
        return Err(EncodeError::new("unsupported zlib header"));
    }
    let payload_end = data.len() - 4;
    let payload = &data[2..payload_end];
    let mut cursor = 0_usize;
    let mut output = Vec::with_capacity(expected_length);
    loop {
        let header = *payload
            .get(cursor)
            .ok_or_else(|| EncodeError::new("truncated DEFLATE block"))?;
        cursor += 1;
        if header > 1 {
            return Err(EncodeError::new("only stored DEFLATE blocks are supported"));
        }
        let length = read_u16(payload, cursor)? as usize;
        let complement = read_u16(payload, cursor + 2)?;
        if complement != !(length as u16) {
            return Err(EncodeError::new("DEFLATE length complement mismatch"));
        }
        cursor += 4;
        let end = cursor
            .checked_add(length)
            .ok_or_else(|| EncodeError::new("DEFLATE length overflow"))?;
        let content = payload
            .get(cursor..end)
            .ok_or_else(|| EncodeError::new("truncated DEFLATE content"))?;
        if output.len() + content.len() > expected_length {
            return Err(EncodeError::new("DEFLATE output exceeds PNG dimensions"));
        }
        output.extend_from_slice(content);
        cursor = end;
        if header == 1 {
            break;
        }
    }
    if cursor != payload.len() || output.len() != expected_length {
        return Err(EncodeError::new("DEFLATE stream length mismatch"));
    }
    let expected_adler = read_u32(data, payload_end)?;
    if adler32(&output) != expected_adler {
        return Err(EncodeError::new("zlib Adler-32 mismatch"));
    }
    Ok(output)
}

fn read_u16(data: &[u8], offset: usize) -> Result<u16, EncodeError> {
    let bytes = data
        .get(offset..offset + 2)
        .ok_or_else(|| EncodeError::new("truncated u16"))?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Result<u32, EncodeError> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or_else(|| EncodeError::new("truncated u32"))?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn read_u32_le(data: &[u8], offset: usize) -> Result<u32, EncodeError> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or_else(|| EncodeError::new("truncated u32"))?;
    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn adler32(data: &[u8]) -> u32 {
    const MODULUS: u32 = 65_521;
    let mut a = 1_u32;
    let mut b = 0_u32;
    for byte in data {
        a = (a + u32::from(*byte)) % MODULUS;
        b = (b + a) % MODULUS;
    }
    (b << 16) | a
}

const fn make_crc_table() -> [u32; 256] {
    let mut table = [0_u32; 256];
    let mut index = 0_usize;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0_usize;
        while bit < 8 {
            value = if value & 1 != 0 {
                0xedb8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

const CRC_TABLE: [u32; 256] = make_crc_table();

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in data {
        let index = ((crc ^ u32::from(*byte)) & 0xff) as usize;
        crc = CRC_TABLE[index] ^ (crc >> 8);
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::{decode_nalar_png, encode_ico, encode_png, ico_entries};
    use crate::{RasterImage, Rgba};

    fn sample(width: u32, height: u32) -> RasterImage {
        let mut pixels = Vec::new();
        for y in 0..height {
            for x in 0..width {
                pixels.extend_from_slice(&[
                    x as u8,
                    y as u8,
                    (x + y) as u8,
                    ((x * 17 + y * 31) % 256) as u8,
                ]);
            }
        }
        RasterImage::new(width, height, pixels).unwrap()
    }

    #[test]
    fn png_round_trip_is_deterministic_and_checks_crc() {
        let image = sample(17, 13);
        let encoded = encode_png(&image).unwrap();
        assert_eq!(encoded, encode_png(&image).unwrap());
        assert_eq!(decode_nalar_png(&encoded).unwrap(), image);
        let mut damaged = encoded;
        let last = damaged.len() - 1;
        damaged[last] ^= 1;
        assert!(decode_nalar_png(&damaged).is_err());
    }

    #[test]
    fn stored_blocks_cross_the_65535_byte_boundary() {
        let image = sample(256, 256);
        let encoded = encode_png(&image).unwrap();
        assert_eq!(decode_nalar_png(&encoded).unwrap(), image);
    }

    #[test]
    fn ico_directory_and_every_embedded_png_round_trip() {
        let images = vec![
            RasterImage::solid(16, 16, Rgba::opaque(1, 2, 3)).unwrap(),
            RasterImage::solid(32, 32, Rgba::opaque(4, 5, 6)).unwrap(),
            sample(256, 256),
        ];
        let ico = encode_ico(&images).unwrap();
        let entries = ico_entries(&ico).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[2].width, 256);
        for (entry, expected) in entries.iter().zip(&images) {
            let png = &ico[entry.png_offset..entry.png_offset + entry.png_length];
            assert_eq!(&decode_nalar_png(png).unwrap(), expected);
        }
    }
}
