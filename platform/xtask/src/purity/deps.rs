//! `purity deps`: the Cargo graph of the Windows targets compiles Rust only (A.14.3).

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use super::Check;

const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];
/// Build helpers that run a C, C++ or assembly toolchain or bind C headers.
const BUILD_TOOLS: [&str; 10] = [
    "autocxx-build",
    "autotools",
    "bindgen",
    "cc",
    "cmake",
    "cxx-build",
    "gcc",
    "meson",
    "nasm-rs",
    "pkg-config",
];
/// Extensions of C, C++ and assembly sources (compared in lower case).
const NATIVE_SOURCES: [&str; 8] = ["asm", "c", "cc", "cpp", "cxx", "h", "hpp", "s"];
/// Extensions of prebuilt native code.
const PREBUILT: [&str; 7] = ["a", "dll", "exe", "lib", "o", "obj", "so"];
/// Programs that a build script must not start.
const TOOLCHAINS: [&str; 14] = [
    "ar", "cc", "cl", "cl.exe", "clang", "clang++", "cmake", "g++", "gcc", "make", "ml64.exe",
    "nasm", "ninja", "yasm",
];
/// Crates whose `links` key ADR PLATFORM-0006 allows while their build script links nothing.
const LINKS_ALLOWED: [&str; 1] = ["rayon-core"];
/// Build-script instructions that link native code.
const LINK_INSTRUCTIONS: [&str; 3] = ["rustc-link-arg", "rustc-link-lib", "rustc-link-search"];
/// Microsoft's Rust bindings are the one exception: their import libraries name system DLLs.
const WINDOWS_RS: &str = "https://github.com/microsoft/windows-rs";

#[derive(Debug)]
struct Package {
    name: String,
    version: String,
    links: Option<String>,
    repository: Option<String>,
    root: PathBuf,
    build_script: Option<PathBuf>,
    member: bool,
}

pub fn check(root: &Path) -> Result<Check, String> {
    let mut packages = BTreeMap::new();
    for target in TARGETS {
        collect(&cargo_metadata(root, target)?, &mut packages)?;
    }
    let mut check = Check::default();
    check
        .details
        .push("| Crate | Version | Result |".to_string());
    check.details.push("|---|---|---|".to_string());
    for package in packages.values() {
        let problems = inspect(package)?;
        let Package { name, version, .. } = package;
        let result = if problems.is_empty() {
            "Rust only".to_string()
        } else {
            problems.join("; ")
        };
        let row = format!("| {name} | {version} | {result} |");
        check.details.push(row);
        for problem in problems {
            check.problem(None, format!("{name} {version}: {problem}"));
        }
    }
    check.notes.push(format!(
        "purity deps: {} packages for {}",
        packages.len(),
        TARGETS.join(" and ")
    ));
    Ok(check)
}

fn cargo_metadata(root: &Path, target: &str) -> Result<Value, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let output = Command::new(cargo)
        .args([
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--all-features",
        ])
        .args(["--filter-platform", target])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo metadata: {}", stderr.trim()));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cargo metadata: {error}"))
}

/// Adds the packages of the resolved graph, which `--filter-platform` limits to one target.
fn collect(metadata: &Value, packages: &mut BTreeMap<String, Package>) -> Result<(), String> {
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let members: HashSet<String> = list(&metadata["workspace_members"])
        .iter()
        .filter_map(|id| id.as_str().map(String::from))
        .collect();
    let all: HashMap<String, Value> = list(&metadata["packages"])
        .into_iter()
        .filter_map(|p| Some((p["id"].as_str()?.to_string(), p)))
        .collect();
    let nodes = metadata["resolve"]["nodes"]
        .as_array()
        .ok_or("cargo metadata: no dependency graph")?;
    for node in nodes {
        let id = node["id"]
            .as_str()
            .ok_or("cargo metadata: node without id")?;
        if let Entry::Vacant(slot) = packages.entry(id.to_string()) {
            let value = all
                .get(id)
                .ok_or_else(|| format!("cargo metadata: unknown package {id}"))?;
            let package = Package::read(value, members.contains(id))
                .ok_or_else(|| format!("cargo metadata: incomplete package {id}"))?;
            slot.insert(package);
        }
    }
    Ok(())
}

impl Package {
    fn read(value: &Value, member: bool) -> Option<Self> {
        let text = |key: &str| value[key].as_str().map(String::from);
        let manifest = PathBuf::from(value["manifest_path"].as_str()?);
        let is_build_script = |target: &&Value| {
            let kinds = target["kind"].as_array();
            kinds.is_some_and(|kinds| kinds.iter().any(|kind| kind == "custom-build"))
        };
        let build_script = value["targets"]
            .as_array()
            .and_then(|targets| targets.iter().find(is_build_script))
            .and_then(|target| target["src_path"].as_str())
            .map(PathBuf::from);
        Some(Self {
            name: text("name")?,
            version: text("version")?,
            links: text("links"),
            repository: text("repository"),
            root: manifest.parent()?.to_path_buf(),
            build_script,
            member,
        })
    }

    fn is_windows_binding(&self) -> bool {
        let name = self.name.as_str();
        let windows =
            name == "windows" || name.starts_with("windows-") || name.starts_with("windows_");
        windows
            && self
                .repository
                .as_deref()
                .is_some_and(|url| url.starts_with(WINDOWS_RS))
    }
}

fn inspect(package: &Package) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let name = package.name.as_str();
    if BUILD_TOOLS.contains(&name) {
        problems.push("builds native code (C/C++ toolchain helper)".to_string());
    }
    let binding = package.is_windows_binding();
    let allowed_links = package.links.is_some() && LINKS_ALLOWED.contains(&name);
    if let Some(links) = &package.links
        && !binding
        && !allowed_links
    {
        problems.push(format!(
            "declares `links = \"{links}\"`, which needs an ADR"
        ));
    }
    // Workspace sources are covered by `purity src`.
    if !package.member {
        let mut files = Vec::new();
        walk(&package.root, &mut files)?;
        // The Windows bindings ship import libraries that only name system DLLs.
        let checks = [
            (
                &NATIVE_SOURCES[..],
                "ships C, C++ or assembly sources",
                true,
            ),
            (&PREBUILT[..], "ships prebuilt native code", !binding),
        ];
        for (extensions, what, applies) in checks {
            let found: Vec<String> = files
                .iter()
                .filter(|file| applies && has_extension(file, extensions))
                .map(|file| relative(&package.root, file))
                .collect();
            if !found.is_empty() {
                let examples = found.iter().take(3).cloned().collect::<Vec<_>>();
                problems.push(format!("{what} ({})", examples.join(", ")));
            }
        }
    }
    if let Some(script) = &package.build_script {
        let source = std::fs::read_to_string(script)
            .map_err(|error| format!("cannot read {}: {error}", script.display()))?;
        for tool in TOOLCHAINS {
            if starts_program(&source, tool) {
                problems.push(format!("build script starts `{tool}`"));
            }
        }
        for instruction in LINK_INSTRUCTIONS {
            if allowed_links && source.contains(instruction) {
                let problem = format!("build script emits `{instruction}`, which links code");
                problems.push(problem);
            }
        }
    }
    Ok(problems)
}

/// True when the source names `program` in `Command::new` or reads a compiler variable.
fn starts_program(source: &str, program: &str) -> bool {
    let variable = program.to_ascii_uppercase();
    source.contains(&format!("Command::new(\"{program}\")"))
        || (program == "cc" || program == "ar")
            && (source.contains(&format!("var(\"{variable}\")"))
                || source.contains(&format!("var_os(\"{variable}\")")))
}

fn has_extension(file: &Path, extensions: &[&str]) -> bool {
    file.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extensions.contains(&extension.to_ascii_lowercase().as_str()))
}

fn relative(root: &Path, file: &Path) -> String {
    let path = file.strip_prefix(root).unwrap_or(file);
    path.display().to_string().replace('\\', "/")
}

fn walk(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            walk(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn metadata(packages: Value) -> Value {
        let ids: Vec<Value> = packages
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| json!({"id": p["id"]}))
            .collect();
        json!({"workspace_members": [], "packages": packages, "resolve": {"nodes": ids}})
    }

    fn scratch(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let id = std::process::id();
        let root = std::env::temp_dir().join(format!("xtask-deps-{name}-{id}"));
        let _ = std::fs::remove_dir_all(&root);
        for (path, content) in files {
            let file = root.join(path);
            std::fs::create_dir_all(file.parent().expect("parent")).expect("dirs");
            std::fs::write(file, content).expect("write");
        }
        root
    }

    /// Problems of one package; `scratch_name` keeps parallel tests apart.
    fn problems_in(
        scratch_name: &str,
        name: &str,
        extra: Value,
        files: &[(&str, &str)],
    ) -> Vec<String> {
        let root = scratch(scratch_name, files);
        let mut package = json!({
            "id": name, "name": name, "version": "1.0.0",
            "manifest_path": root.join("Cargo.toml"),
            "targets": [{"kind": ["custom-build"], "src_path": root.join("build.rs")}],
        });
        for (key, value) in extra.as_object().expect("object") {
            package[key] = value.clone();
        }
        let mut packages = BTreeMap::new();
        collect(&metadata(json!([package])), &mut packages).expect("metadata");
        let found = inspect(&packages[name]).expect("inspect");
        let _ = std::fs::remove_dir_all(&root);
        found
    }

    fn problems(name: &str, extra: Value, files: &[(&str, &str)]) -> Vec<String> {
        problems_in(name, name, extra, files)
    }

    #[test]
    fn accepts_a_rust_crate_whose_build_script_runs_rustc() {
        let script = "fn main() { Command::new(rustc).arg(\"--version\"); }";
        let found = problems(
            "pure",
            json!({}),
            &[("build.rs", script), ("src/lib.rs", "")],
        );
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn rejects_native_code_tools_and_links() {
        let script = "fn main() { Command::new(\"nasm\"); let cc = std::env::var(\"CC\"); }";
        let files = [
            ("build.rs", script),
            ("c/x.c", ""),
            ("a.S", ""),
            ("lib/y.lib", ""),
        ];
        let found = problems("native", json!({"links": "z"}), &files).join("\n");
        for expected in [
            "links = \"z\"",
            "C, C++ or assembly",
            "prebuilt",
            "starts `nasm`",
            "starts `cc`",
        ] {
            assert!(found.contains(expected), "{expected}: {found}");
        }
        let tool = problems("cc", json!({}), &[("build.rs", "fn main() {}")]);
        assert_eq!(tool.len(), 1, "{tool:?}");
    }

    #[test]
    fn allows_the_listed_links_key_without_link_instructions() {
        let links = json!({"links": "rayon-core"});
        let script = "fn main() { println!(\"cargo:rerun-if-changed=build.rs\"); }";
        let found = problems_in(
            "rayon",
            "rayon-core",
            links.clone(),
            &[("build.rs", script)],
        );
        assert_eq!(found, Vec::<String>::new());
        let script = "fn main() { println!(\"cargo:rustc-link-lib=z\"); }";
        let found = problems_in("linking", "rayon-core", links, &[("build.rs", script)]);
        assert_eq!(found.len(), 1, "{found:?}");
    }

    #[test]
    fn allows_import_libraries_of_the_windows_bindings_only() {
        let files = [("build.rs", ""), ("lib/windows.lib", "")];
        let official = json!({"repository": WINDOWS_RS, "links": "windows"});
        assert_eq!(
            problems("windows_x86_64_msvc", official, &files),
            Vec::<String>::new()
        );
        let copy = json!({"repository": "https://example.com/windows-rs"});
        assert!(!problems("windows_x86_64_msvc", copy, &files).is_empty());
    }
}
