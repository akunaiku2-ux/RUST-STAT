//! Prepares the hosted Windows ARM64 desktop for a real screen-capture smoke test.
//!
//! The hosted image can start a full-screen first-run privacy window that covers every other
//! window. Only the CI host performs the narrowly matched dismissal; the product never does.

pub fn prepare_smoke(target: &str) -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        imp::prepare_smoke(target)
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Ok(Vec::new())
    }
}

/// Reads and closes the exact fallback dialog owned by the launched process. WM_GETTEXT is sent
/// with a timeout because GetWindowTextW cannot read another process's control text.
pub fn wait_for_warning(
    process_id: u32,
    timeout: std::time::Duration,
) -> Result<String, String> {
    #[cfg(windows)]
    {
        imp::wait_for_warning(process_id, timeout)
    }
    #[cfg(not(windows))]
    {
        let _ = (process_id, timeout);
        Err("the fallback dialog can only be inspected on Windows".to_string())
    }
}

#[cfg(any(windows, test))]
fn hosted_arm64(target: &str, in_actions: bool) -> bool {
    in_actions && target.starts_with("aarch64-")
}

#[cfg(any(windows, test))]
fn is_hosted_arm64_setup(target: &str, class_name: &str, title: &str, in_actions: bool) -> bool {
    hosted_arm64(target, in_actions)
        && class_name == "Windows.UI.Core.CoreWindow"
        && title == "Microsoft account"
}

#[cfg(windows)]
mod imp {
    pub(super) use crate::windows_dialog::wait_for_warning;

    use std::collections::BTreeSet;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{GetLastError, HWND, POINT, RECT};
    use windows_sys::Win32::System::Threading::{GetCurrentProcessId, Sleep};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW,
        GetWindowThreadProcessId, IsWindow, IsWindowVisible, PostMessageW, SM_CXSCREEN,
        SM_CYSCREEN, WM_CLOSE, WindowFromPoint,
    };

    use super::{hosted_arm64, is_hosted_arm64_setup};

    const DISMISS_TIMEOUT: Duration = Duration::from_secs(5);
    const MAX_DISMISS_ATTEMPTS: usize = 2;

    struct Candidate {
        hwnd: HWND,
        process_id: u32,
        rectangle: RECT,
        class_name: String,
        title: String,
        visible: bool,
        covers_screen: bool,
    }

    pub fn prepare_smoke(target: &str) -> Result<Vec<String>, String> {
        let in_actions = std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true");
        if !hosted_arm64(target, in_actions) {
            return Ok(Vec::new());
        }
        let mut notes = Vec::new();
        for attempt in 1..=MAX_DISMISS_ATTEMPTS {
            let candidates = matching_setup_windows(target, in_actions);
            if candidates.is_empty() {
                notes.push(format!(
                    "attempt {attempt}: no exact full-screen Microsoft account CoreWindow at the foreground/screen centre; no window message sent"
                ));
                return Ok(notes);
            }
            for candidate in candidates {
                notes.push(format!(
                    "attempt {attempt}: posting WM_CLOSE to hosted setup hwnd={} pid={} rect={:?}",
                    candidate.hwnd as usize,
                    candidate.process_id,
                    [
                        candidate.rectangle.left,
                        candidate.rectangle.top,
                        candidate.rectangle.right,
                        candidate.rectangle.bottom,
                    ]
                ));
                post_close(candidate.hwnd)?;
                wait_until_dismissed(candidate.hwnd, target, in_actions)?;
                notes.push(format!(
                    "attempt {attempt}: hosted setup hwnd={} no longer matches or is visible",
                    candidate.hwnd as usize
                ));
            }
        }
        if matching_setup_windows(target, in_actions).is_empty() {
            notes.push(format!(
                "hosted ARM64 setup window cleared after {MAX_DISMISS_ATTEMPTS} dismissal attempts"
            ));
            Ok(notes)
        } else {
            Err("hosted ARM64 setup window returned after two dismissal attempts".to_string())
        }
    }

    fn matching_setup_windows(target: &str, in_actions: bool) -> Vec<Candidate> {
        // SAFETY: these queries have no pointer arguments except the plain POINT passed by value;
        // null/foreground/center HWNDs are only borrowed for identification.
        #[allow(unsafe_code)]
        let (foreground, centre, own_process) = unsafe {
            let point = POINT {
                x: GetSystemMetrics(SM_CXSCREEN) / 2,
                y: GetSystemMetrics(SM_CYSCREEN) / 2,
            };
            (
                GetForegroundWindow(),
                WindowFromPoint(point),
                GetCurrentProcessId(),
            )
        };
        let mut seen = BTreeSet::new();
        [foreground, centre]
            .into_iter()
            .filter(|hwnd| seen.insert(*hwnd as usize))
            .filter_map(candidate)
            .filter(|candidate| matches_candidate(candidate, target, in_actions, own_process))
            .collect()
    }

    fn matches_candidate(
        candidate: &Candidate,
        target: &str,
        in_actions: bool,
        own_process: u32,
    ) -> bool {
        is_hosted_arm64_setup(target, &candidate.class_name, &candidate.title, in_actions)
            && candidate.visible
            && candidate.covers_screen
            && candidate.process_id != own_process
    }

    fn candidate(hwnd: HWND) -> Option<Candidate> {
        if hwnd.is_null() {
            return None;
        }
        let mut rectangle = RECT::default();
        let mut process_id = 0_u32;
        // SAFETY: hwnd is borrowed from the live desktop. All output pointers are valid locals;
        // Win32 returns failure for a window that disappears during this read-only query.
        #[allow(unsafe_code)]
        let (valid, rectangle_ok, thread_id, visible, screen_width, screen_height) = unsafe {
            (
                IsWindow(hwnd) != 0,
                GetWindowRect(hwnd, &mut rectangle) != 0,
                GetWindowThreadProcessId(hwnd, &mut process_id),
                IsWindowVisible(hwnd) != 0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
            )
        };
        if !valid || !rectangle_ok || thread_id == 0 {
            return None;
        }
        Some(Candidate {
            hwnd,
            process_id,
            covers_screen: rectangle.left == 0
                && rectangle.top == 0
                && rectangle.right == screen_width
                && rectangle.bottom == screen_height,
            rectangle,
            class_name: window_text(hwnd, false),
            title: window_text(hwnd, true),
            visible,
        })
    }

    fn window_text(hwnd: HWND, title: bool) -> String {
        let mut buffer = [0_u16; 256];
        // SAFETY: buffer is writable for its full capacity and hwnd is borrowed only for the query.
        #[allow(unsafe_code)]
        let length = unsafe {
            let capacity = i32::try_from(buffer.len()).unwrap_or(i32::MAX);
            if title {
                GetWindowTextW(hwnd, buffer.as_mut_ptr(), capacity)
            } else {
                GetClassNameW(hwnd, buffer.as_mut_ptr(), capacity)
            }
        };
        let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
        String::from_utf16_lossy(&buffer[..length])
    }

    fn post_close(hwnd: HWND) -> Result<(), String> {
        // SAFETY: hwnd was fully matched as the hosted setup window; zero parameters are valid for
        // WM_CLOSE. Posting does not terminate the owning process or alter any other window.
        #[allow(unsafe_code)]
        if unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } == 0 {
            // SAFETY: GetLastError has no preconditions and is read on the calling thread.
            #[allow(unsafe_code)]
            let code = unsafe { GetLastError() };
            return Err(format!(
                "PostMessageW(WM_CLOSE) to hosted setup hwnd={} failed: Win32 error {code}",
                hwnd as usize
            ));
        }
        Ok(())
    }

    fn wait_until_dismissed(hwnd: HWND, target: &str, in_actions: bool) -> Result<(), String> {
        // SAFETY: GetCurrentProcessId has no arguments or memory-safety preconditions.
        #[allow(unsafe_code)]
        let own_process = unsafe { GetCurrentProcessId() };
        let deadline = Instant::now() + DISMISS_TIMEOUT;
        loop {
            let remaining = candidate(hwnd).is_some_and(|candidate| {
                matches_candidate(&candidate, target, in_actions, own_process)
            });
            if !remaining {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(format!(
                    "hosted setup hwnd={} still matches after {} seconds",
                    hwnd as usize,
                    DISMISS_TIMEOUT.as_secs()
                ));
            }
            // SAFETY: Sleep has no pointer arguments and only yields this thread for 100 ms.
            #[allow(unsafe_code)]
            unsafe {
                Sleep(100);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_match_is_restricted_to_the_hosted_arm64_privacy_window() {
        assert!(is_hosted_arm64_setup(
            "aarch64-pc-windows-msvc",
            "Windows.UI.Core.CoreWindow",
            "Microsoft account",
            true
        ));
        for (target, class_name, title, in_actions) in [
            (
                "x86_64-pc-windows-msvc",
                "Windows.UI.Core.CoreWindow",
                "Microsoft account",
                true,
            ),
            (
                "aarch64-pc-windows-msvc",
                "Windows.UI.Core.CoreWindow",
                "Microsoft account",
                false,
            ),
            (
                "aarch64-pc-windows-msvc",
                "Shell_OOBEProxy",
                "Microsoft account",
                true,
            ),
            (
                "aarch64-pc-windows-msvc",
                "Windows.UI.Core.CoreWindow",
                "Search",
                true,
            ),
            (
                "aarch64-pc-windows-msvc",
                "Windows.UI.Core.CoreWindow",
                "Microsoft account ",
                true,
            ),
        ] {
            assert!(!is_hosted_arm64_setup(
                target, class_name, title, in_actions
            ));
        }
    }
}
