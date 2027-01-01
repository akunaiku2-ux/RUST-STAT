//! Minimal Win32 clipboard publication for the A-009 candidate.
//!
//! Preparation finishes before `EmptyClipboard`, so encoding/allocation/registration failures leave
//! the existing clipboard untouched. Win32 cannot atomically publish two formats: an error after
//! publication begins is reported explicitly and is never converted into a success report.

use std::ptr;
use std::thread;
use std::time::Duration;

use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use sha2::{Digest as _, Sha256};
use windows_sys::Win32::Foundation::{
    GetLastError, HGLOBAL, HWND, GlobalFree,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowThreadProcessId, IsWindow};

use crate::clipboard::encode_payload;
use crate::model::ClipboardPayload;

const CF_UNICODETEXT: u32 = 13;
const HTML_FORMAT_NAME: &str = "HTML Format";
const OPEN_ATTEMPTS: usize = 5;
const OPEN_RETRY_DELAY: Duration = Duration::from_millis(10);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClipboardEvidence {
    pub text_bytes: usize,
    pub html_bytes: usize,
    pub text_sha256: String,
    pub html_sha256: String,
    pub html_format: u32,
}

fn last_error(operation: &str) -> String {
    // SAFETY: GetLastError has no preconditions and reads only the calling thread's error code.
    let code = unsafe { GetLastError() };
    format!("{operation} failed with Windows error {code}")
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn evidence(text: &[u8], html: &[u8], html_format: u32) -> ClipboardEvidence {
    ClipboardEvidence {
        text_bytes: text.len(),
        html_bytes: html.len(),
        text_sha256: sha256_hex(text),
        html_sha256: sha256_hex(html),
        html_format,
    }
}

pub fn owner_from_frame(frame: &eframe::Frame) -> Result<usize, String> {
    let handle = frame
        .window_handle()
        .map_err(|error| format!("eframe did not provide a native window handle: {error}"))?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get() as usize),
        other => Err(format!(
            "clipboard owner requires a Win32 HWND, received {other:?}"
        )),
    }
}

fn owner_hwnd(owner: usize) -> Result<HWND, String> {
    let hwnd = owner as HWND;
    if hwnd.is_null() {
        return Err("clipboard owner HWND is null".to_owned());
    }
    // SAFETY: IsWindow accepts an HWND value without dereferencing it in Rust.
    if unsafe { IsWindow(hwnd) } == 0 {
        return Err("clipboard owner HWND is no longer a live window".to_owned());
    }
    let mut process_id = 0;
    // SAFETY: process_id is writable and hwnd was validated as a live window immediately above.
    if unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) } == 0 {
        return Err("cannot verify the clipboard owner window process".to_owned());
    }
    // SAFETY: GetCurrentProcessId has no preconditions.
    let current = unsafe { GetCurrentProcessId() };
    if process_id != current {
        return Err(format!(
            "clipboard owner belongs to process {process_id}, not this process {current}"
        ));
    }
    Ok(hwnd)
}

struct LockedMemory {
    handle: HGLOBAL,
    pointer: *mut core::ffi::c_void,
    capacity: usize,
}

impl LockedMemory {
    fn lock(handle: HGLOBAL) -> Result<Self, String> {
        // SAFETY: handle is a live HGLOBAL owned by GlobalMemory or by the open clipboard. GlobalSize
        // does not retain the pointer and is used only to bound subsequent copies.
        let capacity = unsafe { GlobalSize(handle) };
        if capacity == 0 {
            return Err(last_error("GlobalSize"));
        }
        // SAFETY: handle remains alive for this guard; the returned pointer is unlocked in Drop.
        let pointer = unsafe { GlobalLock(handle) };
        if pointer.is_null() {
            return Err(last_error("GlobalLock"));
        }
        Ok(Self {
            handle,
            pointer,
            capacity,
        })
    }

    fn write(&self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() > self.capacity {
            return Err("clipboard source exceeds its locked GlobalAlloc allocation".to_owned());
        }
        // SAFETY: GlobalLock returned a pointer locked for this guard, GlobalSize bounded the
        // allocation to capacity, and the source/destination ranges do not overlap.
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), self.pointer.cast::<u8>(), bytes.len());
        }
        Ok(())
    }

    fn read(&self, length: usize) -> Result<Vec<u8>, String> {
        if length > self.capacity {
            return Err(format!(
                "clipboard allocation is {} bytes, smaller than expected {length}",
                self.capacity
            ));
        }
        // SAFETY: the allocation is locked and at least length bytes are readable. The slice is
        // copied before this guard unlocks it; no reference escapes this function.
        let source = unsafe { std::slice::from_raw_parts(self.pointer.cast::<u8>(), length) };
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(length)
            .map_err(|error| format!("cannot allocate clipboard readback: {error}"))?;
        bytes.extend_from_slice(source);
        Ok(bytes)
    }
}

impl Drop for LockedMemory {
    fn drop(&mut self) {
        // SAFETY: this guard owns exactly one successful GlobalLock. A zero return can mean the lock
        // count reached zero, so GlobalUnlock's BOOL is deliberately not treated as an error here.
        unsafe {
            GlobalUnlock(self.handle);
        }
    }
}

struct GlobalMemory {
    handle: HGLOBAL,
    bytes: Vec<u8>,
}

impl GlobalMemory {
    fn new(bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("refusing a zero-byte clipboard allocation".to_owned());
        }
        // SAFETY: GlobalAlloc takes a size by value and returns an owned HGLOBAL or null. GMEM_MOVEABLE
        // satisfies the clipboard contract; the allocation is freed in Drop until publication succeeds.
        let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len()) };
        if handle.is_null() {
            return Err(last_error("GlobalAlloc"));
        }
        let memory = Self { handle, bytes };
        let locked = LockedMemory::lock(handle)?;
        locked.write(&memory.bytes)?;
        drop(locked);
        Ok(memory)
    }

    fn publish(&mut self, format: u32) -> Result<(), String> {
        // SAFETY: the clipboard is open and owned by our validated HWND. The movable allocation is
        // unlocked. On success Windows owns the HGLOBAL, so nulling our handle prevents GlobalFree.
        let published = unsafe { SetClipboardData(format, self.handle) };
        if published.is_null() {
            return Err(last_error("SetClipboardData"));
        }
        self.handle = ptr::null_mut();
        Ok(())
    }
}

impl Drop for GlobalMemory {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            // SAFETY: this handle has not been transferred to the clipboard. GlobalFree releases our
            // remaining allocation; Drop cannot usefully report a secondary cleanup failure.
            unsafe {
                GlobalFree(self.handle);
            }
        }
    }
}

struct ClipboardGuard {
    open: bool,
}

impl ClipboardGuard {
    fn close(mut self) -> Result<(), String> {
        // SAFETY: this guard represents one successful OpenClipboard call on this thread.
        let closed = unsafe { CloseClipboard() };
        if closed == 0 {
            return Err(last_error("CloseClipboard"));
        }
        self.open = false;
        Ok(())
    }
}

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        if self.open {
            // SAFETY: this guard still represents an open clipboard on this thread. Early-error paths
            // use Drop as a best-effort cleanup after preserving their primary error.
            unsafe {
                CloseClipboard();
            }
            self.open = false;
        }
    }
}

fn open_clipboard(owner: HWND) -> Result<ClipboardGuard, String> {
    let mut last_failure = String::new();
    for attempt in 0..OPEN_ATTEMPTS {
        // SAFETY: owner is either a validated live HWND from this process for publication, or null for
        // the explicit read-only verification path. Every success is paired with ClipboardGuard.
        let opened = unsafe { OpenClipboard(owner) };
        if opened != 0 {
            return Ok(ClipboardGuard { open: true });
        }
        last_failure = last_error("OpenClipboard");
        if attempt + 1 < OPEN_ATTEMPTS {
            thread::sleep(OPEN_RETRY_DELAY);
        }
    }
    Err(format!(
        "clipboard remained unavailable after {OPEN_ATTEMPTS} attempts: {last_failure}"
    ))
}

fn open_owned_clipboard(owner: usize) -> Result<ClipboardGuard, String> {
    let mut last_failure = String::new();
    for attempt in 0..OPEN_ATTEMPTS {
        let hwnd = owner_hwnd(owner)?;
        // SAFETY: owner_hwnd just validated a live window owned by this process. The guard closes every
        // successful open, including every early-return path.
        let opened = unsafe { OpenClipboard(hwnd) };
        if opened != 0 {
            return Ok(ClipboardGuard { open: true });
        }
        last_failure = last_error("OpenClipboard");
        if attempt + 1 < OPEN_ATTEMPTS {
            thread::sleep(OPEN_RETRY_DELAY);
        }
    }
    Err(format!(
        "clipboard remained unavailable after {OPEN_ATTEMPTS} attempts: {last_failure}"
    ))
}

fn register_html_format() -> Result<u32, String> {
    let name = HTML_FORMAT_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    // SAFETY: name is NUL-terminated UTF-16 and remains alive for the synchronous registration call.
    let format = unsafe { RegisterClipboardFormatW(name.as_ptr()) };
    if format == 0 {
        return Err(last_error("RegisterClipboardFormatW(HTML Format)"));
    }
    Ok(format)
}

fn read_allocation(format: u32, expected_length: usize) -> Result<Vec<u8>, String> {
    // SAFETY: the clipboard is open. GetClipboardData lends an HGLOBAL owned by the clipboard; the
    // locked read copies bytes and never frees this borrowed handle.
    let handle = unsafe { GetClipboardData(format) };
    if handle.is_null() {
        return Err(last_error(&format!("GetClipboardData(format {format})")));
    }
    LockedMemory::lock(handle)?.read(expected_length)
}

fn verify_open_clipboard(
    text: &[u8],
    html: &[u8],
    html_format: u32,
) -> Result<ClipboardEvidence, String> {
    let actual_text = read_allocation(CF_UNICODETEXT, text.len())?;
    if actual_text != text {
        return Err("CF_UNICODETEXT readback differs from the published UTF-16LE bytes".to_owned());
    }
    let actual_html = read_allocation(html_format, html.len())?;
    if actual_html != html {
        return Err("CF_HTML readback differs from the published UTF-8 bytes".to_owned());
    }
    Ok(evidence(text, html, html_format))
}

pub fn copy(owner: usize, payload: &ClipboardPayload) -> Result<ClipboardEvidence, String> {
    owner_hwnd(owner)?;
    let (text, html) = encode_payload(payload)?;
    let html_format = register_html_format()?;
    let mut text_memory = GlobalMemory::new(text)?;
    let mut html_memory = GlobalMemory::new(html)?;
    let clipboard = open_owned_clipboard(owner)?;
    // SAFETY: clipboard is open with our process's HWND. EmptyClipboard takes no pointers; allocated
    // buffers remain owned by GlobalMemory until each SetClipboardData succeeds.
    if unsafe { EmptyClipboard() } == 0 {
        return Err(last_error("EmptyClipboard"));
    }
    text_memory.publish(CF_UNICODETEXT)?;
    if let Err(error) = html_memory.publish(html_format) {
        return Err(format!(
            "CF_HTML publication failed after CF_UNICODETEXT succeeded; clipboard may be partial: {error}"
        ));
    }
    let evidence = verify_open_clipboard(&text_memory.bytes, &html_memory.bytes, html_format)?;
    clipboard.close()?;
    Ok(evidence)
}

/// Reads the current clipboard without publishing. A null HWND is intentional here: Microsoft only
/// rejects null-owner `EmptyClipboard`/`SetClipboardData`, while read-only open is valid.
pub fn verify_current_clipboard(payload: &ClipboardPayload) -> Result<ClipboardEvidence, String> {
    let (text, html) = encode_payload(payload)?;
    let html_format = register_html_format()?;
    let clipboard = open_clipboard(ptr::null_mut())?;
    let evidence = verify_open_clipboard(&text, &html, html_format)?;
    clipboard.close()?;
    Ok(evidence)
}
