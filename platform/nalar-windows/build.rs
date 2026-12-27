//! Generates every Nalar.exe resource from Rust and passes one temporary `.res` to MSVC link.exe.

mod manifest;
mod res;
mod version;

use std::error::Error;
use std::path::Path;

use nalar_identity::{BrandTokens, MarkGeometry, MarkPalette, generate_ico};
use res::{LANGUAGE_NEUTRAL, MOVEABLE, PURE, RT_MANIFEST, RT_VERSION, ResourceFile};

const EXPECTED_RESOURCES: usize = 12; // Nine icons, one group, one version, one manifest.

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=manifest.rs");
    println!("cargo:rerun-if-changed=res.rs");
    println!("cargo:rerun-if-changed=version.rs");
    println!("cargo:rerun-if-changed=../../app/nalar-identity/src");
    println!("cargo:rerun-if-changed=../../app/nalar-graphics/src");
    if std::env::var("CARGO_CFG_TARGET_OS")? != "windows" {
        return Ok(());
    }
    if std::env::var("CARGO_CFG_TARGET_ENV")? != "msvc" {
        return Err("Nalar resources currently require a Windows MSVC target".into());
    }

    manifest::validate()?;
    let package_version = std::env::var("CARGO_PKG_VERSION")?;
    let version_data = version::encode(&package_version)?;
    let geometry = MarkGeometry::new()?;
    let ico = generate_ico(&geometry, MarkPalette::brand(BrandTokens::LIGHT))?;

    let mut resources = ResourceFile::new();
    let icon_count = resources.add_icon(&ico, LANGUAGE_NEUTRAL)?;
    if icon_count != nalar_identity::ICO_SIZES.len() {
        return Err(format!(
            "expected {} icons, got {icon_count}",
            nalar_identity::ICO_SIZES.len()
        )
        .into());
    }
    resources.push(
        RT_VERSION,
        1,
        LANGUAGE_NEUTRAL,
        MOVEABLE | PURE,
        &version_data,
    )?;
    resources.push(
        RT_MANIFEST,
        1,
        LANGUAGE_NEUTRAL,
        MOVEABLE | PURE,
        manifest::TEXT.as_bytes(),
    )?;
    if resources.entries().len() != EXPECTED_RESOURCES {
        return Err(format!(
            "expected {EXPECTED_RESOURCES} resources, got {}",
            resources.entries().len()
        )
        .into());
    }

    let output = std::env::var_os("OUT_DIR").ok_or("Cargo does not set OUT_DIR")?;
    let path = Path::new(&output).join("nalar.res");
    write_if_changed(&path, &resources.to_res()?)?;
    println!("cargo:rustc-link-arg-bin=nalar={}", path.display());
    Ok(())
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if std::fs::read(path).is_ok_and(|current| current.as_slice() == bytes) {
        return Ok(());
    }
    std::fs::write(path, bytes)
}
