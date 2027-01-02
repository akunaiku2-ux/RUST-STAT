//! Actual canvas-pixel capture for the external Winsafe driver.
//!
//! This reads the canvas HWND reported by UIA through its window DC and a compatible GDI bitmap.
//! It is not a full-desktop screenshot, a renderer-only image, or proof of visual conformance.

use std::collections::BTreeSet;
use std::mem::size_of;

use nalar_graphics::RasterImage;
use nalar_graphics::encode::{decode_nalar_png, encode_png};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HBITMAP, HDC, HGDIOBJ, ReleaseDC,
    SRCCOPY, SelectObject,
};
use windows::Win32::UI::Accessibility::IUIAutomationElement;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowThreadProcessId, IsWindowVisible,
};

const MAX_CAPTURE_BYTES: usize = 67_108_864;
const MAX_CAPTURE_DIMENSION: u32 = 4_096;

pub struct CapturedCanvas {
    image: RasterImage,
    png: Vec<u8>,
    pixel_sha256: String,
    png_sha256: String,
    unique_colors: usize,
    hwnd: usize,
    process_id: u32,
}

impl CapturedCanvas {
    pub fn pixel_sha256(&self) -> &str {
        &self.pixel_sha256
    }

    pub fn png_sha256(&self) -> &str {
        &self.png_sha256
    }

    pub fn png_bytes(&self) -> &[u8] {
        &self.png
    }

    pub fn is_nonblank(&self) -> bool {
        self.unique_colors > 1
    }

    pub fn metadata(&self, state: &str, filename: &str) -> Value {
        json!({
            "file": filename,
            "state": state,
            "source": "canvas HWND window DC -> compatible bitmap -> GetDIBits",
            "hwnd": self.hwnd,
            "process_id": self.process_id,
            "width": self.image.width(),
            "height": self.image.height(),
            "pixel_format": "BGRA top-down GDI BI_RGB converted to opaque RGBA top-down",
            "alpha": "opaque value synthesized during conversion; GDI BI_RGB alpha was not verified",
            "nonblank": self.is_nonblank(),
            "unique_rgba_colors": self.unique_colors,
            "pixel_sha256": self.pixel_sha256,
            "png_sha256": self.png_sha256,
            "png_bytes": self.png.len(),
            "png_decode_roundtrip_verified": true,
        })
    }
}

struct WindowDC {
    hwnd: HWND,
    dc: HDC,
}

impl WindowDC {
    #[allow(unsafe_code)]
    fn new(hwnd: HWND) -> Result<Self, String> {
        // SAFETY: hwnd was returned by UIA and validated against the expected child PID and bounds.
        let dc = unsafe { GetDC(Some(hwnd)) };
        if dc.0.is_null() {
            return Err(format!(
                "GetDC returned null for canvas HWND {}",
                hwnd.0 as usize
            ));
        }
        Ok(Self { hwnd, dc })
    }
}

#[allow(unsafe_code)]
impl Drop for WindowDC {
    fn drop(&mut self) {
        // SAFETY: this guard owns the DC returned by GetDC for this HWND and releases it once.
        let _ = unsafe { ReleaseDC(Some(self.hwnd), self.dc) };
    }
}

struct MemoryDC(HDC);

impl MemoryDC {
    #[allow(unsafe_code)]
    fn new(window: HDC) -> Result<Self, String> {
        // SAFETY: window is a live DC owned by WindowDC for the duration of this capture.
        let dc = unsafe { CreateCompatibleDC(Some(window)) };
        if dc.0.is_null() {
            return Err("CreateCompatibleDC returned null for canvas capture".to_owned());
        }
        Ok(Self(dc))
    }
}

#[allow(unsafe_code)]
impl Drop for MemoryDC {
    fn drop(&mut self) {
        // SAFETY: this guard owns the compatible DC and deletes it after its selection is restored.
        let _ = unsafe { DeleteDC(self.0) };
    }
}

struct Bitmap(HBITMAP);

impl Bitmap {
    #[allow(unsafe_code)]
    fn new(window: HDC, width: i32, height: i32) -> Result<Self, String> {
        // SAFETY: window is live and dimensions were positively validated and fit i32.
        let bitmap = unsafe { CreateCompatibleBitmap(window, width, height) };
        if bitmap.0.is_null() {
            return Err(format!(
                "CreateCompatibleBitmap({width}x{height}) returned null"
            ));
        }
        Ok(Self(bitmap))
    }
}

#[allow(unsafe_code)]
impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: selection is restored before this guard drops, including error paths.
        let _ = unsafe { DeleteObject(HGDIOBJ(self.0.0)) };
    }
}

struct Selection {
    dc: HDC,
    previous: HGDIOBJ,
    active: bool,
}

impl Selection {
    #[allow(unsafe_code)]
    fn new(dc: HDC, bitmap: &Bitmap) -> Result<Self, String> {
        // SAFETY: dc is live and bitmap is a valid compatible bitmap not selected elsewhere.
        let previous = unsafe { SelectObject(dc, HGDIOBJ(bitmap.0.0)) };
        if invalid_selection(previous) {
            return Err("SelectObject(canvas bitmap) failed".to_owned());
        }
        Ok(Self {
            dc,
            previous,
            active: true,
        })
    }

    #[allow(unsafe_code)]
    fn restore(mut self) -> Result<(), String> {
        // SAFETY: this restores the exact previous object returned by SelectObject above.
        let restored = unsafe { SelectObject(self.dc, self.previous) };
        self.active = false;
        if invalid_selection(restored) {
            return Err("SelectObject(restore canvas bitmap) failed".to_owned());
        }
        Ok(())
    }
}

#[allow(unsafe_code)]
impl Drop for Selection {
    fn drop(&mut self) {
        if self.active {
            // SAFETY: best-effort restoration during unwinding/error cleanup; the bitmap guard
            // runs afterwards. Explicit capture paths call restore and check its result first.
            let _ = unsafe { SelectObject(self.dc, self.previous) };
            self.active = false;
        }
    }
}

fn invalid_selection(handle: HGDIOBJ) -> bool {
    handle.0.is_null() || handle.0 as isize == -1
}

#[allow(unsafe_code)]
pub fn capture_canvas(
    element: &IUIAutomationElement,
    expected_process_id: u32,
    expected_width: u32,
    expected_height: u32,
) -> Result<CapturedCanvas, String> {
    // SAFETY: element is a live UIA interface on the driver's COM thread.
    let hwnd = unsafe { element.CurrentNativeWindowHandle() }
        .map_err(|error| format!("canvas CurrentNativeWindowHandle failed: {error}"))?;
    if hwnd.0.is_null() {
        return Err("canvas UIA returned a null HWND".to_owned());
    }
    let mut process_id = 0;
    // SAFETY: process_id is writable and hwnd is the canvas handle reported by UIA.
    if unsafe { GetWindowThreadProcessId(hwnd, Some(&mut process_id)) } == 0 {
        return Err("GetWindowThreadProcessId failed for capture canvas".to_owned());
    }
    if process_id != expected_process_id {
        return Err(format!(
            "capture canvas HWND {} belongs to PID {process_id}, not {expected_process_id}",
            hwnd.0 as usize
        ));
    }
    // SAFETY: IsWindowVisible only borrows the validated HWND value.
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return Err("capture canvas HWND is not visible".to_owned());
    }
    let mut client = RECT::default();
    // SAFETY: client is a valid writable RECT and hwnd was validated above.
    unsafe { GetClientRect(hwnd, &mut client) }
        .map_err(|error| format!("capture GetClientRect failed: {error}"))?;
    let width = u32::try_from(client.right - client.left)
        .map_err(|_| "capture canvas width is not positive u32".to_owned())?;
    let height = u32::try_from(client.bottom - client.top)
        .map_err(|_| "capture canvas height is not positive u32".to_owned())?;
    if width != expected_width || height != expected_height {
        return Err(format!(
            "capture canvas HWND dimensions {width}x{height} differ from UIA bounds {expected_width}x{expected_height}"
        ));
    }
    if width > MAX_CAPTURE_DIMENSION || height > MAX_CAPTURE_DIMENSION {
        return Err(format!(
            "capture dimensions {width}x{height} exceed the raster budget"
        ));
    }
    let width_i32 = i32::try_from(width).map_err(|_| "capture width exceeds i32".to_owned())?;
    let height_i32 = i32::try_from(height).map_err(|_| "capture height exceeds i32".to_owned())?;
    let buffer_len = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "capture buffer length overflow".to_owned())?;
    if buffer_len > MAX_CAPTURE_BYTES {
        return Err(format!(
            "capture buffer {buffer_len} exceeds {MAX_CAPTURE_BYTES} bytes"
        ));
    }

    let window = WindowDC::new(hwnd)?;
    let memory = MemoryDC::new(window.dc)?;
    let bitmap = Bitmap::new(window.dc, width_i32, height_i32)?;
    let selection = Selection::new(memory.0, &bitmap)?;
    // SAFETY: both DCs and the selected compatible bitmap are live; all dimensions match.
    unsafe {
        BitBlt(
            memory.0,
            0,
            0,
            width_i32,
            height_i32,
            Some(window.dc),
            0,
            0,
            SRCCOPY,
        )
    }
    .map_err(|error| format!("canvas capture BitBlt failed: {error}"))?;
    selection.restore()?;

    let mut bgra = vec![0_u8; buffer_len];
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>())
                .map_err(|_| "BITMAPINFOHEADER size exceeds u32".to_owned())?,
            biWidth: width_i32,
            biHeight: -height_i32,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            biSizeImage: u32::try_from(buffer_len)
                .map_err(|_| "capture buffer length exceeds u32".to_owned())?,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: the bitmap is no longer selected, bgra is writable for buffer_len bytes, info is a
    // valid mutable BITMAPINFO, and window.dc remains live. Negative height requests top-down rows.
    let copied = unsafe {
        GetDIBits(
            window.dc,
            bitmap.0,
            0,
            height,
            Some(bgra.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        )
    };
    let copied = u32::try_from(copied)
        .map_err(|_| format!("GetDIBits returned negative line count {copied}"))?;
    if copied != height {
        return Err(format!(
            "GetDIBits copied {copied} lines, expected {height}"
        ));
    }

    let mut rgba = Vec::with_capacity(buffer_len);
    for pixel in bgra.as_chunks::<4>().0 {
        rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
    }
    let image = RasterImage::new(width, height, rgba)
        .ok_or_else(|| "captured pixels fail RasterImage validation".to_owned())?;
    let png = encode_png(&image).map_err(|error| format!("encode canvas PNG: {error}"))?;
    let decoded = decode_nalar_png(&png).map_err(|error| format!("decode canvas PNG: {error}"))?;
    if decoded != image {
        return Err("canvas PNG decode roundtrip changed pixels".to_owned());
    }
    let unique_colors = image
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
        .collect::<BTreeSet<_>>()
        .len();
    Ok(CapturedCanvas {
        pixel_sha256: sha256_hex(image.pixels()),
        png_sha256: sha256_hex(&png),
        image,
        png,
        unique_colors,
        hwnd: hwnd.0 as usize,
        process_id,
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
