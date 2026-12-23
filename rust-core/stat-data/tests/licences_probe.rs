//! Temporary, task C-001: prints the licences of the dependency graph for ADR CORE-0001.

use std::collections::BTreeMap;
use std::process::Command;

#[test]
fn print_licences() {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--all-features",
        ])
        .args(["--filter-platform", "x86_64-pc-windows-msvc"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata");
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).expect("json");
    let mut licences: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let used: std::collections::HashSet<&str> = metadata["resolve"]["nodes"]
        .as_array()
        .expect("nodes")
        .iter()
        .filter_map(|node| node["id"].as_str())
        .collect();
    for package in metadata["packages"].as_array().expect("packages") {
        if !used.contains(package["id"].as_str().unwrap_or_default()) {
            continue;
        }
        let licence = package["license"].as_str().unwrap_or("none");
        let name = package["name"].as_str().unwrap_or("?");
        let version = package["version"].as_str().unwrap_or("?");
        licences
            .entry(licence.to_string())
            .or_default()
            .push(format!("{name}@{version}"));
    }
    for (licence, packages) in licences {
        println!("LICENCE [{licence}] {}", packages.join(" "));
    }
}
