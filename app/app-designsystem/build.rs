use std::error::Error;
use std::path::PathBuf;

use nalar_identity::{BrandTokens, MarkGeometry, MarkPalette, write_ico};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../nalar-identity/src");
    println!("cargo:rerun-if-changed=../nalar-graphics/src");
    let output = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let ico = output.join("nalar.ico");
    let geometry = MarkGeometry::new()?;
    write_ico(&ico, &geometry, MarkPalette::brand(BrandTokens::LIGHT))?;
    println!("cargo:rustc-env=NALAR_ICO_PATH={}", ico.display());
    Ok(())
}
