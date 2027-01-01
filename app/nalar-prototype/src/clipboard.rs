//! Portable clipboard encoding shared by the native host and its fail-closed tests.
//!
//! CF_HTML offsets are byte offsets from the first byte of the clipboard allocation, not UTF-16
//! code-unit or Unicode-scalar offsets. Both encodings include their required trailing NUL.

use crate::model::ClipboardPayload;

const CF_HTML_HEADER: &str = "Version:0.9\r\n\
StartHTML:0000000000\r\n\
EndHTML:0000000000\r\n\
StartFragment:0000000000\r\n\
EndFragment:0000000000\r\n";
const DOCUMENT_PREFIX: &str = "<html><body><!--StartFragment-->";
const DOCUMENT_SUFFIX: &str = "<!--EndFragment--></body></html>";

pub fn unicode_text_bytes(text: &str) -> Result<Vec<u8>, String> {
    if text.contains('\0') {
        return Err("CF_UNICODETEXT cannot represent an interior NUL".to_owned());
    }
    let units =
        text.encode_utf16().count().checked_add(1).ok_or_else(|| {
            "CF_UNICODETEXT length overflows the native allocation size".to_owned()
        })?;
    let capacity = units
        .checked_mul(std::mem::size_of::<u16>())
        .ok_or_else(|| "CF_UNICODETEXT byte length overflows usize".to_owned())?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(capacity)
        .map_err(|error| format!("cannot allocate CF_UNICODETEXT buffer: {error}"))?;
    for unit in text.encode_utf16().chain(std::iter::once(0)) {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    Ok(bytes)
}

pub fn html_bytes(html: &str) -> Result<Vec<u8>, String> {
    if html.contains('\0') {
        return Err("CF_HTML cannot represent an interior NUL in this host".to_owned());
    }
    let start_html = CF_HTML_HEADER.len();
    let start_fragment = start_html
        .checked_add(DOCUMENT_PREFIX.len())
        .ok_or_else(|| "CF_HTML fragment offset overflows usize".to_owned())?;
    let end_fragment = start_fragment
        .checked_add(html.len())
        .ok_or_else(|| "CF_HTML fragment offset overflows usize".to_owned())?;
    let end_html = end_fragment
        .checked_add(DOCUMENT_SUFFIX.len())
        .ok_or_else(|| "CF_HTML document offset overflows usize".to_owned())?;
    for (name, offset) in [
        ("StartHTML", start_html),
        ("EndHTML", end_html),
        ("StartFragment", start_fragment),
        ("EndFragment", end_fragment),
    ] {
        if offset > 9_999_999_999 {
            return Err(format!(
                "CF_HTML {name} offset does not fit ten decimal digits"
            ));
        }
    }
    let header = format!(
        "Version:0.9\r\nStartHTML:{start_html:010}\r\nEndHTML:{end_html:010}\r\nStartFragment:{start_fragment:010}\r\nEndFragment:{end_fragment:010}\r\n"
    );
    debug_assert_eq!(header.len(), CF_HTML_HEADER.len());
    let capacity = end_html
        .checked_add(1)
        .ok_or_else(|| "CF_HTML byte length overflows usize".to_owned())?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(capacity)
        .map_err(|error| format!("cannot allocate CF_HTML buffer: {error}"))?;
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(DOCUMENT_PREFIX.as_bytes());
    bytes.extend_from_slice(html.as_bytes());
    bytes.extend_from_slice(DOCUMENT_SUFFIX.as_bytes());
    bytes.push(0);
    Ok(bytes)
}

pub fn encode_payload(payload: &ClipboardPayload) -> Result<(Vec<u8>, Vec<u8>), String> {
    Ok((
        unicode_text_bytes(&payload.text)?,
        html_bytes(&payload.html)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offset(header: &str, name: &str) -> usize {
        header
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name}:")))
            .expect("CF_HTML offset header")
            .parse()
            .expect("decimal CF_HTML offset")
    }

    #[test]
    fn cf_html_offsets_are_utf8_byte_offsets_and_include_the_fragment_markers() {
        let bytes = html_bytes("<table><tr><td>Aceh Ā</td></tr></table>").expect("encode CF_HTML");
        assert_eq!(bytes.last(), Some(&0));
        let text = std::str::from_utf8(&bytes[..bytes.len() - 1]).expect("UTF-8 CF_HTML");
        let header_end = text.find("<html>").expect("document start");
        let header = &text[..header_end];
        let start_html = offset(header, "StartHTML");
        let end_html = offset(header, "EndHTML");
        let start_fragment = offset(header, "StartFragment");
        let end_fragment = offset(header, "EndFragment");
        assert_eq!(start_html, header_end);
        assert_eq!(end_html, bytes.len() - 1);
        assert_eq!(&text[start_html..start_fragment], DOCUMENT_PREFIX);
        assert_eq!(
            &text[start_fragment..end_fragment],
            "<table><tr><td>Aceh Ā</td></tr></table>"
        );
        assert_eq!(&text[end_fragment..end_html], DOCUMENT_SUFFIX);
    }

    #[test]
    fn native_encodings_reject_interior_nul() {
        assert!(unicode_text_bytes("before\0after").is_err());
        assert!(html_bytes("<p>before\0after</p>").is_err());
        assert_eq!(
            unicode_text_bytes("A\u{10400}").expect("UTF-16LE"),
            [65, 0, 1, 216, 0, 220, 0, 0]
        );
    }
}
