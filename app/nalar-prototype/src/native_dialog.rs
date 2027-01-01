//! Native Windows common-dialog adapter. File bytes are deliberately left to the host worker.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt as _;
use std::path::PathBuf;

use windows_sys::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, GetOpenFileNameW, OFN_DONTADDTORECENT, OFN_EXPLORER,
    OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

use crate::native_window::owner_hwnd;

pub const DIALOG_TITLE: &str = "Buka berkas data Nalar / Open Nalar data file";
const FILE_BUFFER_UNITS: usize = 32_768;

fn wide_null(value: &str) -> Vec<u16> {
    debug_assert!(!value.contains('\0'));
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn file_filter() -> Vec<u16> {
    let mut filter = Vec::new();
    for (label, pattern) in [
        ("Berkas teks / Text files", "*.txt;*.csv;*.tsv"),
        ("Semua berkas / All files", "*.*"),
    ] {
        filter.extend(label.encode_utf16());
        filter.push(0);
        filter.extend(pattern.encode_utf16());
        filter.push(0);
    }
    filter.push(0);
    filter
}

fn path_from_buffer(buffer: &[u16]) -> Result<PathBuf, String> {
    let length = buffer
        .iter()
        .position(|unit| *unit == 0)
        .ok_or_else(|| "GetOpenFileNameW returned an unterminated path".to_owned())?;
    if length == 0 {
        return Err("GetOpenFileNameW returned an empty path".to_owned());
    }
    let path = PathBuf::from(OsString::from_wide(&buffer[..length]));
    if !path.is_absolute() {
        return Err(format!(
            "GetOpenFileNameW returned a non-absolute path: {}",
            path.display()
        ));
    }
    Ok(path)
}

pub fn open_file(owner: usize) -> Result<Option<PathBuf>, String> {
    let owner = owner_hwnd(owner)?;
    let filter = file_filter();
    let title = wide_null(DIALOG_TITLE);
    let mut file = vec![0u16; FILE_BUFFER_UNITS];
    let mut dialog = OPENFILENAMEW {
        lStructSize: u32::try_from(std::mem::size_of::<OPENFILENAMEW>())
            .map_err(|_| "OPENFILENAMEW size exceeds u32".to_owned())?,
        hwndOwner: owner,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: u32::try_from(file.len())
            .map_err(|_| "dialog path buffer length exceeds u32".to_owned())?,
        lpstrTitle: title.as_ptr(),
        Flags: OFN_EXPLORER
            | OFN_FILEMUSTEXIST
            | OFN_PATHMUSTEXIST
            | OFN_NOCHANGEDIR
            | OFN_HIDEREADONLY
            | OFN_DONTADDTORECENT,
        ..OPENFILENAMEW::default()
    };
    // SAFETY: dialog points to a writable OPENFILENAMEW with the exact struct size. Filter/title are
    // NUL-terminated and file is writable for nMaxFile units; all buffers outlive the modal call.
    let opened = unsafe { GetOpenFileNameW(&mut dialog) };
    if opened == 0 {
        // SAFETY: CommDlgExtendedError takes no arguments and must be read immediately after failure.
        let error = unsafe { CommDlgExtendedError() };
        if error == 0 {
            return Ok(None);
        }
        return Err(format!(
            "GetOpenFileNameW failed with common-dialog error {error}"
        ));
    }
    path_from_buffer(&file).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_is_a_double_nul_terminated_pair_list() {
        let filter = file_filter();
        assert_eq!(&filter[filter.len() - 2..], &[0, 0]);
        let text = OsString::from_wide(&filter[..filter.len() - 1])
            .to_string_lossy()
            .into_owned();
        assert!(text.contains("Berkas teks / Text files\0*.txt;*.csv;*.tsv\0"));
        assert!(text.contains("Semua berkas / All files\0*.*\0"));
    }

    #[test]
    fn returned_path_is_utf16_absolute_and_bounded() {
        let mut buffer = wide_null(r"C:\data\input.txt");
        buffer.resize(FILE_BUFFER_UNITS, 0);
        assert_eq!(
            path_from_buffer(&buffer).expect("absolute dialog path"),
            PathBuf::from(r"C:\data\input.txt")
        );
        assert!(path_from_buffer(&[0; 8]).is_err());
        assert!(path_from_buffer(&wide_null(r"relative\input.txt")).is_err());
        assert!(path_from_buffer(&[1, 2, 3]).is_err());
    }
}
