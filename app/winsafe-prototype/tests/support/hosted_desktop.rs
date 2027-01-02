//! Narrow hosted-ARM64 occluder handling for the external prototype driver.
//!
//! The product never calls this module. Only a visible, centre-occluding `Start` CoreWindow on an
//! Actions ARM64 runner is hidden, and only after its class, title, geometry, and PID all match.
//! Every hide is verified by a later desktop query; two failed attempts fail the evidence run.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetSystemMetrics, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, IsWindow, IsWindowVisible, SM_CXSCREEN, SM_CYSCREEN, SW_HIDE,
    ShowWindowAsync, WindowFromPoint,
};

const POLL_INTERVAL: Duration = Duration::from_millis(50);
const CLEAR_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_HIDE_ATTEMPTS: usize = 2;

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

impl Candidate {
    fn is_occluding_start(&self, own_process_id: u32, child_process_id: u32) -> bool {
        let centre_x = self.screen_width / 2;
        let centre_y = self.screen_height / 2;
        self.class_name == "Windows.UI.Core.CoreWindow"
            && self.title == "Start"
            && self.visible
            && self.process_id != own_process_id
            && self.process_id != child_process_id
            && self.screen_width > 0
            && self.screen_height > 0
            && self.rectangle.left == 0
            && self.rectangle.top == 0
            && self.rectangle.right == self.screen_width
            && self.rectangle.bottom.saturating_mul(2) >= self.screen_height
            && self.rectangle.left <= centre_x
            && centre_x < self.rectangle.right
            && self.rectangle.top <= centre_y
            && centre_y < self.rectangle.bottom
    }
}

pub fn observations(child_process_id: u32) -> Vec<String> {
    let own_process_id = std::process::id();
    desktop_candidates()
        .iter()
        .map(|candidate| {
            format!(
                "hwnd={} pid={} own_pid={own_process_id} child_pid={child_process_id} class={:?} title={:?} rect={:?} screen={}x{} visible={} exact_start={} occluding_match={}",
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
                candidate.class_name == "Windows.UI.Core.CoreWindow" && candidate.title == "Start",
                candidate.is_occluding_start(own_process_id, child_process_id),
            )
        })
        .collect()
}

#[derive(Default)]
struct Attempt {
    hides: usize,
    waiting_since: Option<Instant>,
    clear_recorded: bool,
}

fn monitor_loop(
    stop: Arc<AtomicBool>,
    child_process_id: u32,
) -> Result<Vec<String>, String> {
    let own_process_id = std::process::id();
    let mut attempts: BTreeMap<usize, Attempt> = BTreeMap::new();
    let mut notes = Vec::new();
    let mut unique_notes = BTreeSet::new();
    let mut failure = None;
    while !stop.load(Ordering::Relaxed) {
        let candidates = desktop_candidates();
        let mut matching = BTreeSet::new();
        for candidate in candidates
            .iter()
            .filter(|candidate| candidate.is_occluding_start(own_process_id, child_process_id))
        {
            let key = candidate.hwnd.0 as usize;
            matching.insert(key);
            let attempt = attempts.entry(key).or_default();
            let should_hide = attempt.waiting_since.is_none_or(|since| {
                since.elapsed() >= CLEAR_TIMEOUT && attempt.hides < MAX_HIDE_ATTEMPTS
            });
            if should_hide && attempt.hides < MAX_HIDE_ATTEMPTS {
                hide_start(candidate.hwnd);
                attempt.hides += 1;
                attempt.waiting_since = Some(Instant::now());
                attempt.clear_recorded = false;
                let note = format!(
                    "hid exact hosted Start hwnd={key} pid={} attempt={}/{} rect={:?}; shell process was not closed",
                    candidate.process_id,
                    attempt.hides,
                    MAX_HIDE_ATTEMPTS,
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
            } else if attempt.waiting_since.is_some_and(|since| since.elapsed() >= CLEAR_TIMEOUT)
                || (attempt.waiting_since.is_none() && attempt.hides >= MAX_HIDE_ATTEMPTS)
            {
                if failure.is_none() {
                    failure = Some(format!(
                        "exact hosted Start hwnd={key} pid={} still matches after {} hide attempts",
                        candidate.process_id, attempt.hides
                    ));
                }
            }
        }
        for (key, attempt) in &mut attempts {
            if !matching.contains(key) && attempt.hides > 0 && !attempt.clear_recorded {
                attempt.waiting_since = None;
                attempt.clear_recorded = true;
                let note = format!("hosted Start hwnd={key} no longer matches visible occlusion geometry");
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
fn hide_start(hwnd: HWND) {
    // SAFETY: the caller matched the exact hosted Start identity and geometry. ShowWindowAsync is
    // intended for another thread's window. Its return is previous visibility, not success; the
    // monitor therefore verifies the visible geometry on subsequent queries instead of trusting it.
    let _ = unsafe { ShowWindowAsync(hwnd, SW_HIDE) };
}
