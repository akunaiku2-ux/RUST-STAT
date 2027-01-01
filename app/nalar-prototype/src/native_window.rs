//! Shared validation for native Windows services that require the real eframe owner HWND.

use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowThreadProcessId, IsWindow};

pub fn owner_from_frame(frame: &eframe::Frame) -> Result<usize, String> {
    let handle = frame
        .window_handle()
        .map_err(|error| format!("eframe did not provide a native window handle: {error}"))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get() as usize),
        other => Err(format!(
            "native host services require a Win32 HWND, received {other:?}"
        )),
    }
}

pub(crate) fn owner_hwnd(owner: usize) -> Result<HWND, String> {
    let hwnd = owner as HWND;
    if hwnd.is_null() {
        return Err("native owner HWND is null".to_owned());
    }
    // SAFETY: IsWindow accepts an HWND value without dereferencing it in Rust.
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("native owner HWND is no longer a live window".to_owned());
    }
    let mut process_id = 0;
    // SAFETY: process_id is writable and hwnd was validated as a live window immediately above.
    if unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) } == 0 {
        return Err("cannot verify the native owner window process".to_owned());
    }
    // SAFETY: GetCurrentProcessId has no preconditions.
    let current = unsafe { GetCurrentProcessId() };
    if process_id != current {
        return Err(format!(
            "native owner belongs to process {process_id}, not this process {current}"
        ));
    }
    Ok(hwnd)
}
