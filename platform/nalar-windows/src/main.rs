//! Nalar's thin Windows entry point; the Win32 host lives in `windows-services` (D.7).

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match windows_services::hello::run_from_env() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Nalar: {error}");
            ExitCode::FAILURE
        }
    }
}
