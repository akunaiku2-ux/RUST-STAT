//! Winsafe adapter. No Win32 call is made by the reducer, renderer, or application entry point.

use std::sync::{Arc, Mutex, PoisonError};

use nalar_graphics::RasterImage;
use winsafe::{BITMAPINFO, POINT, SIZE, co, gui, prelude::*};

use crate::host::{HostError, HostServices};
use crate::model::{Counter, Intent, reduce, view_text};
use crate::render::render_counter_chart;

const LABEL_ID: u16 = 1_001;
const INCREMENT_ID: u16 = 1_002;
const DECREMENT_ID: u16 = 1_003;
const RESET_ID: u16 = 1_004;
const CANVAS_ID: u16 = 1_005;
const CANVAS_NAME: &str = "Counter chart";

#[cfg(test)]
static SMOKE_ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(test)]
static SMOKE_RESULT: Mutex<Option<Result<(), String>>> = Mutex::new(None);
#[cfg(test)]
static PAINT_RESULT: Mutex<Option<Result<(), String>>> = Mutex::new(None);

pub struct WinsafeHost;

impl WinsafeHost {
    fn bind_button(
        button: &gui::Button,
        state: Arc<Mutex<Counter>>,
        label: gui::Label,
        canvas: gui::WindowControl,
        intent: Intent,
    ) {
        button.on().bn_clicked(move || {
            let text = {
                let mut counter = state.lock().unwrap_or_else(PoisonError::into_inner);
                reduce(&mut counter, intent);
                view_text(&counter)
            };
            label.hwnd().SetWindowText(&text)?;
            canvas.hwnd().InvalidateRect(None, true)?;
            Ok(())
        });
    }
}

impl HostServices for WinsafeHost {
    fn run_counter(&mut self, initial: Counter) -> Result<Counter, HostError> {
        let initial_text = view_text(&initial);
        let state = Arc::new(Mutex::new(initial));
        let window = gui::WindowMain::new(gui::WindowMainOpts {
            class_name: "NalarWinsafePrototype",
            title: "Nalar — Winsafe prototype",
            size: gui::dpi(640, 480),
            ..Default::default()
        });
        let label = gui::Label::new(
            &window,
            gui::LabelOpts {
                text: &initial_text,
                position: gui::dpi(20, 20),
                size: gui::dpi(600, 40),
                ctrl_id: LABEL_ID,
                ..Default::default()
            },
        );
        let increment = gui::Button::new(
            &window,
            gui::ButtonOpts {
                text: "Increment",
                position: gui::dpi(20, 80),
                width: gui::dpi_x(110),
                ctrl_id: INCREMENT_ID,
                ..Default::default()
            },
        );
        let decrement = gui::Button::new(
            &window,
            gui::ButtonOpts {
                text: "Decrement",
                position: gui::dpi(155, 80),
                width: gui::dpi_x(110),
                ctrl_id: DECREMENT_ID,
                ..Default::default()
            },
        );
        let reset = gui::Button::new(
            &window,
            gui::ButtonOpts {
                text: "Reset",
                position: gui::dpi(290, 80),
                width: gui::dpi_x(110),
                ctrl_id: RESET_ID,
                ..Default::default()
            },
        );
        let canvas = gui::WindowControl::new(
            &window,
            gui::WindowControlOpts {
                class_name: "NalarWinsafeCounterChart",
                position: gui::dpi(20, 130),
                size: gui::dpi(600, 320),
                ctrl_id: CANVAS_ID,
                style: co::WS::CHILD
                    | co::WS::GROUP
                    | co::WS::VISIBLE
                    | co::WS::CLIPCHILDREN
                    | co::WS::CLIPSIBLINGS,
                ..Default::default()
            },
        );

        let canvas_name = canvas.clone();
        canvas.on().wm_create(move |_| {
            canvas_name.hwnd().SetWindowText(CANVAS_NAME)?;
            Ok(0)
        });
        let paint_canvas = canvas.clone();
        let paint_state = Arc::clone(&state);
        canvas
            .on()
            .wm_paint(move || paint_counter_chart_event(&paint_canvas, &paint_state));

        for (button, intent) in [
            (&increment, Intent::Increment),
            (&decrement, Intent::Decrement),
            (&reset, Intent::Reset),
        ] {
            Self::bind_button(
                button,
                Arc::clone(&state),
                label.clone(),
                canvas.clone(),
                intent,
            );
        }

        #[cfg(test)]
        if SMOKE_ENABLED.load(std::sync::atomic::Ordering::SeqCst) {
            install_native_smoke(&window, &increment, &label, &canvas);
        }

        window
            .run_main(None)
            .map_err(|error| HostError::new(error.to_string()))?;
        let final_counter = state.lock().unwrap_or_else(PoisonError::into_inner).clone();
        Ok(final_counter)
    }
}

fn bgra_bottom_up(image: &RasterImage) -> Vec<u8> {
    let row_bytes = image.width() as usize * 4;
    let mut pixels = Vec::with_capacity(image.pixels().len());
    for row in image.pixels().chunks_exact(row_bytes).rev() {
        for pixel in row.as_chunks::<4>().0 {
            pixels.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    pixels
}

fn paint_counter_chart(
    canvas: &gui::WindowControl,
    state: &Arc<Mutex<Counter>>,
) -> Result<(), String> {
    let client = canvas
        .hwnd()
        .GetClientRect()
        .map_err(|error| format!("canvas GetClientRect failed: {error}"))?;
    let width = u32::try_from(client.right - client.left)
        .map_err(|_| "canvas width is not a positive u32".to_owned())?;
    let height = u32::try_from(client.bottom - client.top)
        .map_err(|_| "canvas height is not a positive u32".to_owned())?;
    let counter = state.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let image = render_counter_chart(&counter, width, height)?;
    let pixels = bgra_bottom_up(&image);
    let width_i32 = i32::try_from(width).map_err(|_| "canvas width exceeds i32".to_owned())?;
    let height_i32 = i32::try_from(height).map_err(|_| "canvas height exceeds i32".to_owned())?;
    let image_bytes =
        u32::try_from(pixels.len()).map_err(|_| "canvas bitmap exceeds u32".to_owned())?;
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biWidth = width_i32;
    info.bmiHeader.biHeight = height_i32;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = co::BI::RGB;
    info.bmiHeader.biSizeImage = image_bytes;

    let paint = canvas
        .hwnd()
        .BeginPaint()
        .map_err(|error| format!("canvas BeginPaint failed: {error}"))?;
    let memory = paint
        .CreateCompatibleDC()
        .map_err(|error| format!("canvas CreateCompatibleDC failed: {error}"))?;
    let bitmap = paint
        .CreateCompatibleBitmap(width_i32, height_i32)
        .map_err(|error| format!("canvas CreateCompatibleBitmap failed: {error}"))?;
    let selection = memory
        .SelectObject(&*bitmap)
        .map_err(|error| format!("canvas SelectObject failed: {error}"))?;
    let copied_lines = memory
        .SetDIBits(&bitmap, 0, height, &pixels, &info, co::DIB::RGB_COLORS)
        .map_err(|error| format!("canvas SetDIBits failed: {error}"))?;
    let lines = u32::try_from(copied_lines)
        .map_err(|_| format!("canvas SetDIBits returned negative line count {copied_lines}"))?;
    if lines != height {
        return Err(format!(
            "canvas SetDIBits copied {lines} lines, expected {height}"
        ));
    }
    paint
        .BitBlt(
            POINT::new(),
            SIZE::with(width_i32, height_i32),
            &memory,
            POINT::new(),
            co::ROP::SRCCOPY,
        )
        .map_err(|error| format!("canvas BitBlt failed: {error}"))?;
    drop(selection);
    Ok(())
}

fn paint_counter_chart_event(
    canvas: &gui::WindowControl,
    state: &Arc<Mutex<Counter>>,
) -> winsafe::AnyResult<()> {
    let result = paint_counter_chart(canvas, state);
    #[cfg(test)]
    {
        *PAINT_RESULT.lock().unwrap_or_else(PoisonError::into_inner) = Some(result.clone());
    }
    result.map_err(|error| {
        Box::new(std::io::Error::other(error)) as Box<dyn std::error::Error + Send + Sync>
    })
}

#[cfg(test)]
fn install_native_smoke(
    window: &gui::WindowMain,
    button: &gui::Button,
    label: &gui::Label,
    canvas: &gui::WindowControl,
) {
    let smoke_window = window.clone();
    let smoke_button = button.clone();
    let smoke_label = label.clone();
    let smoke_canvas = canvas.clone();
    window.on().wm_create(move |_| {
        let window = smoke_window.clone();
        let button = smoke_button.clone();
        let label = smoke_label.clone();
        let canvas = smoke_canvas.clone();
        std::thread::spawn(move || {
            let result = native_smoke_body(&button, &label, &canvas);
            *SMOKE_RESULT.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
            window.close();
        });
        Ok(0)
    });
}

#[cfg(test)]
fn native_smoke_body(
    button: &gui::Button,
    label: &gui::Label,
    canvas: &gui::WindowControl,
) -> Result<(), String> {
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(10);
    while !button.hwnd().IsWindowVisible()
        || !label.hwnd().IsWindowVisible()
        || !canvas.hwnd().IsWindowVisible()
    {
        if Instant::now() >= deadline {
            return Err("native controls did not become visible within 10 seconds".to_owned());
        }
        std::thread::sleep(Duration::from_millis(25));
    }

    // A real Win32 button message, not a UIA Invoke call or physical pointer input.
    button.trigger_click();
    loop {
        let status = match label.hwnd().GetWindowText() {
            Ok(text) if text == "Count: 1" => {
                canvas
                    .hwnd()
                    .UpdateWindow()
                    .map_err(|error| format!("canvas UpdateWindow failed: {error}"))?;
                let paint = PAINT_RESULT
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone()
                    .ok_or_else(|| "canvas paint did not publish a result".to_owned())?;
                return paint;
            }
            Ok(text) => format!("unexpected label text: {text:?}"),
            Err(error) => format!("GetWindowText failed: {error}"),
        };
        if Instant::now() >= deadline {
            return Err(format!(
                "label did not reflect the native button message within 10 seconds: {status}"
            ));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_window_button_message_smoke_not_uia() {
        *SMOKE_RESULT.lock().unwrap_or_else(PoisonError::into_inner) = None;
        *PAINT_RESULT.lock().unwrap_or_else(PoisonError::into_inner) = None;
        SMOKE_ENABLED.store(true, std::sync::atomic::Ordering::SeqCst);
        let mut host = WinsafeHost;
        let result = host.run_counter(Counter::default());
        SMOKE_ENABLED.store(false, std::sync::atomic::Ordering::SeqCst);

        let final_counter = result.expect("native window runs and closes cleanly");
        let smoke_result = SMOKE_RESULT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .expect("native smoke worker publishes its result before close");
        smoke_result.expect("native button message updates the label and CPU canvas");
        assert_eq!(view_text(&final_counter), "Count: 1");
    }

    #[test]
    fn rgba_becomes_bottom_up_bgra_without_changing_alpha() {
        let image = RasterImage::new(
            2,
            2,
            vec![
                1, 2, 3, 4, 5, 6, 7, 8, // top row
                9, 10, 11, 12, 13, 14, 15, 16, // bottom row
            ],
        )
        .expect("valid test image");
        assert_eq!(
            bgra_bottom_up(&image),
            vec![
                11, 10, 9, 12, 15, 14, 13, 16, // bottom row first
                3, 2, 1, 4, 7, 6, 5, 8, // top row second
            ]
        );
    }
}
