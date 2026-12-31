//! Win32 host for the hello window. All application-facing unsafe Win32 calls live in this module.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

use nalar_graphics::RasterImage;
use nalar_graphics::encode::encode_png;
use serde_json::json;

use crate::build_info::BuildInfo;
use crate::data::RuntimeData;
use windows_sys::Win32::Foundation::{GetLastError, HINSTANCE, HWND, POINT, RECT, SetLastError};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, BitBlt, CAPTUREBLT, ClientToScreen,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, EndPaint,
    GdiFlush, GetDC, GetDeviceCaps, HDC, HGDIOBJ, LOGPIXELSX, LOGPIXELSY, PAINTSTRUCT, ReleaseDC,
    SRCCOPY, SelectObject, SetDIBitsToDevice, UpdateWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, Sleep};
use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetThreadDpiAwarenessContext};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, BringWindowToTop, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW,
    DefWindowProcW, DestroyWindow, DispatchMessageW, GA_ROOT, GWL_EXSTYLE, GetAncestor,
    GetClassNameW, GetClientRect, GetForegroundWindow, GetMessageW, GetSystemMetrics,
    GetWindowLongW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, HWND_TOPMOST,
    IDC_ARROW, IMAGE_ICON, IsIconic, IsWindowVisible, LR_SHARED, LoadCursorW, LoadImageW,
    MB_ICONWARNING, MB_OK, MSG, MessageBoxW, PM_REMOVE, PeekMessageW, PostMessageW,
    PostQuitMessage, RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, SWP_NOMOVE, SWP_NOSIZE,
    SWP_SHOWWINDOW, SetForegroundWindow, SetWindowPos, ShowWindow, TranslateMessage, WM_CLOSE,
    WM_DESTROY, WM_PAINT, WM_QUIT, WNDCLASSEXW, WS_EX_TOPMOST, WS_OVERLAPPEDWINDOW,
    WindowFromPoint,
};

use super::raster::{color_count, compare, draw};

const CLIENT_WIDTH: i32 = 640;
const CLIENT_HEIGHT: i32 = 420;
const CAPTURE_DELAY: Duration = Duration::from_millis(250);
const CAPTURE_RETRY_DELAY: Duration = Duration::from_millis(250);
const MAX_CAPTURE_ATTEMPTS: usize = 6;
const CAPTURE_TOLERANCE: u8 = 24;
const MINIMUM_AGREEMENT: f64 = 0.90;
const MAX_CAPTURE_PIXELS: usize = 16_777_216;

static PAINTED: Mutex<Option<RasterImage>> = Mutex::new(None);
static FAILURE: Mutex<Option<String>> = Mutex::new(None);
static DESTROYED: AtomicBool = AtomicBool::new(false);
static EXIT_CODE: AtomicI32 = AtomicI32::new(0);

#[derive(Debug)]
struct SmokeOptions {
    screenshot: PathBuf,
    report: PathBuf,
    timeout: Duration,
}

impl SmokeOptions {
    fn from_env() -> Result<Option<Self>, String> {
        let report = std::env::var_os("NALAR_SMOKE_REPORT").map(PathBuf::from);
        let screenshot = std::env::var_os("NALAR_SMOKE_SCREENSHOT").map(PathBuf::from);
        let (report, screenshot) = match (report, screenshot) {
            (Some(report), Some(screenshot)) => (report, screenshot),
            (None, None) => return Ok(None),
            _ => {
                return Err(
                    "smoke mode needs both NALAR_SMOKE_REPORT and NALAR_SMOKE_SCREENSHOT"
                        .to_string(),
                );
            }
        };
        let timeout = std::env::var("NALAR_SMOKE_TIMEOUT_MS")
            .unwrap_or_else(|_| "15000".to_string())
            .parse::<u64>()
            .map_err(|error| format!("invalid NALAR_SMOKE_TIMEOUT_MS: {error}"))?;
        if !(1_000..=60_000).contains(&timeout) {
            return Err("NALAR_SMOKE_TIMEOUT_MS must be within 1000..=60000".to_string());
        }
        Ok(Some(Self {
            screenshot,
            report,
            timeout: Duration::from_millis(timeout),
        }))
    }
}

struct ScreenCapture {
    image: RasterImage,
    visible: bool,
    iconic: bool,
    foreground: bool,
    origin_x: i32,
    origin_y: i32,
    client_screen_right: i32,
    client_screen_bottom: i32,
    window_rect: RECT,
    dpi: u32,
    dpi_context: isize,
    screen_dpi_x: i32,
    screen_dpi_y: i32,
    screen_width: i32,
    screen_height: i32,
    ex_style: u32,
    ex_style_error: u32,
    hit_tests: Vec<serde_json::Value>,
}

struct Capture {
    image: RasterImage,
    attempt: usize,
    agreement: f64,
    matching_pixels: usize,
    total_pixels: usize,
    mismatch_bounds: Option<[u32; 4]>,
    band_agreements: [f64; 4],
    colors: usize,
    visible: bool,
    iconic: bool,
    foreground: bool,
    origin_x: i32,
    origin_y: i32,
    client_screen_right: i32,
    client_screen_bottom: i32,
    window_rect: RECT,
    dpi: u32,
    dpi_context: isize,
    screen_dpi_x: i32,
    screen_dpi_y: i32,
    screen_width: i32,
    screen_height: i32,
    ex_style: u32,
    ex_style_error: u32,
    hit_tests: Vec<serde_json::Value>,
    screenshot_bytes: usize,
    captureblt_agreement: Option<f64>,
    captureblt_error: Option<String>,
}

impl Capture {
    fn to_json(&self) -> serde_json::Value {
        json!({
            "attempt": self.attempt,
            "visible": self.visible,
            "iconic": self.iconic,
            "foreground": self.foreground,
            "origin_x": self.origin_x,
            "origin_y": self.origin_y,
            "client_screen_right": self.client_screen_right,
            "client_screen_bottom": self.client_screen_bottom,
            "client_screen_width": self.client_screen_right - self.origin_x,
            "client_screen_height": self.client_screen_bottom - self.origin_y,
            "window_rect": [
                self.window_rect.left,
                self.window_rect.top,
                self.window_rect.right,
                self.window_rect.bottom
            ],
            "dpi": self.dpi,
            "dpi_context": self.dpi_context,
            "screen_dpi_x": self.screen_dpi_x,
            "screen_dpi_y": self.screen_dpi_y,
            "screen_width": self.screen_width,
            "screen_height": self.screen_height,
            "ex_style": self.ex_style,
            "ex_style_error": self.ex_style_error,
            "topmost": (self.ex_style & WS_EX_TOPMOST) != 0,
            "hit_tests": self.hit_tests.clone(),
            "width": self.image.width(),
            "height": self.image.height(),
            "colors": self.colors,
            "agreement": self.agreement,
            "matching_pixels": self.matching_pixels,
            "total_pixels": self.total_pixels,
            "mismatch_bounds": self.mismatch_bounds,
            "band_agreements": self.band_agreements,
            "screenshot_bytes": self.screenshot_bytes,
            "captureblt_agreement": self.captureblt_agreement,
            "captureblt_error": self.captureblt_error.as_deref()
        })
    }
}

/// Runs the normal window or the environment-selected one-shot smoke test.
pub fn run_from_env() -> Result<(), String> {
    let report = std::env::var_os("NALAR_SMOKE_REPORT").map(PathBuf::from);
    if let Some(path) = &report
        && path.exists()
    {
        std::fs::remove_file(path)
            .map_err(|error| format!("cannot remove old smoke report: {error}"))?;
    }
    let result = run_selected();
    if let Err(error) = &result
        && let Some(path) = &report
        && !path.exists()
    {
        let _ = write_json(
            path,
            &json!({
                "status": "error",
                "error": error,
                "clean_close": false,
                "capture": "screen-client"
            }),
        );
    }
    result
}

fn run_selected() -> Result<(), String> {
    reset_state();
    let build = BuildInfo::from_env()?;
    let runtime = RuntimeData::from_env(build)?;
    match SmokeOptions::from_env()? {
        Some(options) => run_smoke(&options, &runtime),
        None => run_normal(&runtime),
    }
}

fn reset_state() {
    *lock(&PAINTED) = None;
    *lock(&FAILURE) = None;
    DESTROYED.store(false, Ordering::SeqCst);
    EXIT_CODE.store(0, Ordering::SeqCst);
}

fn run_normal(runtime: &RuntimeData) -> Result<(), String> {
    let window = create_window(runtime.build())?;
    if let Some(warning) = runtime.warning() {
        show_data_warning(window.0, warning)?;
    }
    let exit_code = normal_message_loop()?;
    drop(window);
    if let Some(error) = failure() {
        return Err(error);
    }
    if exit_code != 0 || !DESTROYED.load(Ordering::SeqCst) {
        return Err(format!("window did not close cleanly (exit {exit_code})"));
    }
    Ok(())
}

/// Interactive runs must see a fallback; one-shot smoke runs record the same warning in JSON instead
/// of blocking automation on a modal dialog.
fn show_data_warning(hwnd: HWND, warning: &str) -> Result<(), String> {
    let text = wide(&format!("Nalar data location\n\n{warning}"));
    let caption = wide("Nalar — portable data fallback");
    // SAFETY: both wide strings are NUL-terminated and live through the call; hwnd is the live
    // window owned by this thread. MessageBoxW does not retain either pointer.
    #[allow(unsafe_code)]
    let selected = unsafe {
        MessageBoxW(
            hwnd,
            text.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONWARNING,
        )
    };
    if selected == 0 {
        return Err(last_error("MessageBoxW(portable data fallback)"));
    }
    Ok(())
}

/// Places the one-shot window at the top of the topmost group for real screen capture.
/// The normal application window is deliberately not always-on-top.
fn raise_smoke_window(hwnd: HWND) -> Result<(), String> {
    // HWND_TOPMOST alone only crosses non-topmost windows. Activation without SWP_NOACTIVATE and
    // BringWindowToTop afterwards also move the window above other topmost runner windows.
    // SAFETY: hwnd is the live window owned by this thread; the flags preserve its position/size.
    #[allow(unsafe_code)]
    let raised = unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        )
    };
    if raised == 0 {
        return Err(last_error("SetWindowPos(HWND_TOPMOST)"));
    }
    // SAFETY: hwnd remains live. Foreground requests can be denied by runner policy, so the capture
    // report records the resulting foreground and hit-test state instead of assuming success.
    #[allow(unsafe_code)]
    unsafe {
        SetForegroundWindow(hwnd);
        BringWindowToTop(hwnd);
        if UpdateWindow(hwnd) == 0 {
            return Err(last_error("UpdateWindow(raised smoke window)"));
        }
    }
    Ok(())
}

fn run_smoke(options: &SmokeOptions, runtime: &RuntimeData) -> Result<(), String> {
    let window = create_window(runtime.build())?;
    // The portable acceptance harness opts in to the real modal dialog, then reads and dismisses
    // it cross-process. Ordinary one-shot smoke runs retain their non-blocking JSON warning.
    if std::env::var("NALAR_SMOKE_SHOW_WARNING").as_deref() == Ok("1")
        && let Some(warning) = runtime.warning()
    {
        show_data_warning(window.0, warning)?;
    }
    raise_smoke_window(window.0)?;
    let started = Instant::now();
    let deadline = started + options.timeout;
    let mut next_capture = started + CAPTURE_DELAY;
    let mut captures = Vec::new();
    let mut close_posted = false;
    let mut timed_out = false;

    let exit_code = 'messages: loop {
        loop {
            let mut message = MSG::default();
            // SAFETY: `message` is a valid writable MSG; null HWND/filters select this thread's queue.
            #[allow(unsafe_code)]
            let available = unsafe { PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) };
            if available == 0 {
                break;
            }
            if message.message == WM_QUIT {
                break 'messages i32::try_from(message.wParam).unwrap_or(1);
            }
            // SAFETY: `message` was initialized by PeekMessageW and remains alive for both calls.
            #[allow(unsafe_code)]
            unsafe {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        if failure().is_some() && !close_posted {
            post_close(window.0);
            close_posted = true;
        }
        let now = Instant::now();
        if !close_posted
            && painted().is_some()
            && now >= next_capture
            && captures.len() < MAX_CAPTURE_ATTEMPTS
        {
            let attempt = captures.len() + 1;
            match capture_and_save(window.0, &options.screenshot, attempt) {
                Ok(found) => {
                    let passed = found.agreement >= MINIMUM_AGREEMENT && found.colors >= 8;
                    captures.push(found);
                    if passed || captures.len() == MAX_CAPTURE_ATTEMPTS {
                        post_close(window.0);
                        close_posted = true;
                    } else if let Err(error) = raise_smoke_window(window.0) {
                        record_failure(format!(
                            "could not raise the smoke window before capture retry {}: {error}",
                            captures.len() + 1
                        ));
                        post_close(window.0);
                        close_posted = true;
                    } else {
                        // A hosted shell window can take the topmost/foreground position after the
                        // initial raise. Retry from a freshly raised window; never relax the pixel
                        // comparison or substitute the privately rendered raster for screen pixels.
                        next_capture = Instant::now() + CAPTURE_RETRY_DELAY;
                    }
                }
                Err(error) => {
                    record_failure(error);
                    post_close(window.0);
                    close_posted = true;
                }
            }
        }
        if !timed_out && Instant::now() >= deadline {
            timed_out = true;
            record_failure(format!(
                "smoke test exceeded {} ms",
                options.timeout.as_millis()
            ));
            if !DESTROYED.load(Ordering::SeqCst) {
                // SAFETY: `window.0` is owned by this thread and destroyed at most once via the guard.
                #[allow(unsafe_code)]
                let destroyed_now = unsafe { DestroyWindow(window.0) };
                if destroyed_now == 0 {
                    record_failure(last_error("DestroyWindow(timeout)"));
                }
            }
            // SAFETY: guarantees termination even if the OS refused every destroy request.
            #[allow(unsafe_code)]
            unsafe {
                PostQuitMessage(1);
            }
            close_posted = true;
        }
        // SAFETY: Sleep has no pointer arguments and only yields this thread for five milliseconds.
        #[allow(unsafe_code)]
        unsafe {
            Sleep(5);
        }
    };
    drop(window);

    let failure = failure();
    let destroyed = DESTROYED.load(Ordering::SeqCst);
    let clean_close = destroyed && exit_code == 0 && failure.is_none();
    let result: Result<(), String> = match (failure, captures.last()) {
        (Some(error), _) => Err(error),
        (None, _) if exit_code != 0 => Err(format!("window exit code was {exit_code}")),
        (None, _) if !destroyed => Err("window was not destroyed".to_string()),
        (None, None) => Err("window closed before a screenshot was captured".to_string()),
        (None, Some(found)) if found.agreement < MINIMUM_AGREEMENT => Err(format!(
            "screen/raster agreement {:.3} is below {MINIMUM_AGREEMENT:.2}",
            found.agreement
        )),
        (None, Some(found)) if found.colors < 8 => {
            Err("screen capture has too few colours".to_string())
        }
        (None, Some(_)) => Ok(()),
    };
    let (status, error) = match &result {
        Ok(()) => ("success", None),
        Err(error) => ("error", Some(error.as_str())),
    };
    let report = smoke_report(
        status,
        error,
        clean_close,
        exit_code,
        destroyed,
        &captures,
        runtime,
    );
    write_json(&options.report, &report)?;
    result
}

fn smoke_report(
    status: &str,
    error: Option<&str>,
    clean_close: bool,
    exit_code: i32,
    destroyed: bool,
    captures: &[Capture],
    runtime: &RuntimeData,
) -> serde_json::Value {
    let mut report = json!({
        "status": status,
        "data": runtime.to_json(),
        "error": error,
        "clean_close": clean_close,
        "exit_code": exit_code,
        "destroyed": destroyed,
        "process_id": current_process_id(),
        "arch": std::env::consts::ARCH,
        "renderer": "rust-rgba-gdi-dib-software",
        "capture": "screen-client",
        "capture_tolerance": CAPTURE_TOLERANCE,
        "minimum_agreement": MINIMUM_AGREEMENT,
        "capture_attempt_count": captures.len(),
        "capture_attempts": captures.iter().map(Capture::to_json).collect::<Vec<_>>()
    });
    if let Some(found) = captures.last() {
        let details = found.to_json();
        if let Some(values) = details.as_object() {
            for (key, value) in values {
                report[key.as_str()] = value.clone();
            }
        }
    } else {
        report["visible"] = json!(false);
        report["iconic"] = json!(true);
        report["foreground"] = json!(false);
    }
    report
}

fn create_window(build: &BuildInfo) -> Result<Window, String> {
    let class_name = wide("NalarHelloWindow");
    let title = wide(&build.title());
    // SAFETY: null module name requests this executable; the returned module handle is borrowed.
    #[allow(unsafe_code)]
    let instance = unsafe { GetModuleHandleW(null()) } as HINSTANCE;
    if instance.is_null() {
        return Err(last_error("GetModuleHandleW"));
    }
    // SAFETY: resource ID 1 is the generated application icon; LR_SHARED icons need no destruction.
    #[allow(unsafe_code)]
    let (icon, small_icon, cursor) = unsafe {
        (
            LoadImageW(instance, 1 as _, IMAGE_ICON, 32, 32, LR_SHARED),
            LoadImageW(instance, 1 as _, IMAGE_ICON, 16, 16, LR_SHARED),
            LoadCursorW(null_mut(), IDC_ARROW),
        )
    };
    if icon.is_null() || small_icon.is_null() || cursor.is_null() {
        return Err(last_error("loading the generated icon or shared cursor"));
    }
    let class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(window_proc),
        hInstance: instance,
        hIcon: icon,
        hCursor: cursor,
        lpszClassName: class_name.as_ptr(),
        hIconSm: small_icon,
        ..WNDCLASSEXW::default()
    };
    // SAFETY: `class` and its static strings are valid; window_proc has the required ABI.
    #[allow(unsafe_code)]
    let atom = unsafe { RegisterClassExW(&class) };
    if atom == 0 {
        return Err(last_error("RegisterClassExW"));
    }

    let style = WS_OVERLAPPEDWINDOW;
    let mut rectangle = RECT {
        left: 0,
        top: 0,
        right: CLIENT_WIDTH,
        bottom: CLIENT_HEIGHT,
    };
    // SAFETY: `rectangle` is writable and the style/menu values match CreateWindowExW below.
    #[allow(unsafe_code)]
    let adjusted = unsafe { AdjustWindowRectEx(&mut rectangle, style, 0, 0) };
    if adjusted == 0 {
        return Err(last_error("AdjustWindowRectEx"));
    }
    // SAFETY: all strings and the class atom remain alive; null parent/menu/param are permitted.
    #[allow(unsafe_code)]
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rectangle.right - rectangle.left,
            rectangle.bottom - rectangle.top,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    };
    if hwnd.is_null() {
        return Err(last_error("CreateWindowExW"));
    }
    let window = Window(hwnd);
    // SAFETY: `hwnd` is a live window owned by this thread.
    #[allow(unsafe_code)]
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
    }
    // SAFETY: `hwnd` remains live; these calls only request visibility/focus and a paint.
    #[allow(unsafe_code)]
    unsafe {
        if UpdateWindow(hwnd) == 0 {
            return Err(last_error("UpdateWindow"));
        }
        SetForegroundWindow(hwnd);
        BringWindowToTop(hwnd);
        if UpdateWindow(hwnd) == 0 {
            return Err(last_error("UpdateWindow(foreground)"));
        }
    }
    Ok(window)
}

struct Window(HWND);

impl Drop for Window {
    fn drop(&mut self) {
        if !DESTROYED.load(Ordering::SeqCst) {
            // SAFETY: this guard owns the HWND and destroys it only if WM_DESTROY has not done so.
            #[allow(unsafe_code)]
            unsafe {
                DestroyWindow(self.0);
            }
        }
    }
}

#[allow(unsafe_code)]
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    match message {
        WM_PAINT => {
            match paint(hwnd) {
                Ok(image) => *lock(&PAINTED) = Some(image),
                Err(error) => {
                    record_failure(error);
                    // SAFETY: PostQuitMessage has no pointer arguments and targets this thread.
                    unsafe { PostQuitMessage(1) };
                }
            }
            0
        }
        WM_CLOSE => {
            // SAFETY: WM_CLOSE for this HWND requests destruction on the owning UI thread.
            if unsafe { DestroyWindow(hwnd) } == 0 {
                record_failure(last_error("DestroyWindow(WM_CLOSE)"));
                // SAFETY: no pointers; reports failure to this thread's message loop.
                unsafe { PostQuitMessage(1) };
            }
            0
        }
        WM_DESTROY => {
            DESTROYED.store(true, Ordering::SeqCst);
            // SAFETY: no pointers; uses the process-wide exit code recorded for this one window.
            unsafe { PostQuitMessage(EXIT_CODE.load(Ordering::SeqCst)) };
            0
        }
        _ => {
            // SAFETY: DefWindowProcW receives the original message and parameters unchanged.
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
    }
}

fn paint(hwnd: HWND) -> Result<RasterImage, String> {
    let mut paint = PAINTSTRUCT::default();
    // SAFETY: `paint` is writable and hwnd is the window being painted by its UI thread.
    #[allow(unsafe_code)]
    let dc = unsafe { BeginPaint(hwnd, &mut paint) };
    if dc.is_null() {
        return Err(last_error("BeginPaint"));
    }
    let result = paint_dc(hwnd, dc);
    // SAFETY: EndPaint balances this successful BeginPaint with the same PAINTSTRUCT, even on error.
    #[allow(unsafe_code)]
    let ended = unsafe { EndPaint(hwnd, &paint) };
    if ended == 0 && result.is_ok() {
        return Err(last_error("EndPaint"));
    }
    result
}

fn paint_dc(hwnd: HWND, dc: HDC) -> Result<RasterImage, String> {
    let mut client = RECT::default();
    // SAFETY: `client` is writable and hwnd/dc belong to the current paint operation.
    #[allow(unsafe_code)]
    if unsafe { GetClientRect(hwnd, &mut client) } == 0 {
        return Err(last_error("GetClientRect"));
    }
    let width = u32::try_from(client.right - client.left).map_err(|_| "invalid client width")?;
    let height = u32::try_from(client.bottom - client.top).map_err(|_| "invalid client height")?;
    let image = draw(width, height)?;
    present(dc, &image)?;
    Ok(image)
}

fn present(dc: HDC, image: &RasterImage) -> Result<(), String> {
    let (width, height) = (image.width(), image.height());
    let mut bgra = Vec::with_capacity(image.pixels().len());
    for pixel in image.pixels().as_chunks::<4>().0 {
        bgra.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
    }
    let info = bitmap_info(width, height)?;
    // SAFETY: BGRAs has exactly width*height*4 bytes; info describes a top-down 32-bpp DIB.
    #[allow(unsafe_code)]
    let rows = unsafe {
        SetDIBitsToDevice(
            dc,
            0,
            0,
            width,
            height,
            0,
            0,
            0,
            height,
            bgra.as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
        )
    };
    if rows != height as i32 {
        return Err(last_error("SetDIBitsToDevice"));
    }
    // SAFETY: GdiFlush has no arguments and flushes this thread's GDI batch.
    #[allow(unsafe_code)]
    if unsafe { GdiFlush() } == 0 {
        return Err(last_error("GdiFlush"));
    }
    Ok(())
}

fn bitmap_info(width: u32, height: u32) -> Result<BITMAPINFO, String> {
    let width_i32 = i32::try_from(width).map_err(|_| "image is too wide")?;
    let height_i32 = i32::try_from(height).map_err(|_| "image is too tall")?;
    let size = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or("DIB size overflow")?;
    Ok(BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width_i32,
            biHeight: -height_i32, // Negative height selects top-down rows.
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: size,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    })
}

fn capture_and_save(hwnd: HWND, path: &Path, attempt: usize) -> Result<Capture, String> {
    let expected = painted().ok_or("no successful Rust paint preceded capture")?;
    let screen = capture_screen(hwnd, SRCCOPY)?;
    let comparison = compare(&expected, &screen.image, CAPTURE_TOLERANCE)?;
    let colors = color_count(&screen.image);
    let (captureblt_agreement, captureblt_error) =
        if comparison.fraction() < MINIMUM_AGREEMENT || colors < 8 {
            match capture_screen(hwnd, SRCCOPY | CAPTUREBLT) {
                Ok(other) => match compare(&expected, &other.image, CAPTURE_TOLERANCE) {
                    Ok(other_comparison) => (Some(other_comparison.fraction()), None),
                    Err(error) => (None, Some(error)),
                },
                Err(error) => (None, Some(error)),
            }
        } else {
            (None, None)
        };
    let png = encode_png(&screen.image).map_err(|error| format!("encode screenshot: {error}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create screenshot directory: {error}"))?;
    }
    std::fs::write(path, &png).map_err(|error| format!("cannot write screenshot: {error}"))?;
    Ok(Capture {
        image: screen.image,
        attempt,
        agreement: comparison.fraction(),
        matching_pixels: comparison.matching,
        total_pixels: comparison.total,
        mismatch_bounds: comparison.mismatch_bounds,
        band_agreements: std::array::from_fn(|band| comparison.band_fraction(band)),
        colors,
        visible: screen.visible,
        iconic: screen.iconic,
        foreground: screen.foreground,
        origin_x: screen.origin_x,
        origin_y: screen.origin_y,
        client_screen_right: screen.client_screen_right,
        client_screen_bottom: screen.client_screen_bottom,
        window_rect: screen.window_rect,
        dpi: screen.dpi,
        dpi_context: screen.dpi_context,
        screen_dpi_x: screen.screen_dpi_x,
        screen_dpi_y: screen.screen_dpi_y,
        screen_width: screen.screen_width,
        screen_height: screen.screen_height,
        ex_style: screen.ex_style,
        ex_style_error: screen.ex_style_error,
        hit_tests: screen.hit_tests,
        screenshot_bytes: png.len(),
        captureblt_agreement,
        captureblt_error,
    })
}

fn capture_screen(hwnd: HWND, rop: u32) -> Result<ScreenCapture, String> {
    // SAFETY: hwnd is live during capture; these queries have no pointers.
    #[allow(unsafe_code)]
    let (visible, iconic, foreground) = unsafe {
        (
            IsWindowVisible(hwnd) != 0,
            IsIconic(hwnd) != 0,
            GetForegroundWindow() == hwnd,
        )
    };
    if !visible || iconic {
        return Err(format!(
            "window is not visible for capture (visible={visible}, iconic={iconic})"
        ));
    }
    let mut client = RECT::default();
    let mut window_rect = RECT::default();
    let mut origin = POINT::default();
    // SAFETY: all output structs are writable and hwnd is live.
    #[allow(unsafe_code)]
    unsafe {
        if GetClientRect(hwnd, &mut client) == 0 {
            return Err(last_error("GetClientRect(capture)"));
        }
        if GetWindowRect(hwnd, &mut window_rect) == 0 {
            return Err(last_error("GetWindowRect(capture)"));
        }
        if ClientToScreen(hwnd, &mut origin) == 0 {
            return Err(last_error("ClientToScreen(origin)"));
        }
    }
    let mut bottom_right = POINT {
        x: client.right,
        y: client.bottom,
    };
    // SAFETY: `bottom_right` is writable and hwnd remains live for the coordinate conversion.
    #[allow(unsafe_code)]
    if unsafe { ClientToScreen(hwnd, &mut bottom_right) } == 0 {
        return Err(last_error("ClientToScreen(bottom-right)"));
    }
    let width = u32::try_from(client.right - client.left).map_err(|_| "invalid capture width")?;
    let height = u32::try_from(client.bottom - client.top).map_err(|_| "invalid capture height")?;
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or("capture size overflow")?;
    if pixels == 0 || pixels > MAX_CAPTURE_PIXELS {
        return Err(format!(
            "capture pixel count {pixels} exceeds the safety budget"
        ));
    }
    // SAFETY: hwnd is live; the context/metrics queries have no pointer arguments. SetLastError
    // clears stale state so a zero extended style can be distinguished from a failed query.
    #[allow(unsafe_code)]
    let (dpi, dpi_context, screen_width, screen_height, ex_style, ex_style_error) = unsafe {
        let dpi = GetDpiForWindow(hwnd);
        let context = GetThreadDpiAwarenessContext() as isize;
        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let screen_height = GetSystemMetrics(SM_CYSCREEN);
        SetLastError(0);
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let ex_style_error = GetLastError();
        (
            dpi,
            context,
            screen_width,
            screen_height,
            ex_style as u32,
            ex_style_error,
        )
    };
    let hit_points = [
        POINT {
            x: origin.x + width as i32 / 2,
            y: origin.y + height as i32 / 2,
        },
        POINT {
            x: origin.x + 8,
            y: origin.y + 8,
        },
        POINT {
            x: origin.x + width as i32 - 9,
            y: origin.y + 8,
        },
        POINT {
            x: origin.x + 8,
            y: origin.y + height as i32 - 9,
        },
        POINT {
            x: origin.x + width as i32 - 9,
            y: origin.y + height as i32 - 9,
        },
    ];
    let mut described = BTreeSet::new();
    let hit_tests = hit_points
        .iter()
        .map(|point| {
            // SAFETY: each point is a plain value inside the live window's screen rectangle.
            #[allow(unsafe_code)]
            let hit = unsafe { WindowFromPoint(*point) };
            let details = described
                .insert(hit as usize)
                .then(|| describe_window(hit, hwnd));
            json!({
                "x": point.x,
                "y": point.y,
                "hwnd": hit as usize,
                "own_hwnd": hwnd as usize,
                "own_window": hit == hwnd,
                "window": details
            })
        })
        .collect();
    let info = bitmap_info(width, height)?;
    let screen = ScreenDC::new()?;
    let log_pixels_x = i32::try_from(LOGPIXELSX).map_err(|_| "invalid LOGPIXELSX index")?;
    let log_pixels_y = i32::try_from(LOGPIXELSY).map_err(|_| "invalid LOGPIXELSY index")?;
    // SAFETY: the screen DC is live and both capability indices are read-only queries.
    #[allow(unsafe_code)]
    let (screen_dpi_x, screen_dpi_y) = unsafe {
        (
            GetDeviceCaps(screen.0, log_pixels_x),
            GetDeviceCaps(screen.0, log_pixels_y),
        )
    };
    let memory = MemoryDC::new(screen.0)?;
    let mut bits = null_mut();
    // SAFETY: info is a valid top-down DIB description and `bits` is a valid out-pointer.
    #[allow(unsafe_code)]
    let bitmap =
        unsafe { CreateDIBSection(screen.0, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0) };
    if bitmap.is_null() {
        return Err(last_error("CreateDIBSection"));
    }
    let bitmap = Dib(bitmap);
    if bits.is_null() {
        return Err("CreateDIBSection returned a null bit buffer".to_string());
    }
    let mut selection = Selection::new(memory.0, bitmap.0)?;
    // SAFETY: all DCs and the selected DIB are live; coordinates describe the client rectangle.
    #[allow(unsafe_code)]
    let copied = unsafe {
        BitBlt(
            memory.0,
            0,
            0,
            width as i32,
            height as i32,
            screen.0,
            origin.x,
            origin.y,
            rop,
        )
    };
    if copied == 0 {
        return Err(last_error("BitBlt(screen client)"));
    }
    selection.restore()?;
    // SAFETY: GdiFlush has no arguments and completes the screen-to-DIB copy.
    #[allow(unsafe_code)]
    if unsafe { GdiFlush() } == 0 {
        return Err(last_error("GdiFlush(capture)"));
    }
    let byte_len = pixels
        .checked_mul(4)
        .ok_or("capture byte length overflow")?;
    // SAFETY: CreateDIBSection returned `bits` for exactly byte_len bytes; the bitmap is deselected,
    // flushed, and kept alive by `bitmap` while this shared slice is copied.
    #[allow(unsafe_code)]
    let source = unsafe { std::slice::from_raw_parts(bits.cast::<u8>(), byte_len) };
    let mut rgba = Vec::with_capacity(byte_len);
    for pixel in source.as_chunks::<4>().0 {
        rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
    }
    let image = RasterImage::new(width, height, rgba).ok_or("invalid captured raster")?;
    Ok(ScreenCapture {
        image,
        visible,
        iconic,
        foreground,
        origin_x: origin.x,
        origin_y: origin.y,
        client_screen_right: bottom_right.x,
        client_screen_bottom: bottom_right.y,
        window_rect,
        dpi,
        dpi_context,
        screen_dpi_x,
        screen_dpi_y,
        screen_width,
        screen_height,
        ex_style,
        ex_style_error,
        hit_tests,
    })
}

/// Identifies a window returned by WindowFromPoint without changing its state or Z order.
fn describe_window(hwnd: HWND, own_hwnd: HWND) -> serde_json::Value {
    if hwnd.is_null() {
        return json!({ "hwnd": 0, "own_hwnd": own_hwnd as usize });
    }
    let mut rectangle = RECT::default();
    let mut process_id = 0_u32;
    // SAFETY: hwnd came from WindowFromPoint; all output pointers refer to live local values.
    #[allow(unsafe_code)]
    let (rectangle_ok, thread_id, root, visible) = unsafe {
        let rectangle_ok = GetWindowRect(hwnd, &mut rectangle) != 0;
        let thread_id = GetWindowThreadProcessId(hwnd, &mut process_id);
        let root = GetAncestor(hwnd, GA_ROOT);
        let visible = IsWindowVisible(hwnd) != 0;
        (rectangle_ok, thread_id, root, visible)
    };
    json!({
        "hwnd": hwnd as usize,
        "own_hwnd": own_hwnd as usize,
        "root_hwnd": root as usize,
        "process_id": process_id,
        "same_process": process_id == current_process_id(),
        "thread_id": thread_id,
        "visible": visible,
        "class_name": window_text(hwnd, false),
        "title": window_text(hwnd, true),
        "rect": rectangle_ok.then_some([
            rectangle.left,
            rectangle.top,
            rectangle.right,
            rectangle.bottom
        ])
    })
}

fn window_text(hwnd: HWND, title: bool) -> String {
    let mut buffer = [0_u16; 256];
    // SAFETY: buffer is writable for its full length and hwnd is borrowed only for this query.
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

struct ScreenDC(HDC);

impl ScreenDC {
    fn new() -> Result<Self, String> {
        // SAFETY: null HWND requests the screen DC; the guard releases it with the same null HWND.
        #[allow(unsafe_code)]
        let dc = unsafe { GetDC(null_mut()) };
        if dc.is_null() {
            Err(last_error("GetDC(screen)"))
        } else {
            Ok(Self(dc))
        }
    }
}

impl Drop for ScreenDC {
    fn drop(&mut self) {
        // SAFETY: this guard releases its own screen DC exactly once.
        #[allow(unsafe_code)]
        unsafe {
            ReleaseDC(null_mut(), self.0);
        }
    }
}

struct MemoryDC(HDC);

impl MemoryDC {
    fn new(source: HDC) -> Result<Self, String> {
        // SAFETY: source is a live screen DC; the returned compatible DC is owned by this guard.
        #[allow(unsafe_code)]
        let dc = unsafe { CreateCompatibleDC(source) };
        if dc.is_null() {
            Err(last_error("CreateCompatibleDC"))
        } else {
            Ok(Self(dc))
        }
    }
}

impl Drop for MemoryDC {
    fn drop(&mut self) {
        // SAFETY: this guard deletes its own compatible DC after the selection guard is dropped.
        #[allow(unsafe_code)]
        unsafe {
            DeleteDC(self.0);
        }
    }
}

struct Dib(windows_sys::Win32::Graphics::Gdi::HBITMAP);

impl Drop for Dib {
    fn drop(&mut self) {
        // SAFETY: this guard deletes its own unselected DIB after Selection has been restored.
        #[allow(unsafe_code)]
        unsafe {
            DeleteObject(self.0);
        }
    }
}

struct Selection {
    dc: HDC,
    previous: HGDIOBJ,
    active: bool,
}

impl Selection {
    fn new(dc: HDC, bitmap: HGDIOBJ) -> Result<Self, String> {
        // SAFETY: dc is compatible with bitmap; SelectObject returns the previous GDI object.
        #[allow(unsafe_code)]
        let previous = unsafe { SelectObject(dc, bitmap) };
        if previous.is_null() || previous as isize == -1 {
            Err(last_error("SelectObject(DIB)"))
        } else {
            Ok(Self {
                dc,
                previous,
                active: true,
            })
        }
    }

    fn restore(&mut self) -> Result<(), String> {
        if !self.active {
            return Ok(());
        }
        // SAFETY: this restores the exact object returned by the matching SelectObject call.
        #[allow(unsafe_code)]
        let result = unsafe { SelectObject(self.dc, self.previous) };
        if result.is_null() || result as isize == -1 {
            Err(last_error("SelectObject(restore)"))
        } else {
            self.active = false;
            Ok(())
        }
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

fn normal_message_loop() -> Result<i32, String> {
    loop {
        let mut message = MSG::default();
        // SAFETY: `message` is writable; null HWND and zero filters select all thread messages.
        #[allow(unsafe_code)]
        let result = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
        if result == -1 {
            return Err(last_error("GetMessageW"));
        }
        if result == 0 {
            return Ok(i32::try_from(message.wParam).unwrap_or(1));
        }
        // SAFETY: GetMessageW initialized `message`; it remains alive for translation/dispatch.
        #[allow(unsafe_code)]
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

fn post_close(hwnd: HWND) {
    // SAFETY: hwnd is owned by this UI thread; WM_CLOSE has zero wparam/lparam.
    #[allow(unsafe_code)]
    let posted = unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
    if posted == 0 {
        record_failure(last_error("PostMessageW(WM_CLOSE)"));
        if !DESTROYED.load(Ordering::SeqCst) {
            // SAFETY: fallback destruction is limited to the still-live owned HWND.
            #[allow(unsafe_code)]
            let destroyed = unsafe { DestroyWindow(hwnd) };
            if destroyed == 0 {
                record_failure(last_error("DestroyWindow(PostMessageW fallback)"));
                // SAFETY: a failed fallback must not leave the one-shot loop waiting forever.
                #[allow(unsafe_code)]
                unsafe {
                    PostQuitMessage(1);
                }
            }
        }
    }
}

fn painted() -> Option<RasterImage> {
    lock(&PAINTED).clone()
}

fn record_failure(error: String) {
    let mut failure = lock(&FAILURE);
    if failure.is_none() {
        *failure = Some(error);
        EXIT_CODE.store(1, Ordering::SeqCst);
    }
}

fn failure() -> Option<String> {
    lock(&FAILURE).clone()
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn current_process_id() -> u32 {
    // SAFETY: GetCurrentProcessId has no arguments or memory-safety preconditions.
    #[allow(unsafe_code)]
    unsafe {
        GetCurrentProcessId()
    }
}

fn last_error(context: &str) -> String {
    // SAFETY: GetLastError has no arguments and is called on the thread that made the Win32 call.
    #[allow(unsafe_code)]
    let code = unsafe { GetLastError() };
    format!("{context}: Win32 error {code}")
}

fn write_json(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create report directory: {error}"))?;
    }
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|error| format!("encode report: {error}"))?;
    std::fs::write(path, bytes)
        .map_err(|error| format!("cannot write report {}: {error}", path.display()))
}
