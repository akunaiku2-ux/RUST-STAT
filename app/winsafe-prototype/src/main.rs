use std::process::ExitCode;

#[cfg(not(target_os = "windows"))]
use winsafe_prototype::host::UnavailableHost as PlatformHost;
#[cfg(target_os = "windows")]
use winsafe_prototype::native::WinsafeHost as PlatformHost;
use winsafe_prototype::host::run_with_host;
use winsafe_prototype::model::{Counter, view_text};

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
