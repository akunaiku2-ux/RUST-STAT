mod host;
mod model;

#[cfg(target_os = "windows")]
mod native;

use std::process::ExitCode;

#[cfg(target_os = "windows")]
use native::WinsafeHost as PlatformHost;

#[cfg(not(target_os = "windows"))]
use host::UnavailableHost as PlatformHost;

use host::run_with_host;
use model::{Counter, view_text};

fn main() -> ExitCode {
    match run_with_host(&mut PlatformHost, Counter::default()) {
        Ok(counter) => {
            println!("{}", view_text(&counter));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}", error.message());
            ExitCode::FAILURE
        }
    }
}
