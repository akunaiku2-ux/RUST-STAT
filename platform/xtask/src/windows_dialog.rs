//! Process-bound inspection of the Windows data-location fallback dialog.
//!
//! Controls are read with WM_GETTEXT because GetWindowTextW cannot retrieve another process's
//! control text. Every enumeration checks the child PID and every cross-process message has a
//! bounded timeout. The crate-level unsafe opt-out is attached to this module in `main.rs`.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    GetLastError, HWND, LPARAM, LRESULT, SetLastError, WPARAM,
};
use windows_sys::core::BOOL;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BM_CLICK, EnumChildWindows, GetClassNameW, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsWindow, IsWindowVisible, SMTO_ABORTIFHUNG, SMTO_BLOCK,
    SendMessageTimeoutW, WM_GETTEXT, WM_GETTEXTLENGTH,
};

const CAPACITY: usize = 4096;
const MESSAGE_TIMEOUT_MS: u32 = 500;
const CAPTION: &str = "Nalar — portable data fallback";

struct Inspection {
    process_id: u32,
    dialog: Option<HWND>,
    text: String,
    button: Option<HWND>,
}

pub(super) fn wait_for_warning(process_id: u32, timeout: Duration) -> Result<String, String> {
    let started = Instant::now();
    loop {
        if let Some(inspection) = inspect(process_id)? {
            return finish(inspection);
        }
        if started.elapsed() >= timeout {
            return Err(format!(
                "fallback warning for process {process_id} did not appear within {} seconds",
                timeout.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn inspect(process_id: u32) -> Result<Option<Inspection>, String> {
    let mut inspection = Inspection {
        process_id,
        dialog: None,
        text: String::new(),
        button: None,
    };
    enumerate(None, find_dialog, &mut inspection)?;
    let Some(dialog) = inspection.dialog else {
        return Ok(None);
    };
    // A NULL parent is equivalent to EnumWindows and does not enumerate descendants. Only after
    // finding the exact top-level caption do we enumerate that dialog's controls.
    enumerate(Some(dialog), visit_control, &mut inspection)?;
    Ok(Some(inspection))
}

fn enumerate(
    parent: Option<HWND>,
    callback: unsafe extern "system" fn(HWND, LPARAM) -> BOOL,
    inspection: &mut Inspection,
) -> Result<(), String> {
    // SAFETY: SetLastError has no preconditions and affects only the calling thread.
    unsafe { SetLastError(0) };
    // SAFETY: the callback has the required ABI and the pointer is valid for the synchronous
    // enumeration. The parent is either NULL or the live dialog found by the first enumeration.
    let found = unsafe {
        EnumChildWindows(
            parent.unwrap_or(std::ptr::null_mut()),
            Some(callback),
            (inspection as *mut Inspection) as LPARAM,
        )
    };
    if found == 0 {
        // SAFETY: GetLastError has no preconditions and is read on the calling thread.
        let error = unsafe { GetLastError() };
        return Err(format!(
            "EnumChildWindows failed with Windows error {error}"
        ));
    }
    Ok(())
}

unsafe extern "system" fn find_dialog(window: HWND, parameter: LPARAM) -> BOOL {
    // SAFETY: EnumChildWindows received this pointer from inspect and waits for this callback.
    let inspection = unsafe { &mut *(parameter as *mut Inspection) };
    if !owned_and_visible(window, inspection.process_id) {
        return 1;
    }
    if inspection.dialog.is_none() && window_text(window) == CAPTION {
        inspection.dialog = Some(window);
    }
    1
}

unsafe extern "system" fn visit_control(window: HWND, parameter: LPARAM) -> BOOL {
    // SAFETY: EnumChildWindows received this pointer from inspect and waits for this callback.
    let inspection = unsafe { &mut *(parameter as *mut Inspection) };
    if !owned_and_visible(window, inspection.process_id) {
        return 1;
    }
    let class = class_name(window);
    let text = match message_text(window) {
        Ok(text) => text,
        Err(_) => return 1,
    };
    // Ignore icon/static IDs; the message itself begins with this product-specific heading.
    if class == "Static" && text.contains("Nalar data location") {
        inspection.text.push_str(&text);
        inspection.text.push('\n');
    }
    // This exact MB_OK dialog has one push button; do not depend on its localized caption.
    if class == "Button" {
        inspection.button = Some(window);
    }
    1
}

fn owned_and_visible(window: HWND, process_id: u32) -> bool {
    if window.is_null() {
        return false;
    }
    // SAFETY: IsWindow accepts any HWND value and does not dereference it in Rust.
    if unsafe { IsWindow(window) } == 0 {
        return false;
    }
    // SAFETY: the handle was just validated; visibility inspection has no pointer arguments.
    if unsafe { IsWindowVisible(window) } == 0 {
        return false;
    }
    let mut owner = 0;
    // SAFETY: owner is a valid writable u32 and window is a live HWND owned by another process.
    unsafe { GetWindowThreadProcessId(window, &mut owner) };
    owner == process_id
}

fn window_text(window: HWND) -> String {
    // Top-level captions may be read with GetWindowTextW; controls below use WM_GETTEXT.
    // SAFETY: window is a validated top-level HWND and this function has no pointer arguments.
    let length = unsafe { GetWindowTextLengthW(window) };
    if length < 0 || length as usize >= CAPACITY {
        return String::new();
    }
    let mut buffer = vec![0u16; length as usize + 1];
    // SAFETY: buffer is writable for its full length, its length fits i32, and window is live.
    let copied = unsafe { GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    let copied = usize::try_from(copied)
        .unwrap_or(0)
        .min(buffer.len().saturating_sub(1));
    OsString::from_wide(&buffer[..copied])
        .to_string_lossy()
        .into_owned()
}

fn class_name(window: HWND) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: buffer is writable for 256 UTF-16 code units and window is a live HWND.
    let copied = unsafe { GetClassNameW(window, buffer.as_mut_ptr(), buffer.len() as i32) };
    let copied = usize::try_from(copied)
        .unwrap_or(0)
        .min(buffer.len().saturating_sub(1));
    OsString::from_wide(&buffer[..copied])
        .to_string_lossy()
        .into_owned()
}

fn message_text(window: HWND) -> Result<String, String> {
    let length = send(window, WM_GETTEXTLENGTH, 0, 0)?;
    if length < 0 || length as usize >= CAPACITY {
        return Err(format!("invalid WM_GETTEXTLENGTH result {length}"));
    }
    let mut buffer = vec![0u16; length as usize + 1];
    let copied = send(
        window,
        WM_GETTEXT,
        buffer.len() as WPARAM,
        buffer.as_mut_ptr() as LPARAM,
    )?;
    if copied < 0 || copied as usize >= buffer.len() {
        return Err(format!("invalid WM_GETTEXT result {copied}"));
    }
    Ok(OsString::from_wide(&buffer[..copied as usize])
        .to_string_lossy()
        .into_owned())
}

fn send(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> Result<LRESULT, String> {
    let mut result = 0usize;
    // SAFETY: SetLastError has no preconditions. Microsoft notes that SendMessageTimeoutW does
    // not always set it, so clear it before the call to make a zero error meaningful.
    unsafe { SetLastError(0) };
    // SAFETY: window is a live HWND validated during enumeration. WM_GETTEXT's buffer is kept
    // alive for this synchronous call; BM_CLICK has no pointer arguments. The result pointer is
    // writable and uses the usize shape required by windows-sys 0.101.0.
    let succeeded = unsafe {
        SendMessageTimeoutW(
            window,
            message,
            wparam,
            lparam,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            MESSAGE_TIMEOUT_MS,
            &mut result,
        )
    };
    if succeeded == 0 {
        // SAFETY: GetLastError has no preconditions and is read on the calling thread.
        let error = unsafe { GetLastError() };
        return Err(format!(
            "SendMessageTimeoutW({message}) failed or timed out with Windows error {error}"
        ));
    }
    Ok(result as LRESULT)
}

fn has_warning_evidence(text: &str) -> bool {
    text.contains("Nalar data location")
        && text.contains("Portable data at ")
        && text.contains("fell back to standard mode")
}

fn finish(inspection: Inspection) -> Result<String, String> {
    let button = inspection
        .button
        .ok_or_else(|| "fallback dialog has no visible OK button".to_string())?;
    if !has_warning_evidence(&inspection.text) {
        return Err(format!(
            "fallback dialog text lacks portable/fallback evidence: {:?}",
            inspection.text
        ));
    }
    if !owned_and_visible(button, inspection.process_id) {
        return Err("fallback OK button disappeared before it could be clicked".to_string());
    }
    send(button, BM_CLICK, 0, 0)?;
    Ok(format!(
        "observed process {} fallback dialog {:?} and clicked OK; control text: {}",
        inspection.process_id,
        CAPTION,
        inspection.text.trim()
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn warning_evidence_requires_both_real_fragments() {
        assert!(super::has_warning_evidence(
            "Nalar data location\\n\\nPortable data at C:\\NalarData could not be written. Nalar fell back to standard mode."
        ));
        assert!(!super::has_warning_evidence(
            "Nalar data location\\n\\nPortable data at C:\\NalarData"
        ));
        assert!(!super::has_warning_evidence(
            "Nalar data location\\n\\nNalar fell back to standard mode."
        ));
    }
}
