//! Win32 host for the hello window. All application-facing unsafe Win32 calls live in this module.

use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

use nalar_graphics::RasterImage;
use nalar_graphics::encode::encode_png;
use serde_json::json;
use windows_sys::Win32::Foundation::{GetLastError, HINSTANCE, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, BitBlt, ClientToScreen, CreateCompatibleDC,
    CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, EndPaint, GdiFlush, GetDC, HDC,
    HGDIOBJ, PAINTSTRUCT, ReleaseDC, SRCCOPY, SelectObject, SetDIBitsToDevice, UpdateWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, Sleep};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, BringWindowToTop, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW,
    DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetForegroundWindow,
    GetMessageW, HWND_TOPMOST, IDC_ARROW, IMAGE_ICON, IsIconic, IsWindowVisible, LR_SHARED,
    LoadCursorW, LoadImageW, MSG, PM_REMOVE, PeekMessageW, PostMessageW, PostQuitMessage,
    RegisterClassExW, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    SetForegroundWindow, SetWindowPos, ShowWindow, TranslateMessage, WM_CLOSE, WM_DESTROY,
    WM_PAINT, WM_QUIT, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

use super::raster::{agreement, color_count, draw};

const CLIENT_WIDTH: i32 = 640;
const CLIENT_HEIGHT: i32 = 420;
const CAPTURE_DELAY: Duration = Duration::from_millis(250);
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

#[derive(Debug)]
struct Capture {
    image: RasterImage,
    agreement: f64,
    colors: usize,
    visible: bool,
    iconic: bool,
    foreground: bool,
    origin_x: i32,
    origin_y: i32,
    screenshot_bytes: usize,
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
    match SmokeOptions::from_env()? {
        Some(options) => run_smoke(&options),
        None => run_normal(),
    }
}

fn reset_state() {
    *lock(&PAINTED) = None;
    *lock(&FAILURE) = None;
    DESTROYED.store(false, Ordering::SeqCst);
    EXIT_CODE.store(0, Ordering::SeqCst);
}

fn run_normal() -> Result<(), String> {
    let window = create_window()?;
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

/// Keeps the one-shot window above other runner windows without requiring foreground activation.
/// The normal application window is deliberately not always-on-top.
fn raise_smoke_window(hwnd: HWND) -> Result<(), String> {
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
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW | SWP_NOACTIVATE,
        )
    };
    if raised == 0 {
        return Err(last_error("SetWindowPos(HWND_TOPMOST)"));
    }
    Ok(())
}

fn run_smoke(options: &SmokeOptions) -> Result<(), String> {
    let window = create_window()?;
    raise_smoke_window(window.0)?;
    let started = Instant::now();
    let deadline = started + options.timeout;
    let mut capture: Option<Capture> = None;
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
        if capture.is_none()
            && !close_posted
            && painted().is_some()
            && started.elapsed() >= CAPTURE_DELAY
        {
            match capture_and_save(window.0, &options.screenshot) {
                Ok(found) => capture = Some(found),
                Err(error) => record_failure(error),
            }
            post_close(window.0);
            close_posted = true;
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
    let result: Result<(), String> = match (failure, capture.as_ref()) {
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
        capture.as_ref(),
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
    capture: Option<&Capture>,
) -> serde_json::Value {
    let mut report = json!({
        "status": status,
        "error": error,
        "clean_close": clean_close,
        "exit_code": exit_code,
        "destroyed": destroyed,
        "process_id": current_process_id(),
        "arch": std::env::consts::ARCH,
        "renderer": "rust-rgba-gdi-dib-software",
        "capture": "screen-client",
        "capture_tolerance": CAPTURE_TOLERANCE,
        "minimum_agreement": MINIMUM_AGREEMENT
    });
    if let Some(found) = capture {
        report["visible"] = json!(found.visible);
        report["iconic"] = json!(found.iconic);
        report["foreground"] = json!(found.foreground);
        report["origin_x"] = json!(found.origin_x);
        report["origin_y"] = json!(found.origin_y);
        report["width"] = json!(found.image.width());
        report["height"] = json!(found.image.height());
        report["colors"] = json!(found.colors);
        report["agreement"] = json!(found.agreement);
        report["screenshot_bytes"] = json!(found.screenshot_bytes);
    } else {
        report["visible"] = json!(false);
        report["iconic"] = json!(true);
        report["foreground"] = json!(false);
    }
    report
}

fn create_window() -> Result<Window, String> {
    let class_name = wide("NalarHelloWindow");
    let title = wide("Nalar — Windows Rust hello");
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

fn capture_and_save(hwnd: HWND, path: &Path) -> Result<Capture, String> {
    let expected = painted().ok_or("no successful Rust paint preceded capture")?;
    let (image, visible, iconic, foreground, origin_x, origin_y) = capture_screen(hwnd)?;
    let agreement = agreement(&expected, &image, CAPTURE_TOLERANCE)?;
    let colors = color_count(&image);
    let png = encode_png(&image).map_err(|error| format!("encode screenshot: {error}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create screenshot directory: {error}"))?;
    }
    std::fs::write(path, &png).map_err(|error| format!("cannot write screenshot: {error}"))?;
    Ok(Capture {
        image,
        agreement,
        colors,
        visible,
        iconic,
        foreground,
        origin_x,
        origin_y,
        screenshot_bytes: png.len(),
    })
}

fn capture_screen(hwnd: HWND) -> Result<(RasterImage, bool, bool, bool, i32, i32), String> {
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
    let mut origin = POINT::default();
    // SAFETY: both output structs are writable and hwnd is live.
    #[allow(unsafe_code)]
    unsafe {
        if GetClientRect(hwnd, &mut client) == 0 {
            return Err(last_error("GetClientRect(capture)"));
        }
        if ClientToScreen(hwnd, &mut origin) == 0 {
            return Err(last_error("ClientToScreen"));
        }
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
    let info = bitmap_info(width, height)?;
    let screen = ScreenDC::new()?;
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
            SRCCOPY,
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
    Ok((image, visible, iconic, foreground, origin.x, origin.y))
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
