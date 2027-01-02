//! Bounded Microsoft UI Automation client evidence for the real Winsafe child process.
//!
//! This Rust COM client reads native names/control types, sets focus, and invokes every counter
//! button through UIA. It is not NVDA speech, physical input, exhaustive tree coverage,
//! accessibility conformance, or complete G9/G11 evidence. The production executable has no test
//! auto-close hook; this driver closes it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation8, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
    TreeScope_Descendants, UIA_ButtonControlTypeId, UIA_InvokePatternId, UIA_PaneControlTypeId,
    UIA_TextControlTypeId, UIA_WindowControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, FindWindowW, GetForegroundWindow, GetWindowThreadProcessId, HWND_NOTOPMOST,
    HWND_TOPMOST, IsWindowVisible, PostMessageW, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    SetForegroundWindow, SetWindowPos, WM_CLOSE,
};
use windows::core::{BSTR, HSTRING, PCWSTR};

use crate::hosted_desktop::{HostedDesktopMonitor, observations as desktop_observations};
use crate::native_capture::{CapturedCanvas, capture_canvas};

const WINDOW_TITLE: &str = "Nalar — Winsafe prototype";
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
    keyboard_focusable: Option<bool>,
}

fn requirements(label: &'static str) -> [Requirement; 5] {
    [
        Requirement {
            key: "label",
            name: label,
            control_type: UIA_TextControlTypeId,
            keyboard_focusable: None,
        },
        Requirement {
            key: "increment",
            name: "Increment",
            control_type: UIA_ButtonControlTypeId,
            keyboard_focusable: Some(true),
        },
        Requirement {
            key: "decrement",
            name: "Decrement",
            control_type: UIA_ButtonControlTypeId,
            keyboard_focusable: Some(true),
        },
        Requirement {
            key: "reset",
            name: "Reset",
            control_type: UIA_ButtonControlTypeId,
            keyboard_focusable: Some(true),
        },
        Requirement {
            key: "canvas",
            name: "Counter chart",
            control_type: UIA_PaneControlTypeId,
            keyboard_focusable: Some(true),
        },
    ]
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
    final_elements: usize,
    required_elements: usize,
    action_count: usize,
    capture_files: Vec<(&'static str, CapturedCanvas)>,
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
fn element_record(element: &IUIAutomationElement) -> Result<ElementRecord, String> {
    // SAFETY: element is a live COM interface returned by CUIAutomation on this thread. These
    // generated methods borrow the interface and return owned values; no raw pointer is dereferenced.
    let (
        name,
        control_type,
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
            element.CurrentName(),
            element.CurrentControlType(),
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
        name: bstr_string(
            name.map_err(|error| format!("UIA CurrentName failed: {error}"))?,
            "name",
        )?,
        control_type: control_type
            .map_err(|error| format!("UIA CurrentControlType failed: {error}"))?
            .0,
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

#[allow(unsafe_code)]
fn find_window(process_id: u32) -> Result<Option<HWND>, String> {
    let wide_title = HSTRING::from(WINDOW_TITLE);
    // SAFETY: the class pointer is null and title is a live, null-terminated HSTRING for this call.
    let hwnd = match unsafe { FindWindowW(PCWSTR::null(), &wide_title) } {
        Ok(hwnd) => hwnd,
        Err(_) => return Ok(None),
    };
    let mut actual_process_id = 0;
    // SAFETY: actual_process_id is writable and hwnd was returned by FindWindowW.
    if unsafe { GetWindowThreadProcessId(hwnd, Some(&mut actual_process_id)) } == 0 {
        return Err(format!(
            "GetWindowThreadProcessId failed for prototype window {WINDOW_TITLE:?}"
        ));
    }
    if actual_process_id != process_id {
        return Err(format!(
            "prototype title {WINDOW_TITLE:?} belongs to process {actual_process_id}, not child {process_id}"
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
        .map(element_record)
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
            {
                if found.is_some() {
                    return Err(format!(
                        "UIA requirement {} is ambiguous: name={:?} control_type={}",
                        requirement.key, requirement.name, requirement.control_type.0
                    ));
                }
                found = Some(index);
            }
        }
        let index = found.ok_or_else(|| {
            format!(
                "missing UIA requirement {}: name={:?} control_type={}; {} control elements inspected; first identities={:?}",
                requirement.key,
                requirement.name,
                requirement.control_type.0,
                elements.len(),
                &identities[..identities.len().min(32)]
            )
        })?;
        let record = &identities[index];
        if record.process_id != expected_process_id {
            return Err(format!(
                "UIA element {} belongs to process {}, not {expected_process_id}",
                requirement.key, record.process_id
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
        records.insert(requirement.key, record.clone());
    }
    let root_record = element_record(&root)?;
    if root_record.process_id != expected_process_id {
        return Err(format!(
            "UIA root belongs to process {}, not {expected_process_id}",
            root_record.process_id
        ));
    }
    if root_record.name != WINDOW_TITLE || root_record.control_type != UIA_WindowControlTypeId.0 {
        return Err(format!(
            "UIA root identity mismatch: name={:?} control_type={}",
            root_record.name, root_record.control_type
        ));
    }
    if root_record.offscreen {
        return Err("UIA root is offscreen".to_owned());
    }
    root_record.bounds.validate("root")?;
    Ok(Snapshot {
        root: root_record,
        elements,
        matches,
        records,
    })
}

fn wait_for_snapshot(
    child: &mut Child,
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    requirements: &[Requirement],
    timeout: Duration,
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
            Ok(snapshot) => return Ok(snapshot),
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

#[allow(unsafe_code)]
fn focus_element(snapshot: &Snapshot, key: &str) -> Result<(), String> {
    let element = matched_element(snapshot, key)?;
    // SAFETY: the matched element is a live interface on this COM thread. SetFocus retains no Rust
    // pointer and the interface remains owned by the snapshot until the call returns.
    unsafe { element.SetFocus() }.map_err(|error| format!("UIA SetFocus({key}) failed: {error}"))
}

fn wait_for_focus(
    child: &mut Child,
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    requirements: &[Requirement],
    key: &str,
) -> Result<Snapshot, String> {
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype while waiting for UIA focus: {error}"))?
        {
            return Err(format!(
                "prototype exited while waiting for UIA focus: {status}"
            ));
        }
        let error = match read_snapshot(automation, hwnd, process_id, requirements) {
            Ok(snapshot) => {
                if snapshot
                    .records
                    .get(key)
                    .is_some_and(|record| record.focused)
                {
                    return Ok(snapshot);
                }
                let focus_states = snapshot
                    .records
                    .iter()
                    .map(|(name, record)| format!("{name}={}", record.focused))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("UIA element {key} is not focused yet; required elements: {focus_states}")
            }
            Err(error) => error,
        };
        if started.elapsed() >= ACTION_TIMEOUT {
            return Err(format!(
                "UIA focus did not converge on {key} within {ACTION_TIMEOUT:?}: {error}"
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn focus_invoke_and_wait(
    child: &mut Child,
    automation: &IUIAutomation,
    hwnd: HWND,
    process_id: u32,
    before: &Snapshot,
    before_requirements: &[Requirement],
    key: &str,
    after_requirements: &[Requirement],
) -> Result<(Snapshot, ElementRecord), String> {
    println!("A009_WINSAFE_UIA_ACTION key={key} stage=focus_requested pid={}", child.id());
    focus_element(before, key)?;
    let focused = wait_for_focus(
        child,
        automation,
        hwnd,
        process_id,
        before_requirements,
        key,
    )?;
    let focus_record = focused
        .records
        .get(key)
        .cloned()
        .ok_or_else(|| format!("focused UIA element {key} disappeared"))?;
    println!("A009_WINSAFE_UIA_ACTION key={key} stage=focus_verified pid={}", child.id());
    invoke_element(&focused, key)?;
    println!("A009_WINSAFE_UIA_ACTION key={key} stage=invoke_returned pid={}", child.id());
    let after = wait_for_snapshot(
        child,
        automation,
        hwnd,
        process_id,
        after_requirements,
        ACTION_TIMEOUT,
    )?;
    println!("A009_WINSAFE_UIA_ACTION key={key} stage=snapshot_verified pid={}", child.id());
    Ok((after, focus_record))
}

fn wait_for_capture(
    child: &mut Child,
    snapshot: &Snapshot,
    process_id: u32,
    previous_pixel_sha256: Option<&str>,
    stage: &str,
) -> Result<CapturedCanvas, String> {
    let element = matched_element(snapshot, "canvas")?;
    let bounds = &snapshot
        .records
        .get("canvas")
        .ok_or_else(|| format!("capture stage {stage} has no canvas record"))?
        .bounds;
    let width = u32::try_from(bounds.width())
        .map_err(|_| format!("capture stage {stage} has invalid canvas width"))?;
    let height = u32::try_from(bounds.height())
        .map_err(|_| format!("capture stage {stage} has invalid canvas height"))?;
    let started = Instant::now();
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype during capture {stage}: {error}"))?
        {
            return Err(format!("prototype exited during capture {stage}: {status}"));
        }
        let attempt = capture_canvas(element, process_id, width, height).and_then(|first| {
            if !first.is_nonblank() {
                return Err("canvas capture is blank".to_owned());
            }
            if previous_pixel_sha256 == Some(first.pixel_sha256()) {
                return Err("canvas pixels have not changed from the previous state".to_owned());
            }
            thread::sleep(Duration::from_millis(50));
            let second = capture_canvas(element, process_id, width, height)?;
            if !second.is_nonblank() {
                return Err("second canvas capture is blank".to_owned());
            }
            if first.pixel_sha256() != second.pixel_sha256()
                || first.png_sha256() != second.png_sha256()
            {
                return Err("consecutive canvas captures are not stable".to_owned());
            }
            Ok(second)
        });
        match attempt {
            Ok(capture) => return Ok(capture),
            Err(error) => {
                if started.elapsed() >= ACTION_TIMEOUT {
                    return Err(format!(
                        "canvas capture did not converge for {stage} within {ACTION_TIMEOUT:?}: {error}"
                    ));
                }
            }
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn records_json(records: &BTreeMap<&'static str, ElementRecord>) -> Value {
    let mut object = serde_json::Map::new();
    for (key, record) in records {
        object.insert((*key).to_owned(), record.to_json());
    }
    Value::Object(object)
}

fn action_evidence(
    target: &str,
    before: &str,
    after: &str,
    snapshot: &Snapshot,
    focus: &ElementRecord,
) -> Result<Value, String> {
    if !focus.focused {
        return Err(format!("UIA focus evidence for {target} is not focused"));
    }
    let label = snapshot
        .records
        .get("label")
        .ok_or_else(|| format!("action {target} has no final label"))?;
    let target_record = snapshot
        .records
        .get(target)
        .ok_or_else(|| format!("action {target} has no final target element"))?;
    Ok(json!({
        "pattern": "IUIAutomationInvokePattern",
        "target": target,
        "before": before,
        "after": after,
        "set_focus_verified": true,
        "focus_before_invoke": focus.to_json(),
        "after_label": label.to_json(),
        "after_target": target_record.to_json(),
        "control_elements": snapshot.elements.len(),
        "verified_by_new_uia_snapshot": true
    }))
}

struct TopmostGuard {
    hwnd: HWND,
    active: bool,
}

impl TopmostGuard {
    #[allow(unsafe_code)]
    fn new(hwnd: HWND) -> Result<Self, String> {
        // SAFETY: hwnd is the validated prototype window. Only its own z-order is changed; position
        // and size are unchanged. The guard removes this temporary topmost state on every path.
        unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            )
        }
        .map_err(|error| format!("SetWindowPos(HWND_TOPMOST) failed: {error}"))?;
        Ok(Self { hwnd, active: true })
    }

    #[allow(unsafe_code)]
    fn deactivate(mut self) -> Result<(), String> {
        // SAFETY: this removes only the temporary topmost state previously applied to this HWND.
        unsafe {
            SetWindowPos(
                self.hwnd,
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE,
            )
        }
        .map_err(|error| format!("SetWindowPos(HWND_NOTOPMOST) failed: {error}"))?;
        self.active = false;
        Ok(())
    }
}

#[allow(unsafe_code)]
impl Drop for TopmostGuard {
    fn drop(&mut self) {
        if self.active {
            // SAFETY: best-effort removal during error unwinding; explicit success paths call
            // deactivate and verify foreground again after the temporary z-order is removed.
            let _ = unsafe {
                SetWindowPos(
                    self.hwnd,
                    Some(HWND_NOTOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE,
                )
            };
            self.active = false;
        }
    }
}

#[allow(unsafe_code)]
fn activate_window(
    child: &mut Child,
    hwnd: HWND,
    process_id: u32,
) -> Result<&'static str, String> {
    let started = Instant::now();
    let mut topmost = None;
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("poll prototype during window activation: {error}"))?
        {
            return Err(format!(
                "prototype exited during window activation: {status}"
            ));
        }
        if started.elapsed() >= Duration::from_secs(5) && topmost.is_none() {
            topmost = Some(TopmostGuard::new(hwnd)?);
        }
        // SAFETY: hwnd belongs to the live child and was validated by PID. Only this prototype
        // window is raised/activated; unrelated hosted windows are never hidden or closed here.
        let _ = unsafe { BringWindowToTop(hwnd) };
        let _ = unsafe { SetForegroundWindow(hwnd) };
        let mut foreground = unsafe { GetForegroundWindow() };
        if foreground == hwnd {
            let method = if topmost.is_some() {
                "BringWindowToTop+SetForegroundWindow with temporary HWND_TOPMOST"
            } else {
                "BringWindowToTop+SetForegroundWindow"
            };
            if let Some(guard) = topmost.take() {
                guard.deactivate()?;
                foreground = unsafe { GetForegroundWindow() };
            }
            if foreground == hwnd {
                return Ok(method);
            }
        }
        let mut foreground_pid = 0;
        if foreground.0 != std::ptr::null_mut() {
            // SAFETY: GetWindowThreadProcessId writes only to the supplied valid PID pointer.
            unsafe { GetWindowThreadProcessId(foreground, Some(&mut foreground_pid)) };
        }
        if started.elapsed() >= ACTION_TIMEOUT {
            return Err(format!(
                "prototype HWND {} did not become foreground within {ACTION_TIMEOUT:?}; current foreground HWND={} PID={foreground_pid}, expected PID={process_id}; desktop={:?}",
                hwnd.0 as usize,
                foreground.0 as usize,
                desktop_observations(process_id),
            ));
        }
        thread::sleep(POLL_INTERVAL);
    }
}

#[allow(unsafe_code)]
fn inspect_child(
    child: &mut Child,
    triple: &str,
    binary_sha256: &str,
    binary_size: usize,
    identity: Value,
) -> Result<Inspection, String> {
    let process_id = child.id();
    let hwnd = wait_for_window(child, process_id)?;
    println!("A009_WINSAFE_UIA_STAGE target={triple} stage=window_found pid={process_id} hwnd={}", hwnd.0 as usize);
    let activation_method = activate_window(child, hwnd, process_id)?;
    println!("A009_WINSAFE_UIA_STAGE target={triple} stage=window_foreground pid={process_id} method={activation_method}");
    let com = ComApartment::new()?;
    // SAFETY: COM is initialized on this thread and CUIAutomation8 is created in-proc with no outer.
    let automation: IUIAutomation =
        unsafe { CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER) }
            .map_err(|error| format!("CoCreateInstance(CUIAutomation8) failed: {error}"))?;
    let count_zero = requirements("Count: 0");
    let count_one = requirements("Count: 1");
    let initial = wait_for_snapshot(
        child,
        &automation,
        hwnd,
        process_id,
        &count_zero,
        TREE_TIMEOUT,
    )?;
    println!("A009_WINSAFE_UIA_STAGE target={triple} stage=initial_snapshot elements={}", initial.elements.len());
    let initial_capture = wait_for_capture(child, &initial, process_id, None, "initial")?;
    println!("A009_WINSAFE_UIA_STAGE target={triple} stage=initial_capture sha256={}", initial_capture.png_sha256());

    let (after_increment, increment_focus) = focus_invoke_and_wait(
        child,
        &automation,
        hwnd,
        process_id,
        &initial,
        &count_zero,
        "increment",
        &count_one,
    )?;
    let increment_capture = wait_for_capture(
        child,
        &after_increment,
        process_id,
        Some(initial_capture.pixel_sha256()),
        "after_increment",
    )?;
    println!("A009_WINSAFE_UIA_STAGE target={triple} stage=increment_capture sha256={}", increment_capture.png_sha256());
    let (after_decrement, decrement_focus) = focus_invoke_and_wait(
        child,
        &automation,
        hwnd,
        process_id,
        &after_increment,
        &count_one,
        "decrement",
        &count_zero,
    )?;
    let (after_second_increment, second_increment_focus) = focus_invoke_and_wait(
        child,
        &automation,
        hwnd,
        process_id,
        &after_decrement,
        &count_zero,
        "increment",
        &count_one,
    )?;
    let (final_snapshot, reset_focus) = focus_invoke_and_wait(
        child,
        &automation,
        hwnd,
        process_id,
        &after_second_increment,
        &count_one,
        "reset",
        &count_zero,
    )?;
    let actions = vec![
        action_evidence(
            "increment",
            "Count: 0",
            "Count: 1",
            &after_increment,
            &increment_focus,
        )?,
        action_evidence(
            "decrement",
            "Count: 1",
            "Count: 0",
            &after_decrement,
            &decrement_focus,
        )?,
        action_evidence(
            "increment",
            "Count: 0",
            "Count: 1",
            &after_second_increment,
            &second_increment_focus,
        )?,
        action_evidence(
            "reset",
            "Count: 1",
            "Count: 0",
            &final_snapshot,
            &reset_focus,
        )?,
    ];
    let action_count = actions.len();
    let capture_evidence = json!({
        "initial": initial_capture.metadata("Count: 0", "smoke.png"),
        "after_increment": increment_capture.metadata("Count: 1", "increment.png"),
        "stable_consecutive_readback_verified": true,
        "pixel_sha256_changed_after_increment": initial_capture.pixel_sha256() != increment_capture.pixel_sha256(),
        "scope": "actual canvas HWND pixels only; not full-desktop capture, owner visual approval, or accessibility/visual conformance"
    });
    let report = json!({
        "schema": "rust-stat.winsafe-native-uia.v3",
        "kind": "native-uia-actions-and-canvas-pixel-capture",
        "execution": identity,
        "target": triple,
        "process_id": process_id,
        "hwnd": hwnd.0 as usize,
        "binary_sha256": binary_sha256,
        "binary_bytes": binary_size,
        "com_initialization_result": com.initialization_result,
        "window_foreground_verified": true,
        "window_activation_method": activation_method,
        "root": initial.root.to_json(),
        "initial": records_json(&initial.records),
        "initial_control_elements": initial.elements.len(),
        "actions": actions,
        "capture": capture_evidence,
        "final": records_json(&final_snapshot.records),
        "final_control_elements": final_snapshot.elements.len(),
        "final_count_text": "Count: 0",
        "note": "Direct Rust IUIAutomation COM SetFocus/Invoke, new snapshots, and actual canvas HWND GDI readback; not NVDA speech, physical input, exhaustive tree coverage, accessibility/visual conformance, or complete G9/G11 evidence"
    });
    Ok(Inspection {
        report,
        initial_elements: initial.elements.len(),
        final_elements: final_snapshot.elements.len(),
        required_elements: count_zero.len(),
        action_count,
        capture_files: vec![
            ("smoke.png", initial_capture),
            ("increment.png", increment_capture),
        ],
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

pub fn verify_real_binary() -> Result<PathBuf, String> {
    let triple = target_triple()?;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|error| format!("canonicalize workspace root: {error}"))?;
    let evidence_dir = root
        .join("target/dist")
        .join(triple)
        .join("a009-winsafe")
        .join("uia");
    if evidence_dir.exists() {
        std::fs::remove_dir_all(&evidence_dir)
            .map_err(|error| format!("remove stale UIA evidence: {error}"))?;
    }
    std::fs::create_dir_all(&evidence_dir)
        .map_err(|error| format!("create UIA evidence directory: {error}"))?;
    let binary = Path::new(env!("CARGO_BIN_EXE_winsafe-prototype"));
    let binary_content =
        std::fs::read(binary).map_err(|error| format!("read Winsafe prototype binary: {error}"))?;
    let binary_size = binary_content.len();
    let binary_sha256 = sha256_hex(&binary_content);
    // Validate all hosted identity inputs before spawning so fail-closed errors cannot leak a child.
    let identity = evidence_identity()?;
    let mut child = Command::new(binary)
        .current_dir(&root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("launch Winsafe prototype for UIA: {error}"))?;
    let process_id = child.id();
    let desktop_monitor = HostedDesktopMonitor::start(triple, process_id);
    let desktop_monitor_active = desktop_monitor.is_some();
    let inspection = inspect_child(&mut child, triple, &binary_sha256, binary_size, identity);
    let desktop_notes = match desktop_monitor {
        Some(monitor) => monitor.finish(),
        None => Ok(Vec::new()),
    };
    let cleanup = stop_child(&mut child, process_id);
    let output = child
        .wait_with_output()
        .map_err(|error| format!("collect UIA prototype output: {error}"))?;
    let logs = process_logs(&output);
    let mut inspection = inspection.map_err(|error| {
        format!(
            "UIA inspection failed: {error}; hosted_desktop={desktop_notes:?}; cleanup={cleanup:?}; {logs}"
        )
    })?;
    let desktop_notes = desktop_notes
        .map_err(|error| format!("hosted desktop monitor failed: {error}; {logs}"))?;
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
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.trim() != "Count: 0" {
        return Err(format!(
            "prototype stdout lacks the final reset Count: 0 result: {logs}"
        ));
    }
    inspection.report["clean_close"] = Value::Bool(clean_close);
    inspection.report["exit_success"] = Value::Bool(output.status.success());
    inspection.report["stdout_final_count_text_verified"] = Value::Bool(true);
    inspection.report["hosted_desktop"] = json!({
        "monitor_active": desktop_monitor_active,
        "scope": "only exact hosted Microsoft account setup, Start, or proportionally exact Search CoreWindow occluders on Actions ARM64; PID must differ from driver and child",
        "notes": desktop_notes,
    });
    inspection.report["lifecycle"] = json!({
        "child_alive_before_test_close": clean_close,
        "close_initiator": "native_uia_driver PostMessageW(WM_CLOSE)",
        "production_auto_close_hook": false,
        "automatic_capture_artifacts": [],
    });
    for (filename, capture) in &inspection.capture_files {
        let capture_path = evidence_dir.join(filename);
        std::fs::write(&capture_path, capture.png_bytes()).map_err(|error| {
            format!("write canvas capture {}: {error}", capture_path.display())
        })?;
        let stored = std::fs::read(&capture_path)
            .map_err(|error| format!("read back canvas capture {}: {error}", capture_path.display()))?;
        if sha256_hex(&stored) != capture.png_sha256() {
            return Err(format!("canvas capture readback hash mismatch: {}", capture_path.display()));
        }
        println!(
            "A009_WINSAFE_CAPTURE file={filename} bytes={} png_sha256={} pixel_sha256={} nonblank={}",
            stored.len(),
            capture.png_sha256(),
            capture.pixel_sha256(),
            capture.is_nonblank()
        );
    }
    let evidence_bytes = serde_json::to_vec_pretty(&inspection.report)
        .map_err(|error| format!("encode UIA evidence: {error}"))?;
    let path = evidence_dir.join("uia.json");
    std::fs::write(&path, &evidence_bytes)
        .map_err(|error| format!("write UIA evidence: {error}"))?;
    let compact = serde_json::to_string(&inspection.report)
        .map_err(|error| format!("encode compact UIA evidence: {error}"))?;
    let chunks = json_chunks(&compact);
    println!(
        "A009_WINSAFE_UIA_JSON_META bytes={} sha256={} chunks={}",
        compact.len(),
        sha256_hex(compact.as_bytes()),
        chunks.len()
    );
    for (index, chunk) in chunks.iter().enumerate() {
        println!(
            "A009_WINSAFE_UIA_JSON_CHUNK {}/{} {chunk}",
            index + 1,
            chunks.len()
        );
    }
    println!(
        "A009_WINSAFE_UIA target={triple} pid={process_id} initial_elements={} final_elements={} required={} actions={} focus_invoke_verified=true final_count=0 clean_close={clean_close} exit_success=true binary_sha256={binary_sha256} binary_bytes={binary_size} bytes={} sha256={} evidence={}",
        inspection.initial_elements,
        inspection.final_elements,
        inspection.required_elements,
        inspection.action_count,
        evidence_bytes.len(),
        sha256_hex(&evidence_bytes),
        path.display(),
    );
    println!(
        "A009_WINSAFE_UIA COM actions and canvas GDI captures are bounded; they are not NVDA, physical input, exhaustive UIA coverage, visual/accessibility conformance, purity exe, or cargo deny"
    );
    Ok(path)
}
