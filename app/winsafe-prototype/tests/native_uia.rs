#![cfg(target_os = "windows")]

//! Exercises the real Winsafe prototype executable through an external UIA client.

#[path = "support/hosted_desktop.rs"]
mod hosted_desktop;
#[path = "support/native_capture.rs"]
mod native_capture;
#[path = "support/native_uia_driver.rs"]
mod native_uia_driver;

#[test]
fn real_binary_verifies_native_uia() -> Result<(), String> {
    match native_uia_driver::verify_real_binary() {
        Ok(_) => Ok(()),
        Err(error) => {
            eprintln!("A009_WINSAFE_UIA_ERROR {error}");
            Err(error)
        }
    }
}
