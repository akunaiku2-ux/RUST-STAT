use std::error::Error;
use std::ffi::OsString;
use std::io::{Error as IoError, ErrorKind};
use std::path::PathBuf;

use app_designsystem::gallery::write_gallery;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let output = match arguments.as_slice() {
        [] => PathBuf::from("target/a044-gallery"),
        [flag, path] if flag == "--output" => PathBuf::from(path),
        _ => {
            return Err(IoError::new(
                ErrorKind::InvalidInput,
                "usage: icon-gallery [--output <target-directory>]",
            )
            .into());
        }
    };
    let report = write_gallery(&output)?;
    println!(
        "A-044 gallery: {} files, {} renders at {}",
        report.files,
        report.renders,
        output.display()
    );
    Ok(())
}
