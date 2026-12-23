//! `purity src`: every tracked file is Rust, declarative configuration, documentation or a
//! permitted asset (A.14.2).

use std::path::Path;

use yaml_rust2::{Yaml, YamlLoader};

use super::Check;
use crate::git::Repo;
use crate::workflows;

const ICON_DIR: &str = "app/app-designsystem/assets/icons/";
/// The vendored icon subset stays within 1 MB (C.1).
const MAX_ICON_TOTAL: usize = 1024 * 1024;
/// Images are small assets.
const MAX_IMAGE: usize = 512 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Rust,
    Config,
    Document,
    Yaml,
    Image,
    Font,
}

/// The allow list of A.14.2; anything else is forbidden.
fn classify(path: &str) -> Option<Kind> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    if name.starts_with("LICENSE") && matches!(extension, None | Some("md" | "txt")) {
        return Some(Kind::Document);
    }
    if matches!(
        name,
        ".editorconfig" | ".gitignore" | ".gitattributes" | "Cargo.lock"
    ) {
        return Some(Kind::Config);
    }
    match extension? {
        "rs" => Some(Kind::Rust),
        "toml" | "json" => Some(Kind::Config),
        "md" => Some(Kind::Document),
        "yml" | "yaml" => Some(Kind::Yaml),
        "png" | "svg" => Some(Kind::Image),
        "ttf" | "otf" => Some(Kind::Font),
        _ => None,
    }
}

pub fn check(root: &Path) -> Result<Check, String> {
    let listing = Repo { root }.run(&["ls-files", "-z"])?;
    let mut check = Check::default();
    let (mut files, mut rust_lines, mut icon_bytes) = (0, 0, 0);
    let mut configuration = Vec::new();
    for path in listing.split('\0').filter(|path| !path.is_empty()) {
        files += 1;
        let Some(kind) = classify(path) else {
            let message = format!("`{path}` is not an allowed file type (A.14.2)");
            check.problem(Some(path), message);
            continue;
        };
        let content = std::fs::read(root.join(path))
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        for problem in inspect(path, kind, &content) {
            check.problem(Some(path), format!("`{path}`: {problem}"));
        }
        match kind {
            Kind::Rust => rust_lines += content.iter().filter(|&&byte| byte == b'\n').count(),
            Kind::Config | Kind::Yaml => configuration.push(format!("- `{path}`")),
            _ => {}
        }
        if path.starts_with(ICON_DIR) {
            icon_bytes += content.len();
        }
    }
    if icon_bytes > MAX_ICON_TOTAL {
        let message = format!("`{ICON_DIR}` holds {icon_bytes} bytes, more than 1 MB");
        check.problem(None, message);
    }
    check.notes.push(format!(
        "purity src: {files} tracked files, {rust_lines} lines of Rust"
    ));
    check.details.push(String::new());
    check.details.push("Configuration files:".to_string());
    check.details.extend(configuration);
    Ok(check)
}

fn inspect(path: &str, kind: Kind, content: &[u8]) -> Vec<String> {
    let mut problems = Vec::new();
    match kind {
        Kind::Font => {}
        Kind::Image => {
            if content.len() > MAX_IMAGE {
                problems.push("is not a small asset (over 512 KiB)".to_string());
            }
            let text = String::from_utf8_lossy(content).to_ascii_lowercase();
            if path.ends_with(".svg") && text.contains("<script") {
                problems.push("holds a script".to_string());
            }
        }
        Kind::Rust | Kind::Config | Kind::Document | Kind::Yaml => {
            if content.contains(&0) {
                problems.push("is a binary file".to_string());
            } else if content.starts_with(b"#!/") {
                problems.push("is a script (shebang line)".to_string());
            } else if kind == Kind::Yaml {
                if path.starts_with(".github/") {
                    yaml_problems(&String::from_utf8_lossy(content), &mut problems);
                } else {
                    problems.push("is YAML outside `.github/`".to_string());
                }
            }
        }
    }
    problems
}

fn yaml_problems(text: &str, problems: &mut Vec<String>) {
    match YamlLoader::load_from_str(text) {
        Ok(documents) => {
            for document in &documents {
                inline_scripts(document, problems);
            }
        }
        Err(error) => problems.push(format!("is invalid YAML: {error}")),
    }
}

/// Workflows and actions may only call `cargo xtask`; `script:` inputs run JavaScript.
fn inline_scripts(node: &Yaml, problems: &mut Vec<String>) {
    match node {
        Yaml::Hash(map) => {
            for (key, value) in map {
                match (key.as_str(), value.as_str()) {
                    (Some("run"), Some(run)) if !workflows::is_xtask_call(run) => {
                        problems
                            .push("has a `run:` that is not one `cargo xtask` call".to_string());
                    }
                    (Some("script"), Some(_)) => {
                        problems.push("has an inline `script:`".to_string());
                    }
                    _ => inline_scripts(value, problems),
                }
            }
        }
        Yaml::Array(items) => {
            for item in items {
                inline_scripts(item, problems);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_files() {
        for path in [
            "platform/xtask/src/main.rs",
            "Cargo.lock",
            "rust-toolchain.toml",
            ".gitattributes",
            "LICENSE",
            "third_party/LICENSE-MIT",
            "docs/README.md",
            "app/app-designsystem/assets/icons/add.svg",
        ] {
            assert!(classify(path).is_some(), "{path}");
        }
        for path in [
            "tools/build.ps1",
            "x.py",
            "Makefile",
            "CMakeLists.txt",
            "LICENSE.ps1",
            "a.dll",
            "app/manifest.xml",
            "run",
        ] {
            assert!(classify(path).is_none(), "{path}");
        }
    }

    #[test]
    fn rejects_scripts_hidden_in_allowed_files() {
        let problems = |path: &str, content: &[u8]| {
            let kind = classify(path).expect("allowed type");
            inspect(path, kind, content)
        };
        assert_eq!(problems("a.rs", b"#![no_std]\n"), Vec::<String>::new());
        assert!(!problems("a.md", b"#!/bin/sh\n").is_empty());
        assert!(!problems("a.json", b"{\0}").is_empty());
        assert!(!problems("a.svg", b"<svg><SCRIPT/></svg>").is_empty());
        assert!(!problems("config/a.yml", b"a: 1\n").is_empty());
        let workflow = b"jobs: {a: {steps: [{run: cargo xtask ci fast}]}}\n";
        assert_eq!(problems(".github/w.yml", workflow), Vec::<String>::new());
        let shell = b"jobs: {a: {steps: [{run: echo hi}, {with: {script: 'x()'}}]}}\n";
        assert_eq!(problems(".github/w.yml", shell).len(), 2);
    }
}
