//! Narrow hosted-ARM64 occluder handling for the external prototype driver.
//!
//! The product never calls this module. Only exact full-screen Microsoft account setup, visible
//! centre-occluding Start, or the repeatedly observed proportionally exact hosted Search
//! CoreWindow on an Actions ARM64 runner are dismissed. Class, title, geometry, and PID must all
//! match. Every dismissal is verified; repeated failure fails the run.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, IsWindow, IsWindowVisible, PostMessageW, SM_CXSCREEN, SM_CYSCREEN,
    SW_HIDE, ShowWindowAsync, WM_CLOSE, WindowFromPoint,
};

const POLL_INTERVAL: Duration = Duration::from_millis(50);
const CLEAR_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_DISMISS_ATTEMPTS: usize = 2;

pub struct HostedDesktopMonitor {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<Result<Vec<String>, String>>>,
}

impl HostedDesktopMonitor {
    pub fn start(target: &str, child_process_id: u32) -> Option<Self> {
        if !target.starts_with("aarch64-")
            || std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        {
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let thread = thread::spawn(move || monitor_loop(thread_stop, child_process_id));
        Some(Self {
            stop,
            thread: Some(thread),
        })
    }

    pub fn finish(mut self) -> Result<Vec<String>, String> {
        self.stop.store(true, Ordering::Relaxed);
        match self.thread.take() {
            Some(thread) => thread
                .join()
                .map_err(|_| "hosted desktop monitor panicked".to_owned())?,
            None => Ok(Vec::new()),
        }
    }
}

impl Drop for HostedDesktopMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[derive(Debug)]
struct Candidate {
    hwnd: HWND,
    process_id: u32,
    rectangle: RECT,
    screen_width: i32,
    screen_height: i32,
    visible: bool,
    class_name: String,
    title: String,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum OccluderKind {
    Setup,
    Start,
    Search,
}

impl OccluderKind {
    fn description(self) -> &'static str {
        match self {
            Self::Setup => "Microsoft account setup",
            Self::Start => "Start",
            Self::Search => "Search",
        }
    }
}

impl Candidate {
    fn contains_screen_centre(&self) -> bool {
        let centre_x = self.screen_width / 2;
        let centre_y = self.screen_height / 2;
        self.rectangle.left <= centre_x
            && centre_x < self.rectangle.right
            && self.rectangle.top <= centre_y
            && centre_y < self.rectangle.bottom
    }

    fn has_exact_hosted_search_geometry(&self) -> bool {
        // Observed twice on the hosted 1024x768 ARM64 desktop as [112,36,912,720]. Require the
        // exact same proportions at other resolutions; no tolerant match against arbitrary Search
        // windows is permitted. i64 prevents multiplication overflow.
        i64::from(self.rectangle.left) * 1_024 == i64::from(self.screen_width) * 112
            && i64::from(self.rectangle.top) * 768 == i64::from(self.screen_height) * 36
            && i64::from(self.rectangle.right) * 1_024 == i64::from(self.screen_width) * 912
            && i64::from(self.rectangle.bottom) * 768 == i64::from(self.screen_height) * 720
    }

    fn occluder_kind(&self, own_process_id: u32, child_process_id: u32) -> Option<OccluderKind> {
        if !self.visible
            || self.process_id == own_process_id
            || self.process_id == child_process_id
            || self.screen_width <= 0
            || self.screen_height <= 0
            || self.class_name != "Windows.UI.Core.CoreWindow"
            || !self.contains_screen_centre()
        {
            return None;
        }
        match self.title.as_str() {
            "Microsoft account"
                if self.rectangle.left == 0
                    && self.rectangle.top == 0
                    && self.rectangle.right == self.screen_width
                    && self.rectangle.bottom == self.screen_height =>
            {
                Some(OccluderKind::Setup)
            }
            "Start"
                if self.rectangle.left == 0
                    && self.rectangle.top == 0
                    && self.rectangle.right == self.screen_width
                    && self.rectangle.bottom.saturating_mul(2) >= self.screen_height =>
            {
                Some(OccluderKind::Start)
            }
            "Search" if self.has_exact_hosted_search_geometry() => Some(OccluderKind::Search),
            _ => None,
        }
    }
}

pub fn observations(child_process_id: u32) -> Vec<String> {
    let own_process_id = std::process::id();
    desktop_candidates()
        .iter()
        .map(|candidate| {
            format!(
                "hwnd={} pid={} own_pid={own_process_id} child_pid={child_process_id} class={:?} title={:?} rect={:?} screen={}x{} visible={} occluder={:?}",
                candidate.hwnd.0 as usize,
                candidate.process_id,
                candidate.class_name,
                candidate.title,
                [
                    candidate.rectangle.left,
                    candidate.rectangle.top,
                    candidate.rectangle.right,
                    candidate.rectangle.bottom,
                ],
                candidate.screen_width,
                candidate.screen_height,
                candidate.visible,
                candidate.occluder_kind(own_process_id, child_process_id),
            )
        })
        .collect()
}

#[derive(Default)]
struct Attempt {
    dismissals: usize,
    waiting_since: Option<Instant>,
    clear_recorded: bool,
}

fn monitor_loop(
    stop: Arc<AtomicBool>,
    child_process_id: u32,
) -> Result<Vec<String>, String> {
    let own_process_id = std::process::id();
    let mut attempts: BTreeMap<(usize, OccluderKind), Attempt> = BTreeMap::new();
    let mut notes = Vec::new();
    let mut unique_notes = BTreeSet::new();
    let mut failure = None;
    while !stop.load(Ordering::Relaxed) {
        let candidates = desktop_candidates();
        let mut matching = BTreeSet::new();
        for candidate in &candidates {
            let Some(kind) = candidate.occluder_kind(own_process_id, child_process_id) else {
                continue;
            };
            let hwnd = candidate.hwnd.0 as usize;
            let key = (hwnd, kind);
            matching.insert(key);
            let attempt = attempts.entry(key).or_default();
            let should_dismiss = attempt.waiting_since.is_none_or(|since| {
                since.elapsed() >= CLEAR_TIMEOUT && attempt.dismissals < MAX_DISMISS_ATTEMPTS
            });
            if should_dismiss && attempt.dismissals < MAX_DISMISS_ATTEMPTS {
                match dismiss(candidate.hwnd, kind) {
                    Ok(action) => {
                        attempt.dismissals += 1;
                        attempt.waiting_since = Some(Instant::now());
                        attempt.clear_recorded = false;
                        let note = format!(
                            "{action} hwnd={hwnd} pid={} attempt={}/{} rect={:?}; owning shell process was not closed",
                            candidate.process_id,
                            attempt.dismissals,
                            MAX_DISMISS_ATTEMPTS,
                            [
                                candidate.rectangle.left,
                                candidate.rectangle.top,
                                candidate.rectangle.right,
                                candidate.rectangle.bottom,
                            ]
                        );
                        if unique_notes.insert(note.clone()) {
                            notes.push(note);
                        }
                    }
                    Err(error) => {
                        attempt.waiting_since = Some(Instant::now());
                        if failure.is_none() {
                            failure = Some(format!(
                                "could not dismiss exact hosted {} hwnd={hwnd}: {error}",
                                kind.description()
                            ));
                        }
                    }
                }
            } else if attempt.waiting_since.is_some_and(|since| since.elapsed() >= CLEAR_TIMEOUT)
                || (attempt.waiting_since.is_none()
                    && attempt.dismissals >= MAX_DISMISS_ATTEMPTS)
            {
                if failure.is_none() {
                    failure = Some(format!(
                        "exact hosted {} hwnd={hwnd} pid={} still matches after {} dismissal attempts",
                        kind.description(),
                        candidate.process_id,
                        attempt.dismissals
                    ));
                }
            }
        }
        for ((hwnd, kind), attempt) in &mut attempts {
            if !matching.contains(&(*hwnd, *kind))
                && attempt.dismissals > 0
                && !attempt.clear_recorded
            {
                attempt.waiting_since = None;
                attempt.clear_recorded = true;
                let note = format!(
                    "hosted {} hwnd={hwnd} no longer matches visible occlusion geometry",
                    kind.description()
                );
                if unique_notes.insert(note.clone()) {
                    notes.push(note);
                }
            }
        }
        thread::sleep(POLL_INTERVAL);
    }
    match failure {
        Some(error) => Err(format!("{error}; notes={notes:?}")),
        None => Ok(notes),
    }
}

fn dismiss(hwnd: HWND, kind: OccluderKind) -> Result<&'static str, String> {
    match kind {
        OccluderKind::Setup => {
            post_close_setup(hwnd)?;
            Ok("posted WM_CLOSE to exact hosted Microsoft account setup")
        }
        OccluderKind::Start => {
            hide_occluder(hwnd);
            Ok("hid exact hosted Start")
        }
        OccluderKind::Search => {
            hide_occluder(hwnd);
            Ok("hid exact proportionally matched hosted Search")
        }
    }
}

#[allow(unsafe_code)]
fn desktop_candidates() -> Vec<Candidate> {
    // SAFETY: these desktop queries borrow live HWNDs and write only to valid local outputs. A
    // window may disappear during inspection, in which case its failed query is skipped.
    unsafe {
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);
        let centre = POINT {
            x: screen_width / 2,
            y: screen_height / 2,
        };
        let mut seen = BTreeSet::new();
        [GetForegroundWindow(), WindowFromPoint(centre)]
            .into_iter()
            .filter(|hwnd| !hwnd.0.is_null() && seen.insert(hwnd.0 as usize))
            .filter_map(|hwnd| candidate(hwnd, screen_width, screen_height))
            .collect()
    }
}

#[allow(unsafe_code)]
fn candidate(hwnd: HWND, screen_width: i32, screen_height: i32) -> Option<Candidate> {
    // SAFETY: hwnd comes from the live desktop; all output pointers refer to writable locals.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return None;
        }
        let mut rectangle = RECT::default();
        GetWindowRect(hwnd, &mut rectangle).ok()?;
        let mut process_id = 0;
        if GetWindowThreadProcessId(hwnd, Some(&mut process_id)) == 0 {
            return None;
        }
        let class_name = window_text(hwnd, false);
        let title = window_text(hwnd, true);
        Some(Candidate {
            hwnd,
            process_id,
            rectangle,
            screen_width,
            screen_height,
            visible: IsWindowVisible(hwnd).as_bool(),
            class_name,
            title,
        })
    }
}

#[allow(unsafe_code)]
fn window_text(hwnd: HWND, title: bool) -> String {
    let mut buffer = [0_u16; 256];
    // SAFETY: the full buffer is writable and its length fits i32. The HWND is only borrowed.
    let length = unsafe {
        if title {
            GetWindowTextW(hwnd, &mut buffer)
        } else {
            GetClassNameW(hwnd, &mut buffer)
        }
    };
    let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
    String::from_utf16_lossy(&buffer[..length])
}

#[allow(unsafe_code)]
fn post_close_setup(hwnd: HWND) -> Result<(), String> {
    // SAFETY: the caller matched the exact full-screen hosted setup window. Zero WPARAM/LPARAM are
    // the defined WM_CLOSE payload; this closes that window, not the owning shell process.
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }
        .map_err(|error| format!("PostMessageW(WM_CLOSE) to hosted setup failed: {error}"))
}

#[allow(unsafe_code)]
fn hide_occluder(hwnd: HWND) {
    // SAFETY: the caller matched an exact hosted Start/Search identity and geometry.
    // ShowWindowAsync is intended for another thread's window. Its return is previous visibility,
    // not success; the monitor verifies visible geometry instead of trusting that return.
    let _ = unsafe { ShowWindowAsync(hwnd, SW_HIDE) };
}
