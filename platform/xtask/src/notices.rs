//! Generate fail-closed third-party notices for the exact normal/build graph of `nalar-windows`.
//!
//! `cargo-about` is a pinned runner tool, not a dependency of Nalar.exe. Its structured JSON is
//! checked against an independent `cargo metadata` traversal before Rust renders plain text and
//! appends the reviewed Fluent/Inter asset notices.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Instant;

use serde_json::Value;

use crate::ci;
use crate::portable::validate_notices;
use crate::report::{self, Finding, Level, Step};

const TOOL_VERSION: &str = "0.9.3";
const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];
const MANIFEST: &str = "platform/nalar-windows/Cargo.toml";
const ASSETS: &str = "app/app-designsystem/THIRD_PARTY_LICENSES.md";
const USAGE: &str = "usage: cargo xtask notices --target <windows-triple> [--output <file>]";

type Package = (String, String);
type CrateDetails = (String, String, String);

#[derive(Debug)]
struct Options {
    target: String,
    output: PathBuf,
}

impl Options {
    fn parse(args: &[&str], root: &Path) -> Result<Self, String> {
        let mut target = None;
        let mut output = None;
        let mut arguments = args.iter();
        while let Some(argument) = arguments.next() {
            let value = arguments
                .next()
                .ok_or_else(|| format!("{argument} needs a value"))?;
            match *argument {
                "--target" => target = Some((*value).to_string()),
                "--output" => output = Some(PathBuf::from(value)),
                _ => {
                    return Err(format!(
                        "unknown `cargo xtask notices` argument: {argument}"
                    ));
                }
            }
        }
        let target = target.ok_or_else(|| USAGE.to_string())?;
        if !TARGETS.contains(&target.as_str()) {
            return Err(format!(
                "unsupported target {target}; expected one of {}",
                TARGETS.join(", ")
            ));
        }
        Ok(Self {
            output: output.unwrap_or_else(|| {
                root.join("target/dist")
                    .join(&target)
                    .join("THIRD_PARTY_LICENSES.txt")
            }),
            target,
        })
    }
}

pub fn run(args: &[&str]) -> Result<std::process::ExitCode, String> {
    let root = ci::workspace_root();
    let options = Options::parse(args, &root)?;
    let started = Instant::now();
    let result = generate(&root, &options);
    let (success, findings, notes, tail) = match result {
        Ok(notes) => (true, Vec::new(), notes, Vec::new()),
        Err(message) => (
            false,
            vec![Finding {
                level: Level::Error,
                tool: "notices",
                code: None,
                message: message.clone(),
                file: None,
                line: None,
            }],
            Vec::new(),
            vec![message],
        ),
    };
    let step = Step {
        name: "third-party notices",
        command: format!("cargo xtask notices --target {}", options.target),
        success,
        duration: started.elapsed(),
        findings,
        notes,
        tail,
    };
    Ok(report::publish("notices", &[step]))
}

fn generate(root: &Path, options: &Options) -> Result<Vec<String>, String> {
    let tool = ensure_tool(root)?;
    let work = root.join("target/notices").join(&options.target);
    std::fs::create_dir_all(&work)
        .map_err(|error| format!("cannot create {}: {error}", work.display()))?;
    let config = work.join("about.toml");
    let json_path = work.join("licenses.json");
    std::fs::write(&config, about_config(&options.target))
        .map_err(|error| format!("cannot write {}: {error}", config.display()))?;
    let manifest = root.join(MANIFEST);
    let output = Command::new(&tool)
        .arg("about")
        .arg("generate")
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--config")
        .arg(&config)
        .arg("--locked")
        .arg("--fail")
        .arg("--target")
        .arg(&options.target)
        .arg("--format")
        .arg("json")
        .arg("--output-file")
        .arg(&json_path)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo-about: {error}"))?;
    if !output.status.success() {
        return Err(command_failure("cargo-about generate", &output));
    }
    let value: Value = serde_json::from_slice(
        &std::fs::read(&json_path)
            .map_err(|error| format!("cannot read {}: {error}", json_path.display()))?,
    )
    .map_err(|error| format!("cargo-about produced invalid JSON: {error}"))?;
    let metadata = cargo_metadata(root, &options.target)?;
    let metadata_path = work.join("metadata.json");
    std::fs::write(
        &metadata_path,
        serde_json::to_vec_pretty(&metadata).map_err(|error| error.to_string())?,
    )
    .map_err(|error| format!("cannot write {}: {error}", metadata_path.display()))?;
    let metadata_expected = expected_packages(&metadata)?;
    let tree = cargo_tree(root, &options.target, &work)?;
    let tree_path = work.join("tree.txt");
    let expected = tree_packages(&metadata, &tree)?;
    let metadata_only: Vec<Package> = metadata_expected.difference(&expected).cloned().collect();
    let actual = actual_packages(&value)?;
    if let Err(error) = compare_packages(&expected, &actual) {
        return Err(format!(
            "{error}\n{}\nmetadata-only packages (workspace feature unification): {metadata_only:?}",
            graph_details(&metadata, &expected, &actual)
        ));
    }
    let assets = std::fs::read_to_string(root.join(ASSETS))
        .map_err(|error| format!("cannot read {ASSETS}: {error}"))?;
    let rendered = render(&value, &expected, &options.target, &assets)?;
    validate_notices(&rendered.text)?;
    if let Some(parent) = options.output.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            format!(
                "cannot create notice directory {}: {error}",
                parent.display()
            )
        })?;
    }
    std::fs::write(&options.output, rendered.text.as_bytes())
        .map_err(|error| format!("cannot write {}: {error}", options.output.display()))?;
    Ok(vec![
        format!(
            "cargo-about {TOOL_VERSION}: {} packages and {} license texts for {}",
            rendered.packages, rendered.licenses, options.target
        ),
        "independent cargo tree traversal: exact nalar-windows normal/build package set; dev edges excluded".to_string(),
        format!(
            "notices: {} ({} bytes), including reviewed Fluent/Inter assets",
            options.output.display(),
            rendered.text.len()
        ),
        format!(
            "graph evidence: {}, {}, and {}",
            json_path.display(),
            metadata_path.display(),
            tree_path.display()
        ),
    ])
}

fn ensure_tool(root: &Path) -> Result<PathBuf, String> {
    let install = root
        .join("target/tools")
        .join(format!("cargo-about-{TOOL_VERSION}"));
    let binary = install
        .join("bin")
        .join(format!("cargo-about{}", std::env::consts::EXE_SUFFIX));
    let current = Command::new(&binary)
        .arg("--version")
        .output()
        .is_ok_and(|output| {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout)
                    .split_whitespace()
                    .next_back()
                    == Some(TOOL_VERSION)
        });
    if current {
        return Ok(binary);
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args([
            "install",
            "--locked",
            "--force",
            "--features",
            "cli",
            "--version",
            TOOL_VERSION,
        ])
        .arg("--root")
        .arg(&install)
        .arg("cargo-about")
        .current_dir(root)
        .env("CARGO_PROFILE_RELEASE_LTO", "off")
        .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "16")
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .output()
        .map_err(|error| format!("cannot install cargo-about {TOOL_VERSION}: {error}"))?;
    if !output.status.success() {
        return Err(command_failure("cargo install cargo-about", &output));
    }
    // cargo-about 0.9 gates its binary behind `cli`; without that feature cargo install can
    // succeed without installing anything. Verify the exact pinned executable before returning it.
    let installed = Command::new(&binary)
        .arg("--version")
        .output()
        .map_err(|error| format!("cannot run installed {}: {error}", binary.display()))?;
    let version = String::from_utf8_lossy(&installed.stdout);
    if !installed.status.success() || version.split_whitespace().next_back() != Some(TOOL_VERSION) {
        return Err(format!(
            "installed cargo-about failed version verification at {}: status={}; stdout={:?}; stderr={:?}",
            binary.display(),
            installed.status,
            version,
            String::from_utf8_lossy(&installed.stderr)
        ));
    }
    Ok(binary)
}

fn about_config(target: &str) -> String {
    format!(
        r#"accepted = [
  "Apache-2.0", "MIT", "BSD-3-Clause", "BSD-2-Clause", "BSD-1-Clause", "0BSD",
  "ISC", "Zlib", "Unicode-3.0", "Unicode-DFS-2016", "MPL-2.0", "CC0-1.0",
]
targets = ["{target}"]
ignore-build-dependencies = false
ignore-dev-dependencies = true
ignore-transitive-dependencies = false
private = {{ ignore = false }}
"#
    )
}

fn cargo_metadata(root: &Path, target: &str) -> Result<Value, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args(["metadata", "--locked", "--format-version", "1"])
        .arg("--manifest-path")
        .arg(root.join(MANIFEST))
        .arg("--filter-platform")
        .arg(target)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(command_failure("cargo metadata", &output));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("invalid cargo metadata: {error}"))
}

fn expected_packages(metadata: &Value) -> Result<BTreeSet<Package>, String> {
    let packages: HashMap<&str, &Value> = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata has no packages")?
        .iter()
        .filter_map(|package| Some((package["id"].as_str()?, package)))
        .collect();
    let root = packages
        .values()
        .find(|package| {
            package["name"].as_str() == Some("nalar-windows")
                && package["manifest_path"]
                    .as_str()
                    .is_some_and(|path| path.replace('\\', "/").ends_with(MANIFEST))
        })
        .ok_or("cargo metadata has no nalar-windows root package")?;
    let root_id = root["id"].as_str().ok_or("root package has no id")?;
    let nodes: HashMap<&str, &Value> = metadata["resolve"]["nodes"]
        .as_array()
        .ok_or("cargo metadata has no resolve nodes")?
        .iter()
        .filter_map(|node| Some((node["id"].as_str()?, node)))
        .collect();
    let mut visited = HashSet::new();
    let mut stack = vec![root_id];
    while let Some(id) = stack.pop() {
        if !visited.insert(id) {
            continue;
        }
        let node = nodes
            .get(id)
            .ok_or_else(|| format!("missing resolve node {id}"))?;
        for dependency in node["deps"]
            .as_array()
            .ok_or_else(|| format!("resolve node {id} has no deps list"))?
        {
            let kinds = dependency["dep_kinds"]
                .as_array()
                .ok_or_else(|| format!("dependency of {id} has no dep_kinds"))?;
            let included = kinds
                .iter()
                .any(|kind| kind["kind"].is_null() || kind["kind"].as_str() == Some("build"));
            if included {
                let package = dependency["pkg"]
                    .as_str()
                    .ok_or_else(|| format!("dependency of {id} has no package id"))?;
                stack.push(package);
            }
        }
    }
    visited
        .into_iter()
        .map(|id| {
            let package = packages
                .get(id)
                .ok_or_else(|| format!("unknown package {id}"))?;
            Ok((
                package["name"]
                    .as_str()
                    .ok_or("package has no name")?
                    .to_string(),
                package["version"]
                    .as_str()
                    .ok_or("package has no version")?
                    .to_string(),
            ))
        })
        .collect()
}

fn cargo_tree(root: &Path, target: &str, work: &Path) -> Result<String, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args([
            "tree",
            "--locked",
            "-p",
            "nalar-windows",
            "-e",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{p}",
            "--target",
        ])
        .arg(target)
        .arg("--manifest-path")
        .arg(root.join(MANIFEST))
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo tree: {error}"))?;
    if !output.status.success() {
        return Err(command_failure("cargo tree", &output));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("cargo tree output is not UTF-8: {error}"))?;
    std::fs::write(work.join("tree.txt"), text.as_bytes())
        .map_err(|error| format!("cannot write cargo tree evidence: {error}"))?;
    Ok(text)
}

fn tree_packages(metadata: &Value, tree: &str) -> Result<BTreeSet<Package>, String> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata has no packages")?;
    let mut result = BTreeSet::new();
    let lines: Vec<&str> = tree
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    if lines.is_empty() {
        return Err("cargo tree produced no package rows".to_string());
    }
    for line in lines {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 2 || fields[1].strip_prefix('v').is_none() {
            return Err(format!("unrecognized cargo tree row: {line}"));
        }
        let name = fields[0];
        let version = &fields[1][1..];
        let matches: Vec<Package> = packages
            .iter()
            .filter(|package| {
                package["name"].as_str() == Some(name)
                    && package["version"].as_str() == Some(version)
            })
            .filter_map(|package| package_pair(package).ok())
            .collect();
        let mut unique = BTreeSet::new();
        unique.extend(matches);
        if unique.len() != 1 {
            return Err(format!(
                "ambiguous or unknown cargo tree package: {name} {version}"
            ));
        }
        result.extend(unique);
    }
    if !result.iter().any(|package| package.0 == "nalar-windows") {
        return Err("cargo tree does not contain nalar-windows root".to_string());
    }
    Ok(result)
}

struct Rendered {
    text: String,
    packages: usize,
    licenses: usize,
}

fn actual_packages(value: &Value) -> Result<BTreeSet<Package>, String> {
    value["crates"]
        .as_array()
        .ok_or("cargo-about JSON has no crates array")?
        .iter()
        .map(|entry| package_pair(&entry["package"]))
        .collect()
}

fn render(
    value: &Value,
    expected: &BTreeSet<Package>,
    target: &str,
    assets: &str,
) -> Result<Rendered, String> {
    let crates = value["crates"]
        .as_array()
        .ok_or("cargo-about JSON has no crates array")?;
    let actual = actual_packages(value)?;
    for entry in crates {
        let package = &entry["package"];
        let pair = package_pair(package)?;
        let license = entry["license"].as_str().unwrap_or_default();
        if matches!(license, "" | "Unknown" | "Ignore") || license.starts_with("LicenseRef-") {
            return Err(format!(
                "{} {} has unresolved license `{license}`",
                pair.0, pair.1
            ));
        }
    }
    compare_packages(expected, &actual)?;

    let mut licenses: BTreeMap<(String, String, String), BTreeSet<CrateDetails>> = BTreeMap::new();
    let mut covered = BTreeSet::new();
    for license in value["licenses"]
        .as_array()
        .ok_or("cargo-about JSON has no licenses array")?
    {
        let id = required_text(license, "id")?;
        let name = required_text(license, "name")?;
        let text = required_text(license, "text")?;
        if text.trim().len() < 20 {
            return Err(format!("license {id} has empty or placeholder text"));
        }
        let users = license["used_by"]
            .as_array()
            .ok_or_else(|| format!("license {id} has no used_by array"))?;
        if users.is_empty() {
            return Err(format!("license {id} has no crates"));
        }
        for user in users {
            let package = &user["crate"];
            let pair = package_pair(package)?;
            covered.insert(pair.clone());
            let repository = package["repository"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            licenses
                .entry((id.clone(), name.clone(), text.clone()))
                .or_default()
                .insert((pair.0, pair.1, repository));
        }
    }
    compare_packages(&actual, &covered)?;

    let mut text = format!(
        "NALAR THIRD-PARTY NOTICES\n=======================\n\n\
         Generator: cargo-about {TOOL_VERSION} with --locked --fail\n\
         Target: {target}\n\
         Scope: the normal and build dependency graph of nalar-windows; dev edges are excluded.\n\
         Reviewed Fluent and Inter asset notices follow the dependency licenses.\n\
         This package notice does not claim completion of the repository-wide P-014 audit.\n\n\
         DEPENDENCY LICENSES\n===================\n"
    );
    for ((id, name, license_text), users) in &licenses {
        text.push_str(&format!(
            "\n{}\n{} ({id})\n{}\n",
            "=".repeat(72),
            name,
            "-".repeat(72)
        ));
        text.push_str("Crates:\n");
        for (name, version, repository) in users {
            text.push_str(&format!("- {name} {version}"));
            if !repository.is_empty() {
                text.push_str(&format!(" — {repository}"));
            }
            text.push('\n');
        }
        text.push_str(&format!("\n{}\n", license_text.trim()));
    }
    text.push_str("\n\nBUNDLED ASSET NOTICES\n=====================\n\n");
    text.push_str(asset_sections(assets)?);
    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(Rendered {
        text,
        packages: actual.len(),
        licenses: licenses.len(),
    })
}

fn package_pair(package: &Value) -> Result<Package, String> {
    Ok((
        required_text(package, "name")?,
        required_text(package, "version")?,
    ))
}

fn required_text(value: &Value, key: &str) -> Result<String, String> {
    let text = value[key]
        .as_str()
        .ok_or_else(|| format!("cargo-about JSON lacks string `{key}`"))?;
    if text.trim().is_empty() {
        return Err(format!("cargo-about JSON has empty `{key}`"));
    }
    Ok(text.to_string())
}

fn compare_packages(
    expected: &BTreeSet<Package>,
    actual: &BTreeSet<Package>,
) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    let missing = expected.difference(actual).collect::<Vec<_>>();
    let unexpected = actual.difference(expected).collect::<Vec<_>>();
    Err(format!(
        "dependency notice graph differs from cargo metadata; missing={missing:?}; unexpected={unexpected:?}"
    ))
}

/// Explains a graph mismatch without dumping the full metadata into a GitHub annotation. Features
/// and incoming edges are the relevant evidence when workspace feature unification differs from
/// the package-selected cargo-about graph.
fn graph_details(
    metadata: &Value,
    expected: &BTreeSet<Package>,
    actual: &BTreeSet<Package>,
) -> String {
    let packages: Vec<&Value> = metadata["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    let nodes: Vec<&Value> = metadata["resolve"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    let mut lines = vec!["graph details (metadata node features and incoming edges):".to_string()];
    for pair in expected.difference(actual).take(6) {
        lines.push(format!("missing {} {}:", pair.0, pair.1));
        for package in packages.iter().filter(|package| {
            package["name"].as_str() == Some(pair.0.as_str())
                && package["version"].as_str() == Some(pair.1.as_str())
        }) {
            let Some(id) = package["id"].as_str() else {
                continue;
            };
            if let Some(node) = nodes.iter().find(|node| node["id"].as_str() == Some(id)) {
                lines.push(format!("  id={id} features={}", node["features"]));
            }
            let mut relevant = Vec::new();
            let mut outside = Vec::new();
            for parent in &nodes {
                let Some(parent_id) = parent["id"].as_str() else {
                    continue;
                };
                let Some(parent_package) = packages
                    .iter()
                    .find(|package| package["id"].as_str() == Some(parent_id))
                else {
                    continue;
                };
                let Ok(parent_pair) = package_pair(parent_package) else {
                    continue;
                };
                for dependency in parent["deps"].as_array().into_iter().flatten() {
                    if dependency["pkg"].as_str() != Some(id) {
                        continue;
                    }
                    let line = format!(
                        "  <- {} {} kinds={} parent_features={}",
                        parent_pair.0, parent_pair.1, dependency["dep_kinds"], parent["features"]
                    );
                    if expected.contains(&parent_pair) {
                        relevant.push(line);
                    } else {
                        outside.push(line);
                    }
                }
            }
            lines.extend(relevant.into_iter().take(8));
            lines.extend(outside.into_iter().take(8));
        }
    }
    for pair in actual.difference(expected).take(6) {
        lines.push(format!("unexpected {} {}", pair.0, pair.1));
    }
    let details = lines.join("\n");
    if details.len() > 12_000 {
        let mut boundary = 12_000;
        while !details.is_char_boundary(boundary) {
            boundary -= 1;
        }
        format!("{}\n... diagnostic truncated ...", &details[..boundary])
    } else {
        details
    }
}

fn asset_sections(assets: &str) -> Result<&str, String> {
    let start = assets
        .find("## Fluent System Icons")
        .ok_or("reviewed asset notices lack Fluent System Icons")?;
    let sections = &assets[start..];
    for required in [
        "## Inter wordmark outlines",
        "acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331",
        "353b61b9f4430d5f420d56605a6e7993e0941470",
        "SIL OPEN FONT LICENSE Version 1.1",
    ] {
        if !sections.contains(required) {
            return Err(format!("reviewed asset notices lack `{required}`"));
        }
    }
    Ok(sections)
}

fn command_failure(program: &str, output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stderr.lines().chain(stdout.lines()).collect();
    let tail = lines[lines.len().saturating_sub(16)..].join(" | ");
    format!("{program} failed ({}): {tail}", output.status)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn metadata_traversal_includes_normal_and_build_but_not_dev() {
        let metadata = json!({
            "packages": [
                {"id":"root", "name":"nalar-windows", "version":"0.1.0", "manifest_path":"/repo/platform/nalar-windows/Cargo.toml"},
                {"id":"normal", "name":"normal", "version":"1"},
                {"id":"build", "name":"build", "version":"1"},
                {"id":"dev", "name":"dev", "version":"1"}
            ],
            "resolve": {"nodes": [
                {"id":"root", "dependencies":["normal", "build", "dev"], "deps":[
                    {"pkg":"normal", "dep_kinds":[{"kind":null}]},
                    {"pkg":"build", "dep_kinds":[{"kind":"build"}]},
                    {"pkg":"dev", "dep_kinds":[{"kind":"dev"}]}
                ]},
                {"id":"normal", "dependencies":[], "deps":[]},
                {"id":"build", "dependencies":[], "deps":[]},
                {"id":"dev", "dependencies":[], "deps":[]}
            ]}
        });
        let packages = expected_packages(&metadata).expect("graph");
        assert!(packages.contains(&("normal".to_string(), "1".to_string())));
        assert!(packages.contains(&("build".to_string(), "1".to_string())));
        assert!(!packages.contains(&("dev".to_string(), "1".to_string())));
        let details = graph_details(&metadata, &packages, &BTreeSet::new());
        assert!(details.contains("missing normal 1"));
        assert!(details.contains("kinds="));
    }

    #[test]
    fn tree_parser_deduplicates_and_rejects_malformed_rows() {
        let metadata = json!({"packages":[
            {"name":"nalar-windows", "version":"0.1.0"},
            {"name":"demo", "version":"1.2.3"}
        ]});
        let tree = "nalar-windows v0.1.0\ndemo v1.2.3\ndemo v1.2.3 (*)\n";
        let packages = tree_packages(&metadata, tree).expect("valid tree");
        assert_eq!(packages.len(), 2);
        assert!(tree_packages(&metadata, "").is_err());
        assert!(tree_packages(&metadata, "not-a-package-row\n").is_err());
        assert!(tree_packages(&metadata, "unknown v1.0.0\n").is_err());
    }

    #[test]
    fn rendering_covers_the_graph_and_appends_real_asset_licenses() {
        let package =
            json!({"name":"demo", "version":"1.2.3", "repository":"https://example.invalid/demo"});
        let value = json!({
            "crates":[{"package":package.clone(), "license":"MIT"}],
            "licenses":[{
                "id":"MIT", "name":"MIT License", "text":"MIT License\n\nPermission is hereby granted, free of charge.",
                "used_by":[{"crate":package}]
            }]
        });
        let expected = BTreeSet::from([("demo".to_string(), "1.2.3".to_string())]);
        let assets = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .join(ASSETS),
        )
        .expect("asset notices");
        let rendered = render(&value, &expected, TARGETS[0], &assets).expect("render");
        assert!(rendered.text.contains("demo 1.2.3"));
        assert!(rendered.text.contains("Fluent System Icons"));
        assert!(rendered.text.contains("Inter wordmark outlines"));
        assert!(!rendered.text.contains("/home/runner"));
        validate_notices(&rendered.text).expect("complete notices");
    }

    #[test]
    fn rendering_rejects_missing_or_unknown_license_coverage() {
        let package = json!({"name":"demo", "version":"1"});
        let value = json!({
            "crates":[{"package":package, "license":"Unknown"}],
            "licenses":[]
        });
        let expected = BTreeSet::from([("demo".to_string(), "1".to_string())]);
        assert!(render(&value, &expected, TARGETS[0], "## Fluent System Icons").is_err());
    }
}
