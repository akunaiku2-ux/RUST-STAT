//! Winsafe adapter. No Win32 call is made by the reducer or the application entry point.

use std::sync::{Arc, Mutex, PoisonError};

use winsafe::{gui, prelude::*};

use crate::host::{HostError, HostServices};
use crate::model::{Counter, Intent, reduce, view_text};

const LABEL_ID: u16 = 1_001;
const INCREMENT_ID: u16 = 1_002;
const DECREMENT_ID: u16 = 1_003;
const RESET_ID: u16 = 1_004;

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

        window
            .run_main(None)
            .map_err(|error| HostError::new(error.to_string()))?;
        let final_counter = state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        Ok(final_counter)
    }
}
