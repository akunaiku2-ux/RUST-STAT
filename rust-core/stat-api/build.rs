//! Embeds the method registry of `contracts/v1`, with its additions when they exist.

use std::path::Path;
use std::{env, fs};

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let out = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let contracts = Path::new(&manifest).join("../../contracts/v1");
    println!("cargo::rerun-if-changed={}", contracts.display());
    let registry = fs::read_to_string(contracts.join("method-registry.json"))
        .expect("contracts/v1/method-registry.json");
    let additions = contracts.join("method-registry-additions.json");
    let additions = if additions.exists() {
        fs::read_to_string(additions).expect("readable additions")
    } else {
        r#"{"methods": []}"#.to_string()
    };
    fs::write(Path::new(&out).join("registry.json"), registry).expect("writable OUT_DIR");
    fs::write(Path::new(&out).join("additions.json"), additions).expect("writable OUT_DIR");
}
