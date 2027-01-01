//! Small native Win32 second-window host used to close eframe's child-viewport AccessKit gap.
//!
//! The worker and its HWND belong to this process, not to a second executable. Standard Win32
//! controls provide real UIA names/control types/Invoke while the main window remains eframe/wgpu.
//! This module intentionally proves only basic creation, minimum size, and close behavior.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::{null, null_mut};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;

use windows_sys::Win32::Foundation::{
    GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_WINDOW, DEFAULT_GUI_FONT, GetStockObject, HBRUSH, UpdateWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
    SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BN_CLICKED, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW,
    DestroyWindow, DispatchMessageW, GetClientRect, GetDlgItem, GetMessageW, HMENU, IDC_ARROW,
    IsWindow, LoadCursorW, MINMAXINFO, MSG, PostMessageW, PostQuitMessage, RegisterClassExW,
    SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SendMessageW, SetWindowPos, ShowWindow,
    TranslateMessage, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_GETMINMAXINFO, WM_SETFONT, WM_SIZE,
    WNDCLASSEXW, WS_CHILD, WS_CLIPSIBLINGS, WS_EX_APPWINDOW, WS_EX_WINDOWEDGE, WS_OVERLAPPEDWINDOW,
    WS_TABSTOP, WS_VISIBLE,
};

use crate::host::HostEvent;
use crate::model::Locale;

const CLASS_NAME: &str = "NalarA009NativeSecondWindow";
const WINDOW_STYLE: u32 = WS_OVERLAPPEDWINDOW;
const WINDOW_EX_STYLE: u32 = WS_EX_APPWINDOW | WS_EX_WINDOWEDGE;
const INITIAL_WIDTH: i32 = 420;
const INITIAL_HEIGHT: i32 = 260;
const MINIMUM_WIDTH: i32 = 280;
const MINIMUM_HEIGHT: i32 = 180;
const HEADING_ID: i32 = 4101;
const NOTICE_ID: i32 = 4102;
const CLOSE_ID: i32 = 4103;

#[derive(Default)]
struct SharedState {
    hwnd: Option<usize>,
    identity: usize,
    close_requested: bool,
}

impl SharedState {
    fn publish_hwnd(&mut self, hwnd: usize) -> bool {
        if self.close_requested {
            return false;
        }
        self.hwnd = Some(hwnd);
        self.identity = hwnd;
        true
    }

    fn request_close(&mut self) -> Option<usize> {
        self.close_requested = true;
        self.hwnd
    }
}

#[derive(Clone)]
struct WindowContext {
    events: Sender<HostEvent>,
    shared: Arc<Mutex<SharedState>>,
    repaint: egui::Context,
    generation: u64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn registry() -> &'static Mutex<HashMap<usize, WindowContext>> {
    static REGISTRY: OnceLock<Mutex<HashMap<usize, WindowContext>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn wide(value: &str) -> Result<Vec<u16>, String> {
    if value.contains('\0') {
        return Err("native window string contains NUL".to_owned());
    }
    Ok(value.encode_utf16().chain(std::iter::once(0)).collect())
}

fn last_error(operation: &str) -> String {
    // SAFETY: GetLastError takes no arguments and reads only this thread's error code.
    let code = unsafe { GetLastError() };
    format!("{operation} failed with Windows error {code}")
}

fn scale(logical: i32, dpi: u32) -> Result<i32, String> {
    if logical <= 0 || dpi == 0 {
        return Err(format!("invalid logical length/DPI: {logical}/{dpi}"));
    }
    let numerator = i64::from(logical) * i64::from(dpi);
    let scaled = (numerator + 48) / 96;
    i32::try_from(scaled).map_err(|_| format!("scaled length is out of range: {scaled}"))
}

fn module_instance() -> Result<HINSTANCE, String> {
    // SAFETY: a null module name requests this executable; the returned handle is borrowed.
    let instance = unsafe { GetModuleHandleW(null()) } as HINSTANCE;
    if instance.is_null() {
        Err(last_error("GetModuleHandleW"))
    } else {
        Ok(instance)
    }
}

fn ensure_class() -> Result<(), String> {
    static RESULT: OnceLock<Result<(), String>> = OnceLock::new();
    RESULT
        .get_or_init(|| {
            let instance = module_instance()?;
            let class_name = wide(CLASS_NAME)?;
            // SAFETY: IDC_ARROW is a shared system cursor and the null instance is explicitly
            // permitted for LoadCursorW. The returned cursor needs no destruction.
            let cursor = unsafe { LoadCursorW(null_mut(), IDC_ARROW) };
            if cursor.is_null() {
                return Err(last_error("LoadCursorW(IDC_ARROW)"));
            }
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(window_proc),
                hInstance: instance,
                hCursor: cursor,
                hbrBackground: (COLOR_WINDOW as usize + 1) as HBRUSH,
                lpszClassName: class_name.as_ptr(),
                ..WNDCLASSEXW::default()
            };
            // SAFETY: class and its strings are valid for this call; RegisterClassExW copies the
            // class description and window_proc has the required system ABI.
            if unsafe { RegisterClassExW(&class) } == 0 {
                return Err(last_error("RegisterClassExW(second window)"));
            }
            Ok(())
        })
        .clone()
}

fn outer_client_size(
    logical_width: i32,
    logical_height: i32,
    dpi: u32,
) -> Result<(i32, i32), String> {
    let mut rectangle = RECT {
        left: 0,
        top: 0,
        right: scale(logical_width, dpi)?,
        bottom: scale(logical_height, dpi)?,
    };
    // SAFETY: rectangle is writable; style/exstyle match CreateWindowExW and there is no menu.
    if unsafe { AdjustWindowRectExForDpi(&mut rectangle, WINDOW_STYLE, 0, WINDOW_EX_STYLE, dpi) }
        == 0
    {
        return Err(last_error("AdjustWindowRectExForDpi(second window)"));
    }
    Ok((
        rectangle.right - rectangle.left,
        rectangle.bottom - rectangle.top,
    ))
}

fn context(hwnd: HWND) -> Option<WindowContext> {
    lock(registry()).get(&(hwnd as usize)).cloned()
}

fn remove_context(hwnd: HWND) -> Option<WindowContext> {
    lock(registry()).remove(&(hwnd as usize))
}

fn report_error(hwnd: HWND, error: String) {
    eprintln!("NALAR_SECOND_WINDOW_ERROR {error}");
    if let Some(context) = context(hwnd) {
        let _ = context.events.send(HostEvent::SecondWindowFailed {
            generation: context.generation,
            hwnd: hwnd as usize,
            error,
        });
        context.repaint.request_repaint();
    }
}

fn place_control(
    parent: HWND,
    id: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<(), String> {
    // SAFETY: GetDlgItem returns a borrowed child HWND for this live parent and control ID.
    let child = unsafe { GetDlgItem(parent, id) };
    if child.is_null() {
        // WM_SIZE can arrive during CreateWindowExW before any child controls exist.
        return Ok(());
    }
    // SAFETY: child belongs to parent; null insert-after is valid with SWP_NOZORDER and activation
    // is unchanged. All dimensions were computed from the current client rectangle and DPI.
    if unsafe {
        SetWindowPos(
            child,
            null_mut(),
            x,
            y,
            width.max(1),
            height.max(1),
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    } == 0
    {
        return Err(last_error(&format!("SetWindowPos(control {id})")));
    }
    Ok(())
}

fn layout_controls(hwnd: HWND) -> Result<(), String> {
    let mut client = RECT::default();
    // SAFETY: client is writable and hwnd is the live window receiving WM_SIZE.
    if unsafe { GetClientRect(hwnd, &mut client) } == 0 {
        return Err(last_error("GetClientRect(native second window)"));
    }
    // SAFETY: GetDpiForWindow retains no pointer and hwnd remains live for this call.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        return Err(last_error("GetDpiForWindow(native second window layout)"));
    }
    let width = client.right - client.left;
    let height = client.bottom - client.top;
    let margin = scale(12, dpi)?;
    let heading_height = scale(26, dpi)?;
    let notice_height = scale(48, dpi)?;
    let button_width = scale(180, dpi)?;
    let button_height = scale(32, dpi)?;
    place_control(
        hwnd,
        HEADING_ID,
        margin,
        margin,
        width - 2 * margin,
        heading_height,
    )?;
    place_control(
        hwnd,
        NOTICE_ID,
        margin,
        margin + heading_height + margin,
        width - 2 * margin,
        notice_height,
    )?;
    place_control(
        hwnd,
        CLOSE_ID,
        margin,
        (height - margin - button_height).max(margin + heading_height + notice_height + 2 * margin),
        button_width,
        button_height,
    )
}

fn create_control(
    parent: HWND,
    instance: HINSTANCE,
    class: &str,
    text: &str,
    id: i32,
    dpi: u32,
    tab_stop: bool,
) -> Result<HWND, String> {
    let class = wide(class)?;
    let text = wide(text)?;
    let tab_style = if tab_stop { WS_TABSTOP } else { 0 };
    let style = WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | tab_style;
    // SAFETY: strings are NUL-terminated and live for the call; parent/instance are valid, the
    // positive control ID is cast to HMENU as required for child windows, and lpParam is null.
    let child = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            text.as_ptr(),
            style,
            0,
            0,
            scale(180, dpi)?,
            scale(32, dpi)?,
            parent,
            id as usize as HMENU,
            instance,
            null(),
        )
    };
    if child.is_null() {
        return Err(last_error(&format!("CreateWindowExW(control {id})")));
    }
    // SAFETY: DEFAULT_GUI_FONT is a shared stock object and needs no deletion. WM_SETFONT's
    // LPARAM=1 requests a redraw; the child remains owned by parent.
    unsafe {
        let font = GetStockObject(DEFAULT_GUI_FONT);
        if font.is_null() {
            return Err(last_error("GetStockObject(DEFAULT_GUI_FONT)"));
        }
        SendMessageW(child, WM_SETFONT, font as WPARAM, 1);
    }
    Ok(child)
}

#[allow(unsafe_code)]
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_GETMINMAXINFO => {
            // SAFETY: WM_GETMINMAXINFO supplies a writable MINMAXINFO in LPARAM on this thread.
            let limits = lparam as *mut MINMAXINFO;
            if limits.is_null() {
                return 0;
            }
            // SAFETY: the non-null LPARAM points to the message's writable MINMAXINFO.
            let limits = unsafe { &mut *limits };
            // SAFETY: hwnd is live and GetDpiForWindow retains no pointer.
            let dpi = unsafe { GetDpiForWindow(hwnd) };
            match outer_client_size(MINIMUM_WIDTH, MINIMUM_HEIGHT, dpi) {
                Ok((width, height)) => {
                    limits.ptMinTrackSize.x = width;
                    limits.ptMinTrackSize.y = height;
                    0
                }
                Err(error) => {
                    report_error(hwnd, error);
                    0
                }
            }
        }
        WM_SIZE => {
            if let Err(error) = layout_controls(hwnd) {
                report_error(hwnd, error);
                // SAFETY: hwnd is live and WM_CLOSE has the defined zero payload.
                unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
            }
            0
        }
        WM_COMMAND
            if (wparam & 0xffff) == CLOSE_ID as usize && ((wparam >> 16) as u32) == BN_CLICKED =>
        {
            // SAFETY: the unique native Close button requests the normal top-level WM_CLOSE path.
            if unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } == 0 {
                report_error(hwnd, last_error("PostMessageW(native Close button)"));
                // SAFETY: no pointers; prevents a failed close request from spinning forever.
                unsafe { PostQuitMessage(1) };
            }
            0
        }
        WM_CLOSE => {
            // SAFETY: DestroyWindow is called on the thread that owns hwnd.
            if unsafe { DestroyWindow(hwnd) } == 0 {
                report_error(hwnd, last_error("DestroyWindow(native second window)"));
                // SAFETY: no pointers; releases the worker message loop after a failed destroy.
                unsafe { PostQuitMessage(1) };
            }
            0
        }
        WM_DESTROY => {
            if let Some(context) = remove_context(hwnd) {
                lock(&context.shared).hwnd = None;
                let _ = context.events.send(HostEvent::SecondWindowClosed {
                    generation: context.generation,
                    hwnd: hwnd as usize,
                });
                context.repaint.request_repaint();
            }
            // SAFETY: no pointers; terminates only this native worker thread's message loop.
            unsafe { PostQuitMessage(0) };
            0
        }
        _ => {
            // SAFETY: DefWindowProcW receives the original message and parameters unchanged.
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
    }
}

struct OwnedWindow(HWND);

impl Drop for OwnedWindow {
    fn drop(&mut self) {
        // SAFETY: IsWindow checks the borrowed HWND before the owning thread attempts destruction.
        if unsafe { IsWindow(self.0) } != 0 {
            // SAFETY: this guard is dropped on the window's owning thread after all other guards.
            unsafe { DestroyWindow(self.0) };
        }
    }
}

struct RegistrationGuard {
    hwnd: HWND,
    shared: Arc<Mutex<SharedState>>,
}

impl Drop for RegistrationGuard {
    fn drop(&mut self) {
        let mut registry = lock(registry());
        let matches = registry
            .get(&(self.hwnd as usize))
            .is_some_and(|context| Arc::ptr_eq(&context.shared, &self.shared));
        if matches {
            registry.remove(&(self.hwnd as usize));
        }
        drop(registry);
        let mut shared = lock(&self.shared);
        if shared.hwnd == Some(self.hwnd as usize) {
            shared.hwnd = None;
        }
    }
}

fn message_loop() -> Result<(), String> {
    loop {
        let mut message = MSG::default();
        // SAFETY: message is writable; null HWND and zero filters select this thread's messages.
        let result = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
        if result == -1 {
            return Err(last_error("GetMessageW(native second window)"));
        }
        if result == 0 {
            return if message.wParam == 0 {
                Ok(())
            } else {
                Err(format!(
                    "native second-window message loop exited with {}",
                    message.wParam
                ))
            };
        }
        // SAFETY: GetMessageW initialized message and it remains alive for translation/dispatch.
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

fn run_window(
    events: Sender<HostEvent>,
    shared: Arc<Mutex<SharedState>>,
    locale: Locale,
    repaint: egui::Context,
    generation: u64,
) -> Result<(), String> {
    // SAFETY: this sets only the new worker thread's DPI context. A null return reports failure.
    if unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }.is_null()
    {
        return Err(last_error("SetThreadDpiAwarenessContext(PerMonitorV2)"));
    }
    ensure_class()?;
    let instance = module_instance()?;
    let (title, notice, close) = match locale {
        Locale::Id => (
            "Nalar — jendela kedua",
            "Host Win32 native; Snap Layouts dan state native belum diverifikasi.",
            "Tutup jendela kedua",
        ),
        Locale::En => (
            "Nalar — second window",
            "Native Win32 host; Snap Layouts and native window state are unverified.",
            "Close second window",
        ),
    };
    let class_name = wide(CLASS_NAME)?;
    let wide_title = wide(title)?;
    // SAFETY: strings/class/instance are valid; the window starts hidden and has no owner/menu.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE,
            class_name.as_ptr(),
            wide_title.as_ptr(),
            WINDOW_STYLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            INITIAL_WIDTH,
            INITIAL_HEIGHT,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    if hwnd.is_null() {
        return Err(last_error("CreateWindowExW(native second window)"));
    }
    let owned = OwnedWindow(hwnd);
    // SAFETY: GetDpiForWindow accepts the live hidden HWND and retains no pointer.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        return Err(last_error("GetDpiForWindow(native second window creation)"));
    }
    let (outer_width, outer_height) = outer_client_size(INITIAL_WIDTH, INITIAL_HEIGHT, dpi)?;
    // SAFETY: owned HWND is live; position/Z-order/activation remain unchanged during this resize.
    if unsafe {
        SetWindowPos(
            hwnd,
            null_mut(),
            0,
            0,
            outer_width,
            outer_height,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    } == 0
    {
        return Err(last_error(
            "SetWindowPos(native second window initial size)",
        ));
    }
    create_control(hwnd, instance, "STATIC", title, HEADING_ID, dpi, false)?;
    create_control(hwnd, instance, "STATIC", notice, NOTICE_ID, dpi, false)?;
    create_control(hwnd, instance, "BUTTON", close, CLOSE_ID, dpi, true)?;
    layout_controls(hwnd)?;
    if !lock(&shared).publish_hwnd(hwnd as usize) {
        // Close won the race before publication; OwnedWindow destroys the still-hidden HWND.
        return Ok(());
    }
    {
        let mut registry = lock(registry());
        if registry.contains_key(&(hwnd as usize)) {
            return Err(format!(
                "duplicate native HWND registration: {}",
                hwnd as usize
            ));
        }
        registry.insert(
            hwnd as usize,
            WindowContext {
                events: events.clone(),
                shared: Arc::clone(&shared),
                repaint: repaint.clone(),
                generation,
            },
        );
    }
    let _registration = RegistrationGuard {
        hwnd,
        shared: Arc::clone(&shared),
    };
    // SAFETY: owned HWND remains live; ShowWindow's return describes previous visibility, not
    // failure, so only UpdateWindow's documented BOOL is checked below.
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        if UpdateWindow(hwnd) == 0 {
            return Err(last_error("UpdateWindow(native second window)"));
        }
    }
    events
        .send(HostEvent::SecondWindowOpened {
            generation,
            hwnd: hwnd as usize,
            // SAFETY: GetCurrentProcessId takes no arguments and has no failure return.
            process_id: unsafe { GetCurrentProcessId() },
        })
        .map_err(|_| "host event receiver dropped after native second window opened".to_owned())?;
    repaint.request_repaint();
    let result = message_loop();
    drop(_registration);
    drop(owned);
    result
}

/// Owns the worker command handle. The worker thread exclusively owns and destroys the HWND.
pub struct NativeSecondWindow {
    shared: Arc<Mutex<SharedState>>,
    generation: u64,
    _worker: JoinHandle<()>,
}

impl NativeSecondWindow {
    pub fn spawn(
        events: Sender<HostEvent>,
        locale: Locale,
        repaint: egui::Context,
        generation: u64,
    ) -> Result<Self, String> {
        if generation == 0 {
            return Err("native second-window generation zero is invalid".to_owned());
        }
        let shared = Arc::new(Mutex::new(SharedState::default()));
        let worker_shared = Arc::clone(&shared);
        let run_shared = Arc::clone(&shared);
        let run_events = events.clone();
        let run_repaint = repaint.clone();
        let worker_repaint = repaint;
        let worker = std::thread::Builder::new()
            .name("nalar-second-window".to_owned())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    run_window(run_events, run_shared, locale, run_repaint, generation)
                }));
                let error = match result {
                    Ok(Ok(())) => None,
                    Ok(Err(error)) => Some(error),
                    Err(_) => Some("native second-window worker panicked".to_owned()),
                };
                if let Some(error) = error {
                    let hwnd = lock(&worker_shared).identity;
                    let _ = events.send(HostEvent::SecondWindowFailed {
                        generation,
                        hwnd,
                        error,
                    });
                    worker_repaint.request_repaint();
                }
            })
            .map_err(|error| format!("spawn native second-window worker: {error}"))?;
        Ok(Self {
            shared,
            generation,
            _worker: worker,
        })
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn identity(&self) -> Option<usize> {
        let identity = lock(&self.shared).identity;
        (identity != 0).then_some(identity)
    }

    pub fn close(&self) -> Result<(), String> {
        let hwnd = lock(&self.shared).request_close();
        let Some(hwnd) = hwnd else {
            // The worker checks close_requested before publishing/showing its HWND.
            return Ok(());
        };
        let hwnd = hwnd as HWND;
        // SAFETY: IsWindow validates the borrowed HWND before PostMessageW; no pointer is retained.
        if unsafe { IsWindow(hwnd) } == 0 {
            return Ok(());
        }
        // SAFETY: hwnd was live immediately above and WM_CLOSE has the defined zero payload.
        if unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } == 0 {
            return Err(last_error("PostMessageW(native second-window close)"));
        }
        Ok(())
    }
}

impl Drop for NativeSecondWindow {
    fn drop(&mut self) {
        let _ = self.close();
        // Dropping JoinHandle detaches rather than blocking the eframe thread indefinitely.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_scaling_and_invalid_values_are_explicit() {
        assert_eq!(scale(420, 96), Ok(420));
        assert_eq!(scale(420, 120), Ok(525));
        assert_eq!(scale(280, 144), Ok(420));
        assert!(scale(0, 96).is_err());
        assert!(scale(420, 0).is_err());
    }

    #[test]
    fn native_strings_reject_nul() {
        assert!(wide("Nalar").is_ok());
        assert!(wide("bad\0title").is_err());
    }

    #[test]
    fn close_before_hwnd_publication_is_latched() {
        let mut state = SharedState::default();
        assert_eq!(state.request_close(), None);
        assert!(!state.publish_hwnd(41));
        assert_eq!(state.hwnd, None);
        assert_eq!(state.identity, 0);
        assert!(state.close_requested);
    }

    #[test]
    fn published_hwnd_is_returned_to_close_and_then_cleared() {
        let mut state = SharedState::default();
        assert!(state.publish_hwnd(41));
        assert_eq!(state.identity, 41);
        assert_eq!(state.request_close(), Some(41));
        state.hwnd = None;
        assert_eq!(state.request_close(), None);
        assert!(state.close_requested);
    }

    #[test]
    fn zero_generation_is_rejected_before_spawning() {
        let (events, _receiver) = std::sync::mpsc::channel();
        let result = NativeSecondWindow::spawn(
            events,
            Locale::En,
            egui::Context::default(),
            0,
        );
        assert_eq!(
            result.err().as_deref(),
            Some("native second-window generation zero is invalid")
        );
    }
}
