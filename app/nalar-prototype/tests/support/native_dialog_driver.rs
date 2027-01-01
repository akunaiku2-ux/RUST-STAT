//! Minimal Win32 common-dialog driver for the real child process. This is not a UIA/accessibility test.

use std::os::windows::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use nalar_prototype::native_dialog::DIALOG_TITLE;
use windows_sys::Win32::Foundation::{GetLastError, HWND, LPARAM, SetLastError};
use windows_sys::Win32::UI::Controls::cmb13;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BM_CLICK, EnumChildWindows, EnumWindows, GetClassNameW, GetDlgCtrlID, GetWindowTextW,
    GetWindowThreadProcessId, IDOK, IsWindow, IsWindowVisible, PostMessageW, SMTO_ABORTIFHUNG,
    SMTO_BLOCK, SendMessageTimeoutW, WM_GETTEXT, WM_GETTEXTLENGTH, WM_SETTEXT,
};

const MESSAGE_TIMEOUT_MS: u32 = 5_000;

#[allow(unsafe_code)]
fn class_name(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let capacity = i32::try_from(buffer.len()).expect("class capacity fits i32");
    // SAFETY: buffer is writable for its exact capacity and hwnd is supplied by window enumeration.
    let length = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), capacity) };
    let length = usize::try_from(length)
        .unwrap_or(0)
        .min(buffer.len().saturating_sub(1));
    String::from_utf16_lossy(&buffer[..length])
}

#[derive(Debug)]
pub struct DialogEvidence {
    pub process_id: u32,
    pub hwnd: usize,
    pub path: PathBuf,
}

struct DialogMatch<'a> {
    process_id: u32,
    title: &'a [u16],
    hwnd: Option<HWND>,
}

#[allow(unsafe_code)]
unsafe extern "system" fn enumerate_dialog(hwnd: HWND, lparam: LPARAM) -> i32 {
    // SAFETY: EnumWindows receives the live DialogMatch pointer for the duration of this synchronous call.
    let context = unsafe { &mut *(lparam as *mut DialogMatch<'_>) };
    let mut process_id = 0;
    // SAFETY: process_id is writable; hwnd is supplied by EnumWindows.
    if unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) } == 0
        || process_id != context.process_id
        // SAFETY: IsWindowVisible accepts the enumerated HWND without a Rust dereference.
        || unsafe { IsWindowVisible(hwnd) } == 0
    {
        return 1;
    }
    let mut buffer = [0u16; 512];
    // SAFETY: buffer is writable for its exact capacity and hwnd is a live enumerated window.
    let capacity = i32::try_from(buffer.len()).expect("dialog title capacity fits i32");
    let length = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), capacity) };
    if length <= 0 {
        return 1;
    }
    let length = usize::try_from(length).expect("positive window title length");
    if buffer.get(..length) != Some(context.title) {
        return 1;
    }
    context.hwnd = Some(hwnd);
    0
}

#[allow(unsafe_code)]
fn find_dialog(process_id: u32, title: &[u16]) -> Result<Option<HWND>, String> {
    let mut context = DialogMatch {
        process_id,
        title,
        hwnd: None,
    };
    // SAFETY: SetLastError has no preconditions and affects only the calling test thread.
    unsafe { SetLastError(0) };
    // SAFETY: the callback and context pointer remain valid for this synchronous enumeration.
    let result = unsafe {
        EnumWindows(
            Some(enumerate_dialog),
            &mut context as *mut DialogMatch<'_> as LPARAM,
        )
    };
    if result == 0 && context.hwnd.is_none() {
        // SAFETY: GetLastError has no preconditions and is read immediately after EnumWindows.
        let error = unsafe { GetLastError() };
        return Err(format!("EnumWindows failed with Win32 error {error}"));
    }
    Ok(context.hwnd)
}

fn wait_for_dialog(
    child: &mut Child,
    process_id: u32,
    title: &[u16],
    timeout: Duration,
) -> Result<HWND, String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("cannot poll child before dialog: {error}"))?
        {
            return Err(format!(
                "child exited with {status} before opening the file dialog"
            ));
        }
        if let Some(hwnd) = find_dialog(process_id, title)? {
            return Ok(hwnd);
        }
        if started.elapsed() >= timeout {
            return Err(format!(
                "native dialog title was not found for PID {process_id} within {timeout:?}"
            ));
        }
        thread::sleep(Duration::from_millis(50));
    }
}

#[allow(unsafe_code)]
fn send_message(hwnd: HWND, message: u32, wparam: usize, lparam: LPARAM) -> Result<isize, String> {
    let mut message_result = 0usize;
    // SAFETY: SetLastError has no preconditions. SendMessageTimeoutW does not always set it, so
    // clearing it makes the error read after a zero status meaningful.
    unsafe { SetLastError(0) };
    // SAFETY: hwnd is a live dialog control owned by the child. System messages below WM_USER are
    // marshalled cross-process; every pointer refers to a live buffer for this synchronous call.
    let status = unsafe {
        SendMessageTimeoutW(
            hwnd,
            message,
            wparam,
            lparam,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            MESSAGE_TIMEOUT_MS,
            &mut message_result,
        )
    };
    if status == 0 {
        // SAFETY: GetLastError has no preconditions and is read immediately after the failed call.
        let error = unsafe { GetLastError() };
        return Err(format!(
            "SendMessageTimeoutW(message={message}) failed or timed out with Win32 error {error}"
        ));
    }
    let result = isize::try_from(message_result)
        .map_err(|_| format!("message {message} result does not fit LRESULT"))?;
    Ok(result)
}

struct ControlMatch<'a> {
    process_id: u32,
    id: i32,
    class: &'a str,
    hwnd: Option<HWND>,
}

#[allow(unsafe_code)]
unsafe extern "system" fn enumerate_control(hwnd: HWND, lparam: LPARAM) -> i32 {
    // SAFETY: EnumChildWindows receives the live ControlMatch pointer for this synchronous call.
    let context = unsafe { &mut *(lparam as *mut ControlMatch<'_>) };
    // SAFETY: GetDlgCtrlID accepts an HWND supplied by EnumChildWindows.
    let control_id = unsafe { GetDlgCtrlID(hwnd) };
    let mut process_id = 0;
    // SAFETY: process_id is writable and hwnd is supplied by EnumChildWindows.
    let pid_result = unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) };
    // SAFETY: IsWindowVisible accepts the enumerated HWND without a Rust dereference.
    let visible = unsafe { IsWindowVisible(hwnd) };
    let class = class_name(hwnd);
    println!(
        "A009_DIALOG_DESCENDANT hwnd={} id={control_id} pid={process_id} pid_result={pid_result} visible={visible} class={class}",
        hwnd as usize,
    );
    if control_id != context.id
        || class.as_str() != context.class
        || pid_result == 0
        || process_id != context.process_id
        || visible == 0
    {
        return 1;
    }
    context.hwnd = Some(hwnd);
    0
}

#[allow(unsafe_code)]
fn control(dialog: HWND, id: i32, class: &str, name: &str) -> Result<HWND, String> {
    let mut process_id = 0;
    // SAFETY: process_id is writable and dialog is the live top-level window found above.
    if unsafe { GetWindowThreadProcessId(dialog, &mut process_id) } == 0 {
        return Err("cannot verify the native dialog process".to_owned());
    }
    let mut context = ControlMatch {
        process_id,
        id,
        class,
        hwnd: None,
    };
    // SAFETY: SetLastError has no preconditions and affects only the calling test thread.
    unsafe { SetLastError(0) };
    // SAFETY: EnumChildWindows recursively visits descendants of the live dialog. The callback and
    // context pointer remain valid for this synchronous enumeration.
    let result = unsafe {
        EnumChildWindows(
            dialog,
            Some(enumerate_control),
            &mut context as *mut ControlMatch<'_> as LPARAM,
        )
    };
    if result == 0 && context.hwnd.is_none() {
        // SAFETY: GetLastError has no preconditions and is read immediately after enumeration.
        let error = unsafe { GetLastError() };
        return Err(format!("EnumChildWindows failed with Win32 error {error}"));
    }
    context.hwnd.ok_or_else(|| {
        format!("native dialog descendant {name} (ID {id}, class {class}) was not found")
    })
}

fn set_and_verify_path(dialog: HWND, path: &Path) -> Result<(), String> {
    let filename = control(
        dialog,
        i32::try_from(cmb13).expect("cmb13 fits i32"),
        "Edit",
        "filename edit",
    )?;
    let wide = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let result = send_message(filename, WM_SETTEXT, 0, wide.as_ptr() as LPARAM)?;
    if result == 0 {
        return Err("WM_SETTEXT rejected the native dialog path".to_owned());
    }
    let length = send_message(filename, WM_GETTEXTLENGTH, 0, 0)?;
    let length = usize::try_from(length)
        .ok()
        .filter(|length| *length == wide.len() - 1)
        .ok_or_else(|| format!("unexpected WM_GETTEXTLENGTH result {length}"))?;
    let mut readback = vec![0u16; length + 1];
    let copied = send_message(
        filename,
        WM_GETTEXT,
        readback.len(),
        readback.as_mut_ptr() as LPARAM,
    )?;
    let copied = usize::try_from(copied)
        .ok()
        .filter(|copied| *copied < readback.len())
        .ok_or_else(|| format!("invalid WM_GETTEXT result {copied}"))?;
    if readback.get(..copied) != wide.get(..wide.len() - 1) {
        return Err("native dialog path readback differs from the fixture path".to_owned());
    }
    Ok(())
}

#[allow(unsafe_code)]
fn post_click(hwnd: HWND) -> Result<(), String> {
    // SAFETY: SetLastError has no preconditions and affects only the calling test thread.
    unsafe { SetLastError(0) };
    // SAFETY: hwnd is the validated visible OK button. BM_CLICK has no pointer arguments. Posting
    // avoids waiting for a result after the dialog procedure destroys its own window.
    let status = unsafe { PostMessageW(hwnd, BM_CLICK, 0, 0) };
    if status == 0 {
        // SAFETY: GetLastError has no preconditions and is read immediately after the failed post.
        let error = unsafe { GetLastError() };
        return Err(format!(
            "PostMessageW(BM_CLICK) failed with Win32 error {error}"
        ));
    }
    Ok(())
}

#[allow(unsafe_code)]
fn wait_until_closed(child: &mut Child, dialog: HWND, timeout: Duration) -> Result<(), String> {
    let started = Instant::now();
    loop {
        // SAFETY: IsWindow accepts the former dialog HWND without dereferencing it in Rust.
        if unsafe { IsWindow(dialog) } == 0 {
            return Ok(());
        }
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("cannot poll child after dialog: {error}"))?
        {
            return Err(format!(
                "child exited with {status} while the dialog remained open"
            ));
        }
        if started.elapsed() >= timeout {
            return Err("native dialog remained open after BM_CLICK(IDOK)".to_owned());
        }
        thread::sleep(Duration::from_millis(50));
    }
}

fn dialog_path(path: &Path) -> Result<PathBuf, String> {
    let text = path
        .to_str()
        .ok_or_else(|| "dialog fixture path is not valid Unicode".to_owned())?;
    if let Some(rest) = text.strip_prefix(r"\\?\")
        && rest.as_bytes().len() >= 2
        && rest.as_bytes()[0].is_ascii_alphabetic()
        && rest.as_bytes()[1] == b':'
    {
        // canonicalize returns a verbatim drive path on the runner. Exercise the equivalent
        // ordinary drive form; leave UNC and every other path form untouched.
        return Ok(PathBuf::from(rest));
    }
    Ok(path.to_path_buf())
}

pub fn open_file(
    child: &mut Child,
    path: &Path,
    timeout: Duration,
) -> Result<DialogEvidence, String> {
    let path = dialog_path(path)?;
    let process_id = child.id();
    let title = DIALOG_TITLE.encode_utf16().collect::<Vec<_>>();
    let dialog = wait_for_dialog(child, process_id, &title, timeout)?;
    println!(
        "A009_DIALOG_FOUND pid={process_id} hwnd={} class={}",
        dialog as usize,
        class_name(dialog),
    );
    set_and_verify_path(dialog, &path)?;
    println!(
        "A009_DIALOG_PATH_VERIFIED pid={process_id} path={}",
        path.display()
    );
    let ok = control(dialog, IDOK, "Button", "IDOK")?;
    // Queueing is not success evidence; document metadata and artifacts must still prove the Open result.
    post_click(ok)?;
    println!(
        "A009_DIALOG_OK_POSTED pid={process_id} hwnd={}",
        dialog as usize
    );
    wait_until_closed(child, dialog, Duration::from_secs(10))?;
    println!(
        "A009_DIALOG_CLOSED pid={process_id} hwnd={}",
        dialog as usize
    );
    Ok(DialogEvidence {
        process_id,
        hwnd: dialog as usize,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_path_simplifies_only_verbatim_drive_paths() {
        assert_eq!(
            dialog_path(Path::new(r"\\?\D:\a\dialog-Ā.txt")).expect("verbatim drive path"),
            PathBuf::from(r"D:\a\dialog-Ā.txt")
        );
        assert_eq!(
            dialog_path(Path::new(r"D:\a\dialog-Ā.txt")).expect("ordinary drive path"),
            PathBuf::from(r"D:\a\dialog-Ā.txt")
        );
        let unc = r"\\?\UNC\server\share\dialog.txt";
        assert_eq!(
            dialog_path(Path::new(unc)).expect("verbatim UNC remains unchanged"),
            PathBuf::from(unc)
        );
    }
}
