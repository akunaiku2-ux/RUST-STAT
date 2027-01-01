//! Direct Microsoft UI Automation client evidence for the real prototype child process.
//!
//! This is a Rust COM client, not a child-reported AccessKit snapshot. It proves a bounded set of
//! native names/roles plus UIA SetFocus and Invoke action requests. It also records one bounded
//! native second-window lifecycle/style/client-size observation. It is not NVDA speech, physical
//! input, exhaustive tree coverage, accessibility conformance, mixed-DPI, or complete G11 evidence.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{HWND, LPARAM, S_FALSE, S_OK, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation, IUIAutomationElement, IUIAutomationElement2,
    IUIAutomationInvokePattern, Polite, TreeScope_Descendants, UIA_ButtonControlTypeId,
    UIA_DataItemControlTypeId, UIA_EditControlTypeId, UIA_ImageControlTypeId, UIA_InvokePatternId,
    UIA_StatusBarControlTypeId, UIA_TableControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
};
use windows::core::{BSTR, HSTRING, Interface as _, PCWSTR};
use windows_sys::Win32::Foundation::{GetLastError, RECT};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetClientRect, GetWindowLongPtrW, IsWindow, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOZORDER, SetWindowPos, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU,
    WS_THICKFRAME,
};

const WINDOW_TITLE: &str = "Nalar — A-009 eframe candidate";
const SECOND_WINDOW_TITLE: &str = "Nalar — second window";
const WINDOW_TIMEOUT: Duration = Duration::from_secs(45);
const TREE_TIMEOUT: Duration = Duration::from_secs(45);
const ACTION_TIMEOUT: Duration = Duration::from_secs(15);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(15);
const POLL_INTERVAL: Duration = Duration::from_millis(100);
const MAX_CONTROL_ELEMENTS: i32 = 20_000;

#[derive(Clone, Copy)]
struct Requirement {
    key: &'static str,
    name: &'static str,
    control_type: windows::Win32::UI::Accessibility::UIA_CONTROLTYPE_ID,
    aria_role: &'static str,
    keyboard_focusable: Option<bool>,
}

const INITIAL_REQUIREMENTS: &[Requirement] = &[
    Requirement {
        key: "language",
        name: "EN / ID",
        control_type: UIA_ButtonControlTypeId,
        aria_role: "button",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "search",
        name: "Cari data",
        control_type: UIA_EditControlTypeId,
        aria_role: "textbox",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "copy",
        name: "Salin TSV + HTML",
        control_type: UIA_ButtonControlTypeId,
        aria_role: "button",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "grid",
        name: "Grid virtual 1.000.000 × 50",
        control_type: UIA_TableControlTypeId,
        aria_role: "table",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "cell",
        name: "R1C1 1",
        control_type: UIA_DataItemControlTypeId,
        aria_role: "gridcell",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "column",
        name: "C1",
        control_type: UIA_DataItemControlTypeId,
        aria_role: "columnheader",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "row",
        name: "R1",
        control_type: UIA_DataItemControlTypeId,
        aria_role: "rowheader",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "status",
        name: "Status aplikasi",
        control_type: UIA_StatusBarControlTypeId,
        aria_role: "status",
        keyboard_focusable: Some(false),
    },
    Requirement {
        key: "chart",
        name: "Grafik 5.000 titik",
        control_type: UIA_ImageControlTypeId,
        aria_role: "img",
        keyboard_focusable: Some(false),
    },
    Requirement {
        key: "second",
        name: "Jendela kedua",
        control_type: UIA_ButtonControlTypeId,
        aria_role: "button",
        keyboard_focusable: Some(true),
    },
];

const AFTER_INVOKE_REQUIREMENTS: &[Requirement] = &[
    Requirement {
        key: "language",
        name: "ID / EN",
        control_type: UIA_ButtonControlTypeId,
        aria_role: "button",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "search",
        name: "Search data",
        control_type: UIA_EditControlTypeId,
        aria_role: "textbox",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "copy",
        name: "Copy TSV + HTML",
        control_type: UIA_ButtonControlTypeId,
        aria_role: "button",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "grid",
        name: "Virtual grid 1,000,000 × 50",
        control_type: UIA_TableControlTypeId,
        aria_role: "table",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "cell",
        name: "R1C1 1",
        control_type: UIA_DataItemControlTypeId,
        aria_role: "gridcell",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "column",
        name: "C1",
        control_type: UIA_DataItemControlTypeId,
        aria_role: "columnheader",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "row",
        name: "R1",
        control_type: UIA_DataItemControlTypeId,
        aria_role: "rowheader",
        keyboard_focusable: Some(true),
    },
    Requirement {
        key: "status",
        name: "Application status",
        control_type: UIA_StatusBarControlTypeId,
        aria_role: "status",
        keyboard_focusable: Some(false),
    },
    Requirement {
        key: "chart",
        name: "5,000-point chart",
        control_type: UIA_ImageControlTypeId,
        aria_role: "img",
        keyboard_focusable: Some(false),
    },
    Requirement {
        key: "second",
        name: "Second window",
        control_type: UIA_ButtonControlTypeId,
        aria_role: "button",
        keyboard_focusable: Some(true),
    },
];

const SECOND_WINDOW_REQUIREMENTS: &[Requirement] = &[Requirement {
    key: "close",
    name: "Close second window",
    control_type: UIA_ButtonControlTypeId,
    // Standard Win32 providers expose their role through UIA ControlType, not ARIA metadata.
    aria_role: "",
    keyboard_focusable: Some(true),
}];

#[derive(Clone, Debug)]
struct ElementIdentity {
    name: String,
    control_type: i32,
    aria_role: String,
}

#[derive(Clone, Debug)]
struct BoundingRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl BoundingRect {
    fn width(&self) -> i64 {
        i64::from(self.right) - i64::from(self.left)
    }

    fn height(&self) -> i64 {
        i64::from(self.bottom) - i64::from(self.top)
    }

    fn validate(&self, key: &str) -> Result<(), String> {
        if self.width() <= 0 || self.height() <= 0 {
            return Err(format!(
                "UIA element {key} has empty bounds: left={} top={} right={} bottom={}",
                self.left, self.top, self.right, self.bottom
            ));
        }
        Ok(())
    }

    fn to_json(&self) -> Value {
        json!({
            "left": self.left,
            "top": self.top,
            "right": self.right,
            "bottom": self.bottom,
            "width": self.width(),
            "height": self.height(),
        })
    }
}

#[derive(Clone, Debug)]
struct ElementRecord {
    name: String,
    control_type: i32,
    aria_role: String,
    process_id: i32,
    automation_id: String,
    framework_id: String,
    keyboard_focusable: bool,
    focused: bool,
    enabled: bool,
    offscreen: bool,
    bounds: BoundingRect,
}

impl ElementRecord {
    fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "control_type": self.control_type,
            "aria_role": self.aria_role,
            "process_id": self.process_id,
            "automation_id": self.automation_id,
            "framework_id": self.framework_id,
            "keyboard_focusable": self.keyboard_focusable,
            "focused": self.focused,
            "enabled": self.enabled,
            "offscreen": self.offscreen,
            "bounds": self.bounds.to_json(),
        })
    }
}

struct Snapshot {
    root: ElementRecord,
    elements: Vec<IUIAutomationElement>,
    matches: BTreeMap<&'static str, usize>,
    records: BTreeMap<&'static str, ElementRecord>,
}

struct Inspection {
    report: Value,
    initial_elements: usize,
    after_elements: usize,
}

#[derive(Debug, Eq, PartialEq)]
struct GithubIdentity {
    head_sha: String,
    run_id: u64,
    run_attempt: u32,
    workflow: String,
    event_name: String,
    run_url: String,
}

impl GithubIdentity {
    fn to_json(&self) -> Value {
        json!({
            "status": "github-actions",
            "head_sha": self.head_sha,
            "run_id": self.run_id.to_string(),
            "run_attempt": self.run_attempt,
            "workflow": self.workflow,
            "event_name": self.event_name,
            "run_url": self.run_url,
        })
    }
}

fn identity_env(
    get: &mut impl FnMut(&str) -> Result<String, String>,
    name: &str,
) -> Result<String, String> {
    get(name).map_err(|error| format!("cannot read {name}: {error}"))
}

fn identity_text(value: String, name: &str) -> Result<String, String> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(format!("{name} is empty or contains control characters"));
    }
    Ok(value)
}

fn positive_decimal(value: String, name: &str) -> Result<u64, String> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "{name} is not a canonical positive decimal integer"
        ));
    }
    let parsed = value
        .parse::<u64>()
        .map_err(|_| format!("{name} is outside the u64 range"))?;
    if parsed == 0 || parsed.to_string() != value {
        return Err(format!(
            "{name} is not a canonical positive decimal integer"
        ));
    }
    Ok(parsed)
}

fn github_identity_from(
    mut get: impl FnMut(&str) -> Result<String, String>,
) -> Result<GithubIdentity, String> {
    let head_sha = identity_env(&mut get, "GITHUB_SHA")?;
    if head_sha.len() != 40
        || !head_sha
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err(format!("GITHUB_SHA is not a 40-digit hex ID: {head_sha:?}"));
    }
    let run_id = positive_decimal(identity_env(&mut get, "GITHUB_RUN_ID")?, "GITHUB_RUN_ID")?;
    let run_attempt = u32::try_from(positive_decimal(
        identity_env(&mut get, "GITHUB_RUN_ATTEMPT")?,
        "GITHUB_RUN_ATTEMPT",
    )?)
    .map_err(|_| "GITHUB_RUN_ATTEMPT exceeds u32".to_owned())?;
    let workflow = identity_text(
        identity_env(&mut get, "GITHUB_WORKFLOW")?,
        "GITHUB_WORKFLOW",
    )?;
    let event_name = identity_text(
        identity_env(&mut get, "GITHUB_EVENT_NAME")?,
        "GITHUB_EVENT_NAME",
    )?;
    let server = identity_env(&mut get, "GITHUB_SERVER_URL")?;
    if server != "https://github.com" {
        return Err(format!(
            "GITHUB_SERVER_URL must be https://github.com for this evidence: {server:?}"
        ));
    }
    let repository = identity_env(&mut get, "GITHUB_REPOSITORY")?;
    let mut repository_parts = repository.split('/');
    let owner = repository_parts.next().unwrap_or_default();
    let name = repository_parts.next().unwrap_or_default();
    let valid_part = |part: &str| {
        !part.is_empty()
            && part.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
            })
    };
    if !valid_part(owner) || !valid_part(name) || repository_parts.next().is_some() {
        return Err(format!("GITHUB_REPOSITORY is invalid: {repository:?}"));
    }
    let run_url = format!("{server}/{repository}/actions/runs/{run_id}");
    Ok(GithubIdentity {
        head_sha: head_sha.to_ascii_lowercase(),
        run_id,
        run_attempt,
        workflow,
        event_name,
        run_url,
    })
}

fn evidence_identity() -> Result<Value, String> {
    match std::env::var("GITHUB_ACTIONS") {
        Ok(value) if value == "true" => {
            github_identity_from(|name| std::env::var(name).map_err(|error| error.to_string()))
                .map(|identity| identity.to_json())
        }
        Ok(value) if value.is_empty() || value == "false" => Ok(json!({
            "status": "local-unbound",
            "head_sha": null,
            "run_id": null,
            "run_attempt": null,
        })),
        Ok(value) => Err(format!("GITHUB_ACTIONS has invalid value {value:?}")),
        Err(std::env::VarError::NotPresent) => Ok(json!({
            "status": "local-unbound",
            "head_sha": null,
            "run_id": null,
            "run_attempt": null,
        })),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err("GITHUB_ACTIONS is not valid Unicode".to_owned())
        }
    }
}

struct ComApartment {
    initialization_result: i32,
}

impl ComApartment {
    #[allow(unsafe_code)]
    fn new() -> Result<Self, String> {
        // SAFETY: CoInitializeEx initializes this test thread; every interface created below is
        // dropped before this guard. Both S_OK and S_FALSE acquire a reference that must be balanced.
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        result
            .ok()
            .map_err(|error| format!("CoInitializeEx failed: {error}"))?;
        Ok(Self {
            initialization_result: result.0,
        })
    }
}

impl Drop for ComApartment {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        // SAFETY: this guard balances every successful initialization, including S_FALSE, on this
        // same thread. Interface values are declared after the guard and therefore drop first.
        unsafe { CoUninitialize() }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn target_triple() -> Result<&'static str, String> {
    match std::env::consts::ARCH {
        "x86_64" => Ok("x86_64-pc-windows-msvc"),
        "aarch64" => Ok("aarch64-pc-windows-msvc"),
        other => Err(format!(
            "unsupported Windows prototype architecture: {other}"
        )),
    }
}

fn bstr_string(value: BSTR, field: &str) -> Result<String, String> {
    String::from_utf16(&value).map_err(|error| format!("{field} is not valid UTF-16: {error}"))
}

#[allow(unsafe_code)]
fn element_identity(element: &IUIAutomationElement) -> Result<ElementIdentity, String> {
    // SAFETY: element is a live COM interface returned by CUIAutomation on this thread. These
    // generated methods borrow the interface and return owned values; no raw pointer is dereferenced.
    let (name, control_type, aria_role) = unsafe {
        (
            element.CurrentName(),
            element.CurrentControlType(),
            element.CurrentAriaRole(),
        )
    };
    Ok(ElementIdentity {
        name: bstr_string(
            name.map_err(|error| format!("UIA CurrentName failed: {error}"))?,
            "name",
        )?,
        control_type: control_type
            .map_err(|error| format!("UIA CurrentControlType failed: {error}"))?
            .0,
        aria_role: bstr_string(
            aria_role.map_err(|error| format!("UIA CurrentAriaRole failed: {error}"))?,
            "aria role",
        )?,
    })
}

#[allow(unsafe_code)]
fn element_record(element: &IUIAutomationElement) -> Result<ElementRecord, String> {
    let identity = element_identity(element)?;
    // SAFETY: the same live COM interface is borrowed for these property reads. Every returned
    // BSTR is converted to an owned Rust String before the next cross-process call.
    let (
        process_id,
        automation_id,
        framework_id,
        keyboard_focusable,
        focused,
        enabled,
        offscreen,
        bounds,
    ) = unsafe {
        (
            element.CurrentProcessId(),
            element.CurrentAutomationId(),
            element.CurrentFrameworkId(),
            element.CurrentIsKeyboardFocusable(),
            element.CurrentHasKeyboardFocus(),
            element.CurrentIsEnabled(),
            element.CurrentIsOffscreen(),
            element.CurrentBoundingRectangle(),
        )
    };
    let bounds = bounds.map_err(|error| format!("UIA CurrentBoundingRectangle failed: {error}"))?;
    Ok(ElementRecord {
        name: identity.name,
        control_type: identity.control_type,
        aria_role: identity.aria_role,
        process_id: process_id.map_err(|error| format!("UIA CurrentProcessId failed: {error}"))?,
        automation_id: bstr_string(
            automation_id.map_err(|error| format!("UIA CurrentAutomationId failed: {error}"))?,
            "automation ID",
        )?,
        framework_id: bstr_string(
            framework_id.map_err(|error| format!("UIA CurrentFrameworkId failed: {error}"))?,
            "framework ID",
        )?,
        keyboard_focusable: keyboard_focusable
            .map_err(|error| format!("UIA CurrentIsKeyboardFocusable failed: {error}"))?
            .as_bool(),
        focused: focused
            .map_err(|error| format!("UIA CurrentHasKeyboardFocus failed: {error}"))?
            .as_bool(),
        enabled: enabled
            .map_err(|error| format!("UIA CurrentIsEnabled failed: {error}"))?
            .as_bool(),
        offscreen: offscreen
            .map_err(|error| format!("UIA CurrentIsOffscreen failed: {error}"))?
            .as_bool(),
        bounds: BoundingRect {
            left: bounds.left,
            top: bounds.top,
            right: bounds.right,
            bottom: bounds.bottom,
        },
    })
}

fn find_window(process_id: u32) -> Result<Option<HWND>, String> {
    find_window_titled(process_id, WINDOW_TITLE)
}

#[allow(unsafe_code)]
fn find_window_titled(process_id: u32, title: &str) -> Result<Option<HWND>, String> {
    let wide_title = HSTRING::from(title);
    // SAFETY: the class pointer is null and title is a live, null-terminated HSTRING for this call.
    let hwnd = match unsafe { FindWindowW(PCWSTR::null(), &wide_title) } {
        Ok(hwnd) => hwnd,
        Err(_) => return Ok(None),
    };
    let mut actual_process_id = 0;
    // SAFETY: actual_process_id is writable and hwnd was returned by FindWindowW.
    if unsafe { GetWindowThreadProcessId(hwnd, Some(&mut actual_process_id)) } == 0 {
        return Err(format!(
            "GetWindowThreadProcessId failed for prototype window {title:?}"
        ));
    }
    if actual_process_id != process_id {
        return Err(format!(
            "prototype title {title:?} belongs to process {actual_process_id}, not child {process_id}"
        ));
    }
    // SAFETY: IsWindowVisible accepts the HWND value and retains no Rust pointer.
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return Ok(None);
    }
    Ok(Some(hwnd))
}

fn wait_for_window(child: &mut Child, process_id: u32) -> Result<HWND, String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype before UIA: {error}"))?
        {
            return Err(format!("prototype exited before UIA inspection: {status}"));
        }
        if let Some(hwnd) = find_window(process_id)? {
            return Ok(hwnd);
        }
        if started.elapsed() >= WINDOW_TIMEOUT {
            return Err(format!(
                "prototype window {WINDOW_TITLE:?} did not appear within {WINDOW_TIMEOUT:?}"
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn sys_hwnd(hwnd: HWND) -> windows_sys::Win32::Foundation::HWND {
    hwnd.0 as windows_sys::Win32::Foundation::HWND
}

fn wait_for_second_window(
    child: &mut Child,
    process_id: u32,
    main_hwnd: HWND,
) -> Result<HWND, String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype before second window: {error}"))?
        {
            return Err(format!(
                "prototype exited before second window appeared: {status}"
            ));
        }
        if let Some(hwnd) = find_window_titled(process_id, SECOND_WINDOW_TITLE)? {
            if hwnd == main_hwnd {
                return Err("second-window title resolved to the main HWND".to_owned());
            }
            return Ok(hwnd);
        }
        if started.elapsed() >= WINDOW_TIMEOUT {
            return Err(format!(
                "second window {SECOND_WINDOW_TITLE:?} did not appear within {WINDOW_TIMEOUT:?}"
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

#[allow(unsafe_code)]
fn wait_for_second_window_closed(
    child: &mut Child,
    process_id: u32,
    main_hwnd: HWND,
    second_hwnd: HWND,
) -> Result<(), String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype during second-window close: {error}"))?
        {
            return Err(format!(
                "main prototype exited instead of only closing the second window: {status}"
            ));
        }
        // SAFETY: IsWindow only examines the HWND value. The main window is independently
        // revalidated below before a destroyed second HWND is accepted as a successful close.
        if unsafe { IsWindow(sys_hwnd(second_hwnd)) } == 0 {
            let current_main = find_window(process_id)?
                .ok_or_else(|| "main window disappeared after second-window close".to_owned())?;
            if current_main != main_hwnd {
                return Err("main HWND changed after second-window close".to_owned());
            }
            return Ok(());
        }
        if started.elapsed() >= ACTION_TIMEOUT {
            return Err(format!(
                "second HWND {} still exists after Invoke(Close) within {ACTION_TIMEOUT:?}",
                second_hwnd.0 as usize
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

#[allow(unsafe_code)]
fn read_snapshot(
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    requirements: &[Requirement],
) -> Result<Snapshot, String> {
    // SAFETY: automation and hwnd identify the validated child window. The condition and array are
    // owned COM interfaces; all calls occur on the thread that initialized the COM apartment.
    let root = unsafe { automation.ElementFromHandle(hwnd) }
        .map_err(|error| format!("IUIAutomation.ElementFromHandle failed: {error}"))?;
    // SAFETY: automation is the live client created on this COM thread.
    let condition = unsafe { automation.ControlViewCondition() }
        .map_err(|error| format!("IUIAutomation.ControlViewCondition failed: {error}"))?;
    // SAFETY: root and condition are live interfaces; Descendants is a valid tree scope.
    let array = unsafe { root.FindAll(TreeScope_Descendants, &condition) }
        .map_err(|error| format!("IUIAutomationElement.FindAll failed: {error}"))?;
    // SAFETY: array is the live result of FindAll and remains owned by this function.
    let length = unsafe { array.Length() }
        .map_err(|error| format!("IUIAutomationElementArray.Length failed: {error}"))?;
    if !(0..=MAX_CONTROL_ELEMENTS).contains(&length) {
        return Err(format!("implausible UIA control-element count: {length}"));
    }
    let mut elements = Vec::with_capacity(length as usize);
    for index in 0..length {
        // SAFETY: index is in the array's reported range and the array remains alive for the call.
        let element = unsafe { array.GetElement(index) }
            .map_err(|error| format!("UIA GetElement({index}) failed: {error}"))?;
        elements.push(element);
    }
    let identities = elements
        .iter()
        .map(element_identity)
        .collect::<Result<Vec<_>, _>>()?;
    let expected_process_id = i32::try_from(process_id)
        .map_err(|_| "child process ID does not fit UIA i32".to_owned())?;
    let mut matches = BTreeMap::new();
    let mut records = BTreeMap::new();
    for requirement in requirements {
        let mut found = None;
        for (index, identity) in identities.iter().enumerate() {
            if identity.name == requirement.name
                && identity.control_type == requirement.control_type.0
                && identity.aria_role == requirement.aria_role
            {
                if found.is_some() {
                    return Err(format!(
                        "UIA requirement {} is ambiguous: name={:?} control_type={} aria_role={:?}",
                        requirement.key,
                        requirement.name,
                        requirement.control_type.0,
                        requirement.aria_role
                    ));
                }
                found = Some(index);
            }
        }
        let index = found.ok_or_else(|| {
            format!(
                "missing UIA requirement {}: name={:?} control_type={} aria_role={:?}; {} control elements inspected; first identities={:?}",
                requirement.key,
                requirement.name,
                requirement.control_type.0,
                requirement.aria_role,
                elements.len(),
                &identities[..identities.len().min(32)]
            )
        })?;
        let record = element_record(&elements[index])?;
        if record.process_id != expected_process_id {
            return Err(format!(
                "UIA element {} belongs to process {}, not {expected_process_id}",
                requirement.key, record.process_id
            ));
        }
        if record.aria_role != requirement.aria_role {
            return Err(format!(
                "UIA element {} has ARIA role {:?}, expected {:?}",
                requirement.key, record.aria_role, requirement.aria_role
            ));
        }
        if requirement
            .keyboard_focusable
            .is_some_and(|expected| record.keyboard_focusable != expected)
        {
            return Err(format!(
                "UIA element {} keyboard_focusable={}, expected {:?}",
                requirement.key, record.keyboard_focusable, requirement.keyboard_focusable
            ));
        }
        if !record.enabled {
            return Err(format!(
                "UIA element {} is unexpectedly disabled",
                requirement.key
            ));
        }
        if record.offscreen {
            return Err(format!("UIA element {} is offscreen", requirement.key));
        }
        record.bounds.validate(requirement.key)?;
        matches.insert(requirement.key, index);
        records.insert(requirement.key, record);
    }
    let root = element_record(&root)?;
    if root.process_id != expected_process_id {
        return Err(format!(
            "UIA root belongs to process {}, not {expected_process_id}",
            root.process_id
        ));
    }
    if root.offscreen {
        return Err("UIA root is offscreen".to_owned());
    }
    root.bounds.validate("root")?;
    Ok(Snapshot {
        root,
        elements,
        matches,
        records,
    })
}

fn wait_for_snapshot_matching(
    child: &mut Child,
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    requirements: &[Requirement],
    timeout: Duration,
    mut accept: impl FnMut(&Snapshot) -> Result<(), String>,
) -> Result<Snapshot, String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype during UIA inspection: {error}"))?
        {
            return Err(format!("prototype exited during UIA inspection: {status}"));
        }
        let error = match read_snapshot(automation, hwnd, process_id, requirements) {
            Ok(snapshot) => match accept(&snapshot) {
                Ok(()) => return Ok(snapshot),
                Err(error) => error,
            },
            Err(error) => error,
        };
        if started.elapsed() >= timeout {
            return Err(format!(
                "UIA snapshot did not converge within {timeout:?}: {error}"
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn wait_for_snapshot(
    child: &mut Child,
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    requirements: &[Requirement],
    timeout: Duration,
) -> Result<Snapshot, String> {
    wait_for_snapshot_matching(
        child,
        automation,
        hwnd,
        process_id,
        requirements,
        timeout,
        |_| Ok(()),
    )
}

fn wait_for_focus(
    child: &mut Child,
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    key: &str,
) -> Result<Snapshot, String> {
    wait_for_snapshot_matching(
        child,
        automation,
        hwnd,
        process_id,
        INITIAL_REQUIREMENTS,
        ACTION_TIMEOUT,
        |snapshot| {
            let record = snapshot
                .records
                .get(key)
                .ok_or_else(|| format!("focus target {key} has no matched record"))?;
            if !record.focused {
                return Err(format!(
                    "UIA element {key} does not yet have keyboard focus"
                ));
            }
            let focused_count = snapshot
                .records
                .values()
                .filter(|record| record.focused)
                .count();
            if focused_count == 1 {
                Ok(())
            } else {
                Err(format!(
                    "UIA focus is ambiguous: {focused_count} required elements have keyboard focus"
                ))
            }
        },
    )
}

fn aria_property<'a>(properties: &'a str, expected_name: &str) -> Result<Option<&'a str>, String> {
    let mut found = None;
    for pair in properties.split(';') {
        let (name, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("malformed ARIA property pair {pair:?} in {properties:?}"))?;
        if name.is_empty() || name.trim() != name {
            return Err(format!(
                "malformed ARIA property pair {pair:?} in {properties:?}"
            ));
        }
        if name == expected_name && found.replace(value).is_some() {
            return Err(format!(
                "duplicate ARIA property {expected_name:?} in {properties:?}"
            ));
        }
    }
    Ok(found)
}

fn matched_element<'a>(
    snapshot: &'a Snapshot,
    key: &str,
) -> Result<&'a IUIAutomationElement, String> {
    let index = snapshot
        .matches
        .get(key)
        .ok_or_else(|| format!("UIA requirement {key} has no matched element"))?;
    snapshot
        .elements
        .get(*index)
        .ok_or_else(|| format!("UIA element {key} index is stale"))
}

#[allow(unsafe_code)]
fn verify_status_live(snapshot: &Snapshot) -> Result<(i32, String), String> {
    let element = matched_element(snapshot, "status")?;
    let element2: IUIAutomationElement2 = element
        .cast()
        .map_err(|error| format!("status does not expose IUIAutomationElement2: {error}"))?;
    // SAFETY: element2 is a live interface derived from the matched status element on this thread.
    let live = unsafe { element2.CurrentLiveSetting() }
        .map_err(|error| format!("UIA CurrentLiveSetting failed: {error}"))?;
    // SAFETY: the base element remains alive while its ARIA properties are read as an owned BSTR.
    let properties = unsafe { element.CurrentAriaProperties() }
        .map_err(|error| format!("UIA CurrentAriaProperties failed: {error}"))?;
    let properties = bstr_string(properties, "status ARIA properties")?;
    if live != Polite {
        return Err(format!(
            "status live setting is {}, expected Polite={}",
            live.0, Polite.0
        ));
    }
    if aria_property(&properties, "atomic")? != Some("true") {
        return Err(format!(
            "status ARIA properties lack exact atomic=true: {properties:?}"
        ));
    }
    Ok((live.0, properties))
}

#[allow(unsafe_code)]
fn focus_element(snapshot: &Snapshot, key: &str) -> Result<(), String> {
    let element = matched_element(snapshot, key)?;
    // SAFETY: the matched element is live on this COM thread. SetFocus retains no Rust pointer.
    unsafe { element.SetFocus() }.map_err(|error| format!("UIA SetFocus({key}) failed: {error}"))
}

#[allow(unsafe_code)]
fn invoke_element(snapshot: &Snapshot, key: &str) -> Result<(), String> {
    let element = matched_element(snapshot, key)?;
    // SAFETY: the matched element is live and the requested pattern ID is the standard Invoke
    // pattern. The returned interface is owned and dropped before the COM apartment is released.
    let invoke: IUIAutomationInvokePattern =
        unsafe { element.GetCurrentPatternAs(UIA_InvokePatternId) }
            .map_err(|error| format!("element {key} lacks IUIAutomationInvokePattern: {error}"))?;
    // SAFETY: Invoke is called once on the live pattern obtained immediately above.
    unsafe { invoke.Invoke() }.map_err(|error| format!("UIA Invoke({key}) failed: {error}"))
}

const CLIENT_ROUNDING_TOLERANCE: i64 = 2;

fn scaled_client_length(logical: i32, dpi: u32) -> Result<i32, String> {
    if logical <= 0 || dpi == 0 {
        return Err(format!("invalid logical length/DPI: {logical}/{dpi}"));
    }
    let numerator = i64::from(logical) * i64::from(dpi);
    let rounded = (numerator + 48) / 96;
    i32::try_from(rounded).map_err(|_| format!("scaled client length is out of range: {rounded}"))
}

fn near_client_length(actual: i32, expected: i32) -> bool {
    (i64::from(actual) - i64::from(expected)).abs() <= CLIENT_ROUNDING_TOLERANCE
}

#[allow(unsafe_code)]
fn last_windows_error(operation: &str) -> String {
    // SAFETY: GetLastError takes no arguments and reads only this thread's error code.
    let code = unsafe { GetLastError() };
    format!("{operation} failed with Windows error {code}")
}

#[allow(unsafe_code)]
fn client_rect(hwnd: HWND) -> Result<BoundingRect, String> {
    let mut rect = RECT::default();
    // SAFETY: rect is writable and hwnd was validated as a live window owned by the child.
    if unsafe { GetClientRect(sys_hwnd(hwnd), &mut rect) } == 0 {
        return Err(last_windows_error("GetClientRect(second window)"));
    }
    let bounds = BoundingRect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };
    bounds.validate("second-window client rectangle")?;
    if bounds.left != 0 || bounds.top != 0 {
        return Err(format!(
            "GetClientRect returned a non-client origin: {:?}",
            bounds.to_json()
        ));
    }
    Ok(bounds)
}

#[allow(unsafe_code)]
fn native_window_style(hwnd: HWND) -> Result<u32, String> {
    // SAFETY: GWL_STYLE is a read-only index and hwnd remains live for this call.
    let style = unsafe { GetWindowLongPtrW(sys_hwnd(hwnd), GWL_STYLE) };
    if style == 0 {
        return Err(last_windows_error("GetWindowLongPtrW(GWL_STYLE)"));
    }
    Ok(style as u32)
}

#[allow(unsafe_code)]
fn window_dpi(hwnd: HWND) -> Result<u32, String> {
    // SAFETY: GetDpiForWindow accepts the validated HWND by value and retains no pointer.
    let dpi = unsafe { GetDpiForWindow(sys_hwnd(hwnd)) };
    if dpi == 0 {
        return Err(last_windows_error("GetDpiForWindow(second window)"));
    }
    Ok(dpi)
}

#[allow(unsafe_code)]
fn request_tiny_outer_size(hwnd: HWND) -> Result<(), String> {
    // SAFETY: hwnd is live; a null insert-after HWND is valid with SWP_NOZORDER. The request keeps
    // position/activation unchanged and deliberately asks for 1×1 to exercise the native minimum.
    let result = unsafe {
        SetWindowPos(
            sys_hwnd(hwnd),
            std::ptr::null_mut(),
            0,
            0,
            1,
            1,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    };
    if result == 0 {
        return Err(last_windows_error("SetWindowPos(second window 1x1)"));
    }
    Ok(())
}

fn wait_for_client_size(
    child: &mut Child,
    hwnd: HWND,
    expected_width: i32,
    expected_height: i32,
) -> Result<BoundingRect, String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype during client-size check: {error}"))?
        {
            return Err(format!(
                "prototype exited during client-size check: {status}"
            ));
        }
        let actual = client_rect(hwnd)?;
        if near_client_length(actual.right, expected_width)
            && near_client_length(actual.bottom, expected_height)
        {
            return Ok(actual);
        }
        if started.elapsed() >= ACTION_TIMEOUT {
            return Err(format!(
                "second-window client size did not converge to {expected_width}×{expected_height} within {ACTION_TIMEOUT:?}: {:?}",
                actual.to_json()
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn inspect_second_window(
    child: &mut Child,
    automation: &IUIAutomation,
    main_hwnd: HWND,
    main_snapshot: &Snapshot,
    process_id: u32,
) -> Result<Value, String> {
    invoke_element(main_snapshot, "second")?;
    let second_hwnd = wait_for_second_window(child, process_id, main_hwnd)?;
    println!(
        "A009_UIA_STAGE pid={process_id} stage=second_window_ready main_hwnd={} second_hwnd={}",
        main_hwnd.0 as usize, second_hwnd.0 as usize
    );
    let second_snapshot = wait_for_snapshot(
        child,
        automation,
        second_hwnd,
        process_id,
        SECOND_WINDOW_REQUIREMENTS,
        TREE_TIMEOUT,
    )?;
    let close_record = second_snapshot
        .records
        .get("close")
        .ok_or_else(|| "second-window Close button has no UIA record".to_owned())?;
    if close_record.framework_id != "Win32" {
        return Err(format!(
            "second-window Close button framework is {:?}, expected the native Win32 provider",
            close_record.framework_id
        ));
    }
    let style = native_window_style(second_hwnd)?;
    let required_style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_THICKFRAME;
    let missing_style = required_style & !style;
    if missing_style != 0 {
        return Err(format!(
            "second HWND {} lacks native style bits: missing={missing_style:#x} actual={style:#x}",
            second_hwnd.0 as usize
        ));
    }
    let dpi = window_dpi(second_hwnd)?;
    let expected_initial_width = scaled_client_length(420, dpi)?;
    let expected_initial_height = scaled_client_length(260, dpi)?;
    let initial_client = wait_for_client_size(
        child,
        second_hwnd,
        expected_initial_width,
        expected_initial_height,
    )?;
    request_tiny_outer_size(second_hwnd)?;
    let expected_minimum_width = scaled_client_length(280, dpi)?;
    let expected_minimum_height = scaled_client_length(180, dpi)?;
    let minimum_client = wait_for_client_size(
        child,
        second_hwnd,
        expected_minimum_width,
        expected_minimum_height,
    )?;
    // Re-read UIA after the native resize; never invoke through a potentially stale element.
    let before_close = wait_for_snapshot(
        child,
        automation,
        second_hwnd,
        process_id,
        SECOND_WINDOW_REQUIREMENTS,
        ACTION_TIMEOUT,
    )?;
    invoke_element(&before_close, "close")?;
    wait_for_second_window_closed(child, process_id, main_hwnd, second_hwnd)?;
    let main_after_second_close = wait_for_snapshot(
        child,
        automation,
        main_hwnd,
        process_id,
        AFTER_INVOKE_REQUIREMENTS,
        ACTION_TIMEOUT,
    )?;
    println!(
        "A009_UIA_STAGE pid={process_id} stage=second_window_closed main_alive=true dpi={dpi} initial_client={}x{} minimum_client={}x{}",
        initial_client.width(),
        initial_client.height(),
        minimum_client.width(),
        minimum_client.height()
    );
    Ok(json!({
        "scope": "Limited native second-window evidence after replacing the inaccessible eframe child viewport on Windows; not screen-reader, Snap Layouts, minimize/maximize/restore, geometry persistence, native-theme, mixed-DPI, complete G9, or complete G11 proof",
        "host": "Native Win32 worker in the same process; standard Win32 controls replace the eframe child viewport only on Windows",
        "open": {
            "method": "IUIAutomationInvokePattern on main Second window button",
            "main_title": WINDOW_TITLE,
            "second_title": SECOND_WINDOW_TITLE,
            "main_hwnd": main_hwnd.0 as usize,
            "second_hwnd": second_hwnd.0 as usize,
            "distinct_hwnd": main_hwnd != second_hwnd,
            "process_id": process_id,
            "same_child_process": true,
            "second_uia_root": second_snapshot.root.to_json(),
            "second_uia_elements": records_json(&second_snapshot.records),
            "second_control_elements": second_snapshot.elements.len(),
            "close_framework_id": close_record.framework_id.as_str(),
            "close_control_type": close_record.control_type,
            "close_aria_role": close_record.aria_role.as_str(),
        },
        "native_decorations": {
            "source": "GetWindowLongPtrW(GWL_STYLE)",
            "style": style,
            "required_style": required_style,
            "missing_style": missing_style,
            "caption": (style & WS_CAPTION) == WS_CAPTION,
            "system_menu": (style & WS_SYSMENU) != 0,
            "minimize_box": (style & WS_MINIMIZEBOX) != 0,
            "maximize_box": (style & WS_MAXIMIZEBOX) != 0,
            "sizing_frame": (style & WS_THICKFRAME) != 0,
            "note": "Style bits do not prove theme rendering, Snap Layouts, or min/max/restore behavior"
        },
        "client_geometry": {
            "source": "GetClientRect plus GetDpiForWindow on the second HWND",
            "dpi": dpi,
            "rounding_tolerance_px": CLIENT_ROUNDING_TOLERANCE,
            "initial_logical": {"width": 420, "height": 260},
            "initial_expected_physical": {"width": expected_initial_width, "height": expected_initial_height},
            "initial_actual": initial_client.to_json(),
            "outer_resize_request": {"width": 1, "height": 1, "api": "SetWindowPos"},
            "minimum_logical": {"width": 280, "height": 180},
            "minimum_expected_physical": {"width": expected_minimum_width, "height": expected_minimum_height},
            "minimum_actual": minimum_client.to_json(),
            "note": "One DPI observation and one clamp request; not PerMonitorV2 matrix or mixed-DPI movement proof"
        },
        "close": {
            "method": "fresh IUIAutomation snapshot then IUIAutomationInvokePattern on the unique native Close second window button",
            "second_hwnd_destroyed": true,
            "main_hwnd_unchanged": true,
            "main_process_alive": true,
            "main_control_elements_after": main_after_second_close.elements.len(),
            "main_uia_elements_after": records_json(&main_after_second_close.records),
        }
    }))
}

fn records_json(records: &BTreeMap<&'static str, ElementRecord>) -> Value {
    let mut object = serde_json::Map::new();
    for (key, record) in records {
        object.insert((*key).to_owned(), record.to_json());
    }
    Value::Object(object)
}

#[allow(unsafe_code)]
fn inspect_child(
    child: &mut Child,
    triple: &str,
    binary_sha256: &str,
    identity: Value,
) -> Result<Inspection, String> {
    let process_id = child.id();
    let hwnd = wait_for_window(child, process_id)?;
    println!("A009_UIA_STAGE target={triple} pid={process_id} stage=window_ready");
    let com = ComApartment::new()?;
    // SAFETY: COM is initialized on this thread and CUIAutomation8 is created in-proc with no outer.
    let automation: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) }
            .map_err(|error| format!("CoCreateInstance(CUIAutomation8) failed: {error}"))?;
    let initial = wait_for_snapshot(
        child,
        &automation,
        hwnd,
        process_id,
        INITIAL_REQUIREMENTS,
        TREE_TIMEOUT,
    )?;
    let (live_setting, live_properties) = verify_status_live(&initial)?;
    println!("A009_UIA_STAGE target={triple} pid={process_id} stage=initial_ready");
    focus_element(&initial, "search")?;
    let focused = wait_for_focus(child, &automation, hwnd, process_id, "search")?;
    println!("A009_UIA_STAGE target={triple} pid={process_id} stage=focus_ready");
    let focus_record = focused
        .records
        .get("search")
        .ok_or_else(|| "focused search element has no record".to_owned())?
        .to_json();
    invoke_element(&focused, "language")?;
    println!("A009_UIA_STAGE target={triple} pid={process_id} stage=invoke_requested");
    let after = wait_for_snapshot(
        child,
        &automation,
        hwnd,
        process_id,
        AFTER_INVOKE_REQUIREMENTS,
        ACTION_TIMEOUT,
    )?;
    let (after_live_setting, after_live_properties) = verify_status_live(&after)?;
    println!("A009_UIA_STAGE target={triple} pid={process_id} stage=after_ready");
    let second_window = inspect_second_window(child, &automation, hwnd, &after, process_id)?;
    let report = json!({
        "schema": "rust-stat.native-uia.v3",
        "kind": "native-uia-client-snapshot",
        "execution": identity,
        "target": triple,
        "process_id": process_id,
        "hwnd": hwnd.0 as usize,
        "binary_sha256": binary_sha256,
        "com_initialization_result": com.initialization_result,
        "root": initial.root.to_json(),
        "initial": records_json(&initial.records),
        "initial_control_elements": initial.elements.len(),
        "status_live": {
            "setting": live_setting,
            "expected": Polite.0,
            "aria_properties": live_properties,
        },
        "focus": {
            "method": "IUIAutomationElement.SetFocus",
            "target": "search",
            "verified_by_new_uia_snapshot": true,
            "record": focus_record,
        },
        "invoke": {
            "pattern": "IUIAutomationInvokePattern",
            "target": "language",
            "before": "EN / ID",
            "after": "ID / EN",
            "verified_by_new_uia_snapshot": true,
        },
        "after": records_json(&after.records),
        "after_control_elements": after.elements.len(),
        "status_live_after": {
            "setting": after_live_setting,
            "expected": Polite.0,
            "aria_properties": after_live_properties,
        },
        "second_window": second_window,
        "note": "Direct Rust IUIAutomation COM readback plus SetFocus and Invoke action requests; not NVDA speech, physical pointer/keyboard input, exhaustive tree coverage, or accessibility conformance"
    });
    Ok(Inspection {
        report,
        initial_elements: initial.elements.len(),
        after_elements: after.elements.len(),
    })
}

#[allow(unsafe_code)]
fn post_close(hwnd: HWND) -> Result<(), String> {
    // SAFETY: hwnd was validated as the child's visible top-level window; zero WPARAM/LPARAM are
    // the defined WM_CLOSE payload and PostMessageW retains no Rust pointer.
    unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) }
        .map_err(|error| format!("PostMessageW(WM_CLOSE) failed: {error}"))
}

fn stop_child(child: &mut Child, process_id: u32) -> Result<bool, String> {
    match child.try_wait() {
        Ok(Some(_)) => return Ok(false),
        Ok(None) => {}
        Err(error) => {
            let _ = child.kill();
            return Err(format!("poll prototype before cleanup: {error}"));
        }
    }
    let mut failure = None;
    let mut clean_close = false;
    match find_window(process_id).and_then(|window| {
        window.map_or_else(
            || Err("prototype window disappeared before WM_CLOSE".to_owned()),
            post_close,
        )
    }) {
        Ok(()) => {
            let started = Instant::now();
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => {
                        clean_close = true;
                        break;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        failure = Some(format!("poll prototype during WM_CLOSE: {error}"));
                        break;
                    }
                }
                if started.elapsed() >= CLOSE_TIMEOUT {
                    failure = Some(format!("prototype did not close within {CLOSE_TIMEOUT:?}"));
                    break;
                }
                thread::sleep(POLL_INTERVAL);
            }
        }
        Err(error) => failure = Some(error),
    }
    match child.try_wait() {
        Ok(None) => {
            if let Err(error) = child.kill() {
                failure = Some(format!("kill prototype during cleanup: {error}"));
            }
        }
        Ok(Some(_)) => {}
        Err(error) => failure = Some(format!("final prototype poll: {error}")),
    }
    if let Some(error) = failure {
        Err(error)
    } else {
        Ok(clean_close)
    }
}

fn process_logs(output: &std::process::Output) -> String {
    format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[allow(unsafe_code)]
fn clipboard_sequence() -> u32 {
    // SAFETY: GetClipboardSequenceNumber takes no pointers and only reads process-wide state.
    unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() }
}

fn json_chunks(text: &str) -> Vec<String> {
    const MAX_BYTES: usize = 1_000;
    let mut chunks = Vec::new();
    let mut current = String::new();
    for character in text.chars() {
        if !current.is_empty() && current.len() + character.len_utf8() > MAX_BYTES {
            chunks.push(std::mem::take(&mut current));
        }
        current.push(character);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn disabled_smoke_files(evidence_dir: &Path) -> Result<Vec<String>, String> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(evidence_dir)
        .map_err(|error| format!("read disabled-smoke evidence directory: {error}"))?
    {
        let entry =
            entry.map_err(|error| format!("read disabled-smoke evidence entry: {error}"))?;
        if !entry
            .file_type()
            .map_err(|error| format!("read disabled-smoke file type: {error}"))?
            .is_file()
        {
            return Err(format!(
                "smoke=0 produced a non-file evidence entry: {}",
                entry.path().display()
            ));
        }
        let name = entry.file_name().into_string().map_err(|_| {
            format!(
                "disabled-smoke filename is not Unicode: {}",
                entry.path().display()
            )
        })?;
        // Adapter diagnostics are emitted independently of smoke. Every capture/copy/export file,
        // including an unknown new kind, fails closed rather than being silently ignored.
        if name != "adapters.json" {
            return Err(format!(
                "smoke=0 produced unexpected evidence file {}; automatic copy/export/capture is forbidden",
                entry.path().display()
            ));
        }
        files.push(name);
    }
    files.sort();
    Ok(files)
}

pub fn verify_real_binary() -> Result<PathBuf, String> {
    let triple = target_triple()?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|error| format!("canonicalize workspace root: {error}"))?;
    let evidence_dir = root
        .join("target/dist")
        .join(triple)
        .join("a009-prototype")
        .join("uia");
    if evidence_dir.exists() {
        std::fs::remove_dir_all(&evidence_dir)
            .map_err(|error| format!("remove stale UIA evidence: {error}"))?;
    }
    std::fs::create_dir_all(&evidence_dir)
        .map_err(|error| format!("create UIA evidence directory: {error}"))?;
    let binary = Path::new(env!("CARGO_BIN_EXE_nalar-prototype"));
    let binary_sha256 = sha256_hex(
        &std::fs::read(binary).map_err(|error| format!("read prototype binary: {error}"))?,
    );
    // Validate all hosted identity inputs before spawning so fail-closed errors cannot leak a child.
    let identity = evidence_identity()?;
    let clipboard_before = clipboard_sequence();
    let mut child = Command::new(binary)
        .current_dir(&root)
        .env("NALAR_PROTOTYPE_SMOKE", "0")
        .env("NALAR_RENDERER", "software")
        .env("NALAR_EVIDENCE_DIR", &evidence_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("launch prototype for UIA: {error}"))?;
    let process_id = child.id();
    let inspection = inspect_child(&mut child, triple, &binary_sha256, identity);
    let cleanup = stop_child(&mut child, process_id);
    let output = child
        .wait_with_output()
        .map_err(|error| format!("collect UIA prototype output: {error}"))?;
    let logs = process_logs(&output);
    let mut inspection = inspection
        .map_err(|error| format!("UIA inspection failed: {error}; cleanup={cleanup:?}; {logs}"))?;
    let clean_close = cleanup.map_err(|error| format!("UIA cleanup failed: {error}; {logs}"))?;
    if !clean_close {
        return Err(format!("prototype did not close cleanly after UIA; {logs}"));
    }
    if !output.status.success() {
        return Err(format!(
            "prototype exit after UIA was {}: {logs}",
            output.status
        ));
    }
    let clipboard_after = clipboard_sequence();
    if clipboard_after != clipboard_before {
        return Err(format!(
            "smoke=0 changed the OS clipboard sequence from {clipboard_before} to {clipboard_after}; {logs}"
        ));
    }
    let observed_files = disabled_smoke_files(&evidence_dir)?;
    inspection.report["clean_close"] = Value::Bool(clean_close);
    inspection.report["exit_success"] = Value::Bool(output.status.success());
    inspection.report["lifecycle"] = json!({
        "smoke_env": "0",
        "smoke_mode": "Disabled",
        "child_alive_before_test_close": clean_close,
        "close_initiator": "native_uia_driver PostMessageW(WM_CLOSE)",
        "clipboard_sequence_before": clipboard_before,
        "clipboard_sequence_after": clipboard_after,
        "clipboard_unchanged": true,
        "evidence_files_before_uia_json": observed_files,
        "automatic_copy_export_capture_artifacts": [],
    });
    let bytes = serde_json::to_vec_pretty(&inspection.report)
        .map_err(|error| format!("encode UIA evidence: {error}"))?;
    let path = evidence_dir.join("uia.json");
    std::fs::write(&path, &bytes).map_err(|error| format!("write UIA evidence: {error}"))?;
    let compact = serde_json::to_string(&inspection.report)
        .map_err(|error| format!("encode compact UIA evidence: {error}"))?;
    let chunks = json_chunks(&compact);
    println!(
        "A009_UIA_JSON_META bytes={} sha256={} chunks={}",
        compact.len(),
        sha256_hex(compact.as_bytes()),
        chunks.len()
    );
    for (index, chunk) in chunks.iter().enumerate() {
        println!("A009_UIA_JSON_CHUNK {}/{} {chunk}", index + 1, chunks.len());
    }
    println!(
        "A009_UIA target={triple} pid={process_id} initial_elements={} after_elements={} required_initial={} required_after={} live=Polite focus_verified=true invoke_verified=true clean_close={clean_close} smoke=0 clipboard_unchanged=true binary_sha256={binary_sha256} bytes={} sha256={} evidence={}",
        inspection.initial_elements,
        inspection.after_elements,
        INITIAL_REQUIREMENTS.len(),
        AFTER_INVOKE_REQUIREMENTS.len(),
        bytes.len(),
        sha256_hex(&bytes),
        path.display(),
    );
    println!(
        "A009_UIA direct COM SetFocus/Invoke evidence is bounded; it is not NVDA, physical input, exhaustive UIA coverage, or conformance proof"
    );
    Ok(path)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn valid_identity_env() -> BTreeMap<&'static str, &'static str> {
        BTreeMap::from([
            ("GITHUB_SHA", "0123456789abcdef0123456789abcdef01234567"),
            ("GITHUB_RUN_ID", "53145124365"),
            ("GITHUB_RUN_ATTEMPT", "2"),
            ("GITHUB_WORKFLOW", "dev-windows"),
            ("GITHUB_EVENT_NAME", "workflow_dispatch"),
            ("GITHUB_SERVER_URL", "https://github.com"),
            ("GITHUB_REPOSITORY", "akunaiku2-ux/RUST-STAT"),
        ])
    }

    fn parse_identity(
        env: &BTreeMap<&'static str, &'static str>,
    ) -> Result<GithubIdentity, String> {
        github_identity_from(|name| {
            env.get(name)
                .map(|value| (*value).to_owned())
                .ok_or_else(|| format!("missing {name}"))
        })
    }

    #[test]
    fn github_identity_binds_the_exact_head_run_and_attempt() {
        let identity = parse_identity(&valid_identity_env()).expect("valid GitHub identity");
        assert_eq!(
            identity.head_sha,
            "0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(identity.run_id, 53_145_124_365);
        assert_eq!(identity.run_attempt, 2);
        assert_eq!(
            identity.run_url,
            "https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53145124365"
        );
        assert_eq!(identity.to_json()["status"], "github-actions");
        assert_eq!(identity.to_json()["run_id"], "53145124365");
        assert_eq!(identity.to_json()["run_attempt"], 2);
    }

    #[test]
    fn github_identity_rejects_every_missing_required_variable() {
        for name in [
            "GITHUB_SHA",
            "GITHUB_RUN_ID",
            "GITHUB_RUN_ATTEMPT",
            "GITHUB_WORKFLOW",
            "GITHUB_EVENT_NAME",
            "GITHUB_SERVER_URL",
            "GITHUB_REPOSITORY",
        ] {
            let mut env = valid_identity_env();
            env.remove(name);
            let error = parse_identity(&env).expect_err("missing identity must fail closed");
            assert!(error.contains(name), "unexpected error for {name}: {error}");
        }
    }

    #[test]
    fn github_identity_rejects_malformed_or_ambiguous_values() {
        for (name, value) in [
            ("GITHUB_SHA", "abc123"),
            ("GITHUB_SHA", "uvwxyz6789abcdef0123456789abcdef01234567"),
            ("GITHUB_RUN_ID", "0"),
            ("GITHUB_RUN_ID", "+1"),
            ("GITHUB_RUN_ID", "01"),
            ("GITHUB_RUN_ID", "1.0"),
            ("GITHUB_RUN_ATTEMPT", "0"),
            ("GITHUB_RUN_ATTEMPT", "4294967296"),
            ("GITHUB_WORKFLOW", ""),
            ("GITHUB_WORKFLOW", "dev\nwindows"),
            ("GITHUB_EVENT_NAME", ""),
            ("GITHUB_SERVER_URL", "http://github.com"),
            ("GITHUB_SERVER_URL", "https://github.com/"),
            ("GITHUB_REPOSITORY", "akunaiku2-ux"),
            ("GITHUB_REPOSITORY", "akunaiku2-ux/RUST-STAT/extra"),
            ("GITHUB_REPOSITORY", "akunaiku2-ux/RUST-STAT?tab=readme"),
        ] {
            let mut env = valid_identity_env();
            env.insert(name, value);
            assert!(
                parse_identity(&env).is_err(),
                "{name}={value:?} must fail closed"
            );
        }
    }

    #[test]
    fn json_chunks_preserve_exact_utf8_and_bounded_line_lengths() {
        let text = format!("{{\"label\":\"{}\",\"items\":[1,2,3]}}", "×".repeat(1_200));
        let chunks = json_chunks(&text);
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|chunk| chunk.len() <= 1_000));
        assert_eq!(chunks.concat(), text);
        assert!(json_chunks("").is_empty());
    }

    #[test]
    fn disabled_smoke_rejects_capture_and_unknown_evidence_files() {
        let directory = std::env::temp_dir().join(format!(
            "nalar-uia-disabled-smoke-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("create disabled-smoke test directory");
        std::fs::write(directory.join("adapters.json"), b"[]").expect("write adapter diagnostic");
        assert_eq!(
            disabled_smoke_files(&directory).expect("adapter diagnostic is not a smoke artifact"),
            vec!["adapters.json".to_owned()]
        );
        let capture = directory.join("prototype-0.png");
        std::fs::write(&capture, b"not a real png").expect("write forbidden capture fixture");
        let error = disabled_smoke_files(&directory).expect_err("capture must fail closed");
        assert!(error.contains("prototype-0.png"), "{error}");
        std::fs::remove_file(capture).expect("remove capture fixture");
        std::fs::create_dir(directory.join("nested")).expect("create forbidden directory fixture");
        assert!(disabled_smoke_files(&directory).is_err());
        std::fs::remove_dir_all(directory).expect("remove disabled-smoke test directory");
    }

    #[test]
    fn aria_properties_require_an_exact_unique_name_and_value() {
        assert_eq!(aria_property("atomic=true", "atomic"), Ok(Some("true")));
        assert_eq!(
            aria_property("live=polite;atomic=true;busy=false", "atomic"),
            Ok(Some("true"))
        );
        assert_eq!(aria_property("live=polite", "atomic"), Ok(None));
        for properties in [
            "notatomic=true",
            "atomic=trueish",
            "atomic=false;other=true",
            "atomic=true;atomic=true",
            "atomic",
            "atomic=true;",
            "=true",
        ] {
            assert_ne!(
                aria_property(properties, "atomic"),
                Ok(Some("true")),
                "accepted invalid atomic properties: {properties:?}"
            );
        }
    }

    #[test]
    fn client_size_scaling_is_checked_with_explicit_rounding_tolerance() {
        // Arithmetic fixtures only: these are not runtime PerMonitorV2 or mixed-DPI observations.
        assert_eq!(scaled_client_length(420, 96), Ok(420));
        assert_eq!(scaled_client_length(420, 120), Ok(525));
        assert_eq!(scaled_client_length(260, 144), Ok(390));
        assert_eq!(scaled_client_length(280, 192), Ok(560));
        assert_eq!(scaled_client_length(180, 288), Ok(540));
        assert!(scaled_client_length(0, 96).is_err());
        assert!(scaled_client_length(420, 0).is_err());
        assert!(near_client_length(525, 525));
        assert!(near_client_length(523, 525));
        assert!(near_client_length(527, 525));
        assert!(!near_client_length(522, 525));
        assert!(!near_client_length(528, 525));
    }

    #[test]
    fn bounding_rectangles_must_have_positive_area() {
        let valid = BoundingRect {
            left: -10,
            top: -20,
            right: 10,
            bottom: 20,
        };
        assert_eq!(valid.width(), 20);
        assert_eq!(valid.height(), 40);
        assert_eq!(valid.validate("valid"), Ok(()));
        for bounds in [
            BoundingRect {
                left: 1,
                top: 1,
                right: 1,
                bottom: 2,
            },
            BoundingRect {
                left: 1,
                top: 1,
                right: 2,
                bottom: 1,
            },
            BoundingRect {
                left: 2,
                top: 2,
                right: 1,
                bottom: 1,
            },
        ] {
            assert!(bounds.validate("invalid").is_err());
        }
    }

    #[test]
    #[allow(unsafe_code)]
    fn com_apartment_balances_s_ok_and_s_false() {
        thread::spawn(|| {
            let outer = ComApartment::new().expect("initialize outer COM apartment");
            assert_eq!(outer.initialization_result, S_OK.0);
            let inner = ComApartment::new().expect("acquire inner COM reference");
            assert_eq!(inner.initialization_result, S_FALSE.0);
            drop(inner);
            drop(outer);

            // A fresh initialization returns S_OK only when both guards released their references.
            // SAFETY: CoInitializeEx takes no pointer here and is called on the fresh test thread.
            let probe = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            probe.ok().expect("probe COM initialization");
            // SAFETY: the successful probe acquired one reference, balanced here before asserting.
            unsafe { CoUninitialize() };
            assert_eq!(
                probe, S_OK,
                "an S_FALSE initialization reference was not balanced"
            );
        })
        .join()
        .expect("COM apartment regression test thread");
    }
}
