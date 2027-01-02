//! Winsafe adapter. No Win32 call is made by the reducer or the application entry point.

use std::sync::{Arc, Mutex, PoisonError};

use winsafe::{gui, prelude::*};

use crate::host::{HostError, HostServices};
use crate::model::{Counter, Intent, reduce, view_text};

const LABEL_ID: u16 = 1_001;
const INCREMENT_ID: u16 = 1_002;
const DECREMENT_ID: u16 = 1_003;
const RESET_ID: u16 = 1_004;

#[cfg(test)]
static SMOKE_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
#[cfg(test)]
static SMOKE_RESULT: Mutex<Option<Result<(), String>>> = Mutex::new(None);

pub struct WinsafeHost;

impl WinsafeHost {
    fn bind_button(
        button: &gui::Button,
        state: Arc<Mutex<Counter>>,
        label: gui::Label,
        intent: Intent,
    ) {
        button.on().bn_clicked(move || {
            let text = {
                let mut counter = state.lock().unwrap_or_else(PoisonError::into_inner);
                reduce(&mut counter, intent);
                view_text(&counter)
            };
            label.hwnd().SetWindowText(&text)?;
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
            size: gui::dpi(420, 260),
            ..Default::default()
        });
        let label = gui::Label::new(
            &window,
            gui::LabelOpts {
                text: &initial_text,
                position: gui::dpi(20, 20),
                size: gui::dpi(380, 40),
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

        for (button, intent) in [
            (&increment, Intent::Increment),
            (&decrement, Intent::Decrement),
            (&reset, Intent::Reset),
        ] {
            Self::bind_button(button, Arc::clone(&state), label.clone(), intent);
        }

        #[cfg(test)]
        if SMOKE_ENABLED.load(std::sync::atomic::Ordering::SeqCst) {
            install_native_smoke(&window, &increment, &label);
        }

        window
            .run_main(None)
            .map_err(|error| HostError::new(error.to_string()))?;
        let final_counter = state.lock().unwrap_or_else(PoisonError::into_inner).clone();
        Ok(final_counter)
    }
}

#[cfg(test)]
fn install_native_smoke(window: &gui::WindowMain, button: &gui::Button, label: &gui::Label) {
    let smoke_window = window.clone();
    let smoke_button = button.clone();
    let smoke_label = label.clone();
    window.on().wm_create(move |_| {
        let window = smoke_window.clone();
        let button = smoke_button.clone();
        let label = smoke_label.clone();
        std::thread::spawn(move || {
            let result = native_smoke_body(&button, &label);
            *SMOKE_RESULT.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
            window.close();
        });
        Ok(0)
    });
}

#[cfg(test)]
fn native_smoke_body(button: &gui::Button, label: &gui::Label) -> Result<(), String> {
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(10);
    while !button.hwnd().IsWindowVisible() || !label.hwnd().IsWindowVisible() {
        if Instant::now() >= deadline {
            return Err("native controls did not become visible within 10 seconds".to_owned());
        }
        std::thread::sleep(Duration::from_millis(25));
    }

    // A real Win32 button message, not a UIA Invoke call or physical pointer input.
    button.trigger_click();
    let mut last_status = "label text is unavailable".to_owned();
    loop {
        match label.hwnd().GetWindowText() {
            Ok(text) if text == "Count: 1" => return Ok(()),
            Ok(text) => last_status = format!("unexpected label text: {text:?}"),
            Err(error) => last_status = format!("GetWindowText failed: {error}"),
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "label did not reflect the native button message within 10 seconds: {last_status}"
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
        smoke_result.expect("native button message updates the label");
        assert_eq!(view_text(&final_counter), "Count: 1");
    }
}
