//! Prepares the hosted Windows ARM64 desktop for real screen-capture smoke tests.
//!
//! The hosted image can start full-screen first-run privacy and Start windows that cover other
//! windows. Only the CI host performs the narrowly matched close/hide; the product never does.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;

pub fn prepare_smoke(target: &str) -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        imp::prepare(target, true)
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        Ok(Vec::new())
    }
}

/// Rechecks the hosted desktop while a child runs. Unlike the initial preparation, an unchanged
/// desktop is silent so a 50 ms monitor does not flood the evidence log.
#[cfg(windows)]
pub fn maintain_smoke(target: &str) -> Result<Vec<String>, String> {
    imp::prepare(target, false)
}

/// Host-side monitor whose Drop implementation always stops and joins the worker thread.
pub struct SmokeMonitor {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Result<Vec<String>, String>>>,
}

impl SmokeMonitor {
    pub fn finish(mut self) -> Result<Vec<String>, String> {
        self.stop.store(true, Ordering::Relaxed);
        match self.thread.take() {
            Some(thread) => thread
                .join()
                .map_err(|_| "hosted desktop monitor panicked".to_string())?,
            None => Ok(Vec::new()),
        }
    }
}

impl Drop for SmokeMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Starts a monitor only for the hosted ARM64 lanes that need occluder maintenance.
pub fn monitor_smoke(target: &str) -> Option<SmokeMonitor> {
    #[cfg(windows)]
    {
        imp::monitor(target)
    }
    #[cfg(not(windows))]
    {
        let _ = target;
        None
    }
}

/// Reads and closes the exact fallback dialog owned by the launched process. WM_GETTEXT is sent
/// with a timeout because GetWindowTextW cannot read another process's control text.
pub fn wait_for_warning(process_id: u32, timeout: std::time::Duration) -> Result<String, String> {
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

#[cfg(any(windows, test))]
fn is_hosted_arm64_start(target: &str, class_name: &str, title: &str, in_actions: bool) -> bool {
    hosted_arm64(target, in_actions)
        && class_name == "Windows.UI.Core.CoreWindow"
        && title == "Start"
}

#[cfg(any(windows, test))]
fn start_geometry(rectangle: (i32, i32, i32, i32), screen: (i32, i32)) -> bool {
    let (left, top, right, bottom) = rectangle;
    let (width, height) = screen;
    if width <= 0 || height <= 0 {
        return false;
    }
    let centre_x = width / 2;
    let centre_y = height / 2;
    left == 0
        && top == 0
        && right == width
        && bottom.saturating_mul(2) >= height
        && left <= centre_x
        && centre_x < right
        && top <= centre_y
        && centre_y < bottom
}

#[cfg(windows)]
mod imp {
    pub(super) use crate::windows_dialog::wait_for_warning;

    use std::collections::BTreeSet;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{GetLastError, HWND, POINT, RECT};
    use windows_sys::Win32::System::Threading::{GetCurrentProcessId, Sleep};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW,
        GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, PostMessageW, SM_CXSCREEN,
        SM_CYSCREEN, SW_HIDE, ShowWindowAsync, WM_CLOSE, WindowFromPoint,
    };

    use super::{
        SmokeMonitor, hosted_arm64, is_hosted_arm64_setup, is_hosted_arm64_start, start_geometry,
    };

    const DISMISS_TIMEOUT: Duration = Duration::from_secs(5);
    const MAX_DISMISS_ATTEMPTS: usize = 2;

    #[derive(Clone, Copy)]
    enum Kind {
        Setup,
        Start,
    }

    impl Kind {
        fn description(self) -> &'static str {
            match self {
                Self::Setup => "hosted setup",
                Self::Start => "hosted Start",
            }
        }
    }

    struct Candidate {
        hwnd: HWND,
        process_id: u32,
        rectangle: RECT,
        class_name: String,
        title: String,
        visible: bool,
        iconic: bool,
        covers_screen: bool,
        start_geometry: bool,
    }

    pub fn prepare(target: &str, verbose: bool) -> Result<Vec<String>, String> {
        let in_actions = std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true");
        if !hosted_arm64(target, in_actions) {
            return Ok(Vec::new());
        }
        let mut notes = prepare_setup(target, in_actions, verbose)?;
        notes.extend(prepare_start(target, in_actions, verbose)?);
        Ok(notes)
    }

    pub fn monitor(target: &str) -> Option<SmokeMonitor> {
        let in_actions = std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true");
        if !hosted_arm64(target, in_actions) {
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let target = target.to_string();
        let thread = std::thread::spawn(move || {
            let mut notes = Vec::new();
            while !thread_stop.load(Ordering::Relaxed) {
                for note in super::maintain_smoke(&target)? {
                    if !notes.contains(&note) {
                        notes.push(note);
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(notes)
        });
        Some(SmokeMonitor {
            stop,
            thread: Some(thread),
        })
    }

    fn prepare_setup(target: &str, in_actions: bool, verbose: bool) -> Result<Vec<String>, String> {
        let mut notes = Vec::new();
        for attempt in 1..=MAX_DISMISS_ATTEMPTS {
            let candidates = matching_windows(target, in_actions, Kind::Setup);
            if candidates.is_empty() {
                if verbose {
                    notes.push(format!(
                        "attempt {attempt}: no exact full-screen Microsoft account CoreWindow at the foreground/screen centre; no window message sent"
                    ));
                }
                return Ok(notes);
            }
            for candidate in candidates {
                notes.push(format!(
                    "attempt {attempt}: posting WM_CLOSE to hosted setup hwnd={} pid={} rect={:?}",
                    candidate.hwnd as usize,
                    candidate.process_id,
                    rectangle(candidate.rectangle)
                ));
                post_close(candidate.hwnd)?;
                wait_until_cleared(candidate.hwnd, target, in_actions, Kind::Setup)?;
                notes.push(format!(
                    "attempt {attempt}: hosted setup hwnd={} no longer matches or is visible",
                    candidate.hwnd as usize
                ));
            }
        }
        if matching_windows(target, in_actions, Kind::Setup).is_empty() {
            notes.push(format!(
                "hosted ARM64 setup window cleared after {MAX_DISMISS_ATTEMPTS} dismissal attempts"
            ));
            Ok(notes)
        } else {
            Err("hosted ARM64 setup window returned after two dismissal attempts".to_string())
        }
    }

    fn prepare_start(target: &str, in_actions: bool, verbose: bool) -> Result<Vec<String>, String> {
        let mut notes = Vec::new();
        for attempt in 1..=MAX_DISMISS_ATTEMPTS {
            let candidates = matching_windows(target, in_actions, Kind::Start);
            if candidates.is_empty() {
                if verbose {
                    notes.push(format!(
                        "attempt {attempt}: no exact centre-occluding hosted Start CoreWindow; no window message sent"
                    ));
                }
                notes.extend(rejected_start_observations(target, in_actions));
                return Ok(notes);
            }
            for candidate in candidates {
                notes.push(format!(
                    "attempt {attempt}: hiding hosted Start hwnd={} pid={} rect={:?}; the shell process is not closed",
                    candidate.hwnd as usize,
                    candidate.process_id,
                    rectangle(candidate.rectangle)
                ));
                hide_start(candidate.hwnd);
                wait_until_cleared(candidate.hwnd, target, in_actions, Kind::Start)?;
                notes.push(format!(
                    "attempt {attempt}: hosted Start hwnd={} no longer matches the visible occlusion geometry",
                    candidate.hwnd as usize
                ));
            }
        }
        if matching_windows(target, in_actions, Kind::Start).is_empty() {
            Ok(notes)
        } else {
            Err("hosted Start window returned after two hide attempts".to_string())
        }
    }

    fn matching_windows(target: &str, in_actions: bool, kind: Kind) -> Vec<Candidate> {
        let (candidates, own_process) = desktop_candidates();
        candidates
            .into_iter()
            .filter(|candidate| matches_candidate(candidate, target, in_actions, own_process, kind))
            .collect()
    }

    fn desktop_candidates() -> (Vec<Candidate>, u32) {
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
        let candidates = [foreground, centre]
            .into_iter()
            .filter(|hwnd| seen.insert(*hwnd as usize))
            .filter_map(candidate)
            .collect();
        (candidates, own_process)
    }

    fn rejected_start_observations(target: &str, in_actions: bool) -> Vec<String> {
        let (candidates, own_process) = desktop_candidates();
        candidates
            .iter()
            .filter(|candidate| {
                candidate.class_name == "Windows.UI.Core.CoreWindow" && candidate.title == "Start"
            })
            .map(|candidate| {
                format!(
                    "observed Start but rejected it: hwnd={} pid={} own_pid={} rect={:?} visible={} iconic={} start_geometry={} matches={}",
                    candidate.hwnd as usize,
                    candidate.process_id,
                    own_process,
                    rectangle(candidate.rectangle),
                    candidate.visible,
                    candidate.iconic,
                    candidate.start_geometry,
                    matches_candidate(candidate, target, in_actions, own_process, Kind::Start)
                )
            })
            .collect()
    }

    fn matches_candidate(
        candidate: &Candidate,
        target: &str,
        in_actions: bool,
        own_process: u32,
        kind: Kind,
    ) -> bool {
        let identity_and_geometry = match kind {
            Kind::Setup => {
                is_hosted_arm64_setup(target, &candidate.class_name, &candidate.title, in_actions)
                    && candidate.covers_screen
            }
            Kind::Start => {
                is_hosted_arm64_start(target, &candidate.class_name, &candidate.title, in_actions)
                    && candidate.start_geometry
            }
        };
        // An iconic flag alone is not evidence that the pixels disappeared: the hosted Start
        // window can remain visible at the same occluding rectangle after SW_MINIMIZE. Visibility
        // and geometry therefore decide whether the occlusion is actually cleared.
        identity_and_geometry && candidate.visible && candidate.process_id != own_process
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
        let (valid, rectangle_ok, thread_id, visible, iconic, screen_width, screen_height) = unsafe {
            (
                IsWindow(hwnd) != 0,
                GetWindowRect(hwnd, &mut rectangle) != 0,
                GetWindowThreadProcessId(hwnd, &mut process_id),
                IsWindowVisible(hwnd) != 0,
                IsIconic(hwnd) != 0,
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
            start_geometry: start_geometry(
                (
                    rectangle.left,
                    rectangle.top,
                    rectangle.right,
                    rectangle.bottom,
                ),
                (screen_width, screen_height),
            ),
            rectangle,
            class_name: window_text(hwnd, false),
            title: window_text(hwnd, true),
            visible,
            iconic,
        })
    }

    fn rectangle(rectangle: RECT) -> [i32; 4] {
        [
            rectangle.left,
            rectangle.top,
            rectangle.right,
            rectangle.bottom,
        ]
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

    fn hide_start(hwnd: HWND) {
        // SAFETY: hwnd was fully matched as the hosted Start window. ShowWindowAsync is intended
        // for another thread's window. Its return describes previous visibility, not success, so
        // wait_until_cleared below verifies visibility and geometry instead of trusting that return.
        #[allow(unsafe_code)]
        unsafe {
            ShowWindowAsync(hwnd, SW_HIDE);
        }
    }

    fn wait_until_cleared(
        hwnd: HWND,
        target: &str,
        in_actions: bool,
        kind: Kind,
    ) -> Result<(), String> {
        // SAFETY: GetCurrentProcessId has no arguments or memory-safety preconditions.
        #[allow(unsafe_code)]
        let own_process = unsafe { GetCurrentProcessId() };
        let deadline = Instant::now() + DISMISS_TIMEOUT;
        loop {
            let remaining = candidate(hwnd).is_some_and(|candidate| {
                matches_candidate(&candidate, target, in_actions, own_process, kind)
            });
            if !remaining {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(format!(
                    "{} hwnd={} still matches after {} seconds",
                    kind.description(),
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

    #[test]
    fn start_match_and_geometry_are_equally_narrow() {
        assert!(is_hosted_arm64_start(
            "aarch64-pc-windows-msvc",
            "Windows.UI.Core.CoreWindow",
            "Start",
            true
        ));
        assert!(!is_hosted_arm64_start(
            "x86_64-pc-windows-msvc",
            "Windows.UI.Core.CoreWindow",
            "Start",
            true
        ));
        assert!(!is_hosted_arm64_start(
            "aarch64-pc-windows-msvc",
            "Windows.UI.Core.CoreWindow",
            "Start ",
            true
        ));
        assert!(!is_hosted_arm64_start(
            "aarch64-pc-windows-msvc",
            "Windows.UI.Core.CoreWindow",
            "Start",
            false
        ));
        assert!(start_geometry((0, 0, 1024, 720), (1024, 768)));
        assert!(start_geometry((0, 0, 1024, 768), (1024, 768)));
        assert!(!start_geometry((0, 0, 1024, 300), (1024, 768)));
        assert!(!start_geometry((10, 0, 1024, 720), (1024, 768)));
        assert!(!start_geometry((0, 0, 800, 720), (1024, 768)));
        assert!(!start_geometry((0, 0, 1024, 720), (0, 768)));
    }
}
