//! Pinned third-party checkers: `typos` and `rumdl` (Rust) and `actionlint` (Go). Missing crates
//! are installed with `cargo install --locked` (verified against crates.io); `go run` verifies
//! modules against the Go checksum database.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

use super::{Checked, problem};
use crate::report::Finding;

struct Crate {
    package: &'static str,
    binary: &'static str,
    version: &'static str,
}

const TYPOS: Crate = Crate {
    package: "typos-cli",
    binary: "typos",
    version: "1.53.0",
};
const RUMDL: Crate = Crate {
    package: "rumdl",
    binary: "rumdl",
    version: "0.4.3",
};
const ACTIONLINT: &str = "github.com/rhysd/actionlint/cmd/actionlint@v1.7.12";

/// Spelling of code and configuration. Documents are mostly Indonesian, which the English
/// dictionary of `typos` would report word by word.
pub fn typos(root: &Path, files: &[&str]) -> Result<Checked, String> {
    install(root, &TYPOS)?;
    let mut command = Command::new(TYPOS.binary);
    let output = run(root, command.args(["--format", "json"]).args(files))?;
    // 2 means that typos were found.
    if !matches!(output.status.code(), Some(0 | 2)) {
        return Err(failure(TYPOS.binary, &output));
    }
    Ok(scoped(parse_typos(&String::from_utf8_lossy(
        &output.stdout,
    ))))
}

/// Markdown structure, relative links and anchors, configured by `.rumdl.toml`.
pub fn rumdl(root: &Path) -> Result<Checked, String> {
    install(root, &RUMDL)?;
    let mut command = Command::new(RUMDL.binary);
    command.args(["check", "--no-cache", "--output-format", "json", "."]);
    let output = run(root, &mut command)?;
    // 1 means findings.
    if !matches!(output.status.code(), Some(0 | 1)) {
        return Err(failure(RUMDL.binary, &output));
    }
    let findings = parse_rumdl(&String::from_utf8_lossy(&output.stdout))
        .map_err(|error| format!("{error}; {}", failure(RUMDL.binary, &output)))?;
    Ok(scoped(findings))
}

/// Workflow syntax and expressions beyond `lint-workflows`.
pub fn actionlint(root: &Path) -> Result<Checked, String> {
    let mut command = Command::new("go");
    command.args(["run", ACTIONLINT, "-format", "{{json .}}"]);
    let output = run(root, &mut command)?;
    let findings = String::from_utf8_lossy(&output.stdout);
    if findings.trim().is_empty() && output.status.success() {
        return Ok(Checked::default());
    }
    let findings = parse_actionlint(&findings)
        .map_err(|error| format!("{error}; {}", failure("actionlint", &output)))?;
    if findings.is_empty() && !output.status.success() {
        return Err(failure("actionlint", &output));
    }
    Ok(scoped(findings))
}

fn scoped(findings: Vec<Finding>) -> Checked {
    Checked {
        strict: Vec::new(),
        scoped: findings,
    }
}

/// Installs the pinned version unless it is already on the path.
fn install(root: &Path, tool: &Crate) -> Result<(), String> {
    let installed = Command::new(tool.binary)
        .arg("--version")
        .output()
        .is_ok_and(|output| {
            let text = String::from_utf8_lossy(&output.stdout);
            text.split_whitespace().next_back() == Some(tool.version)
        });
    if installed {
        return Ok(());
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut command = Command::new(cargo);
    command
        .args(["install", "--locked", "--force", "--version", tool.version])
        .arg(tool.package)
        // Build time matters more than the speed of a linter: their fat LTO takes minutes.
        .env("CARGO_PROFILE_RELEASE_LTO", "off")
        .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "16")
        // Warnings in the tool's dependencies are not ours to fail on.
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS");
    let output = run(root, &mut command)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(failure("cargo install", &output))
    }
}

fn run(root: &Path, command: &mut Command) -> Result<Output, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    command
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))
}

/// The exit status and the last lines of standard error.
fn failure(tool: &str, output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = stderr.lines().collect();
    let tail = lines[lines.len().saturating_sub(10)..].join(" | ");
    format!("{tool} failed ({}): {tail}", output.status)
}

fn relative(path: &str) -> &str {
    path.strip_prefix("./").unwrap_or(path)
}

/// One JSON object per line.
fn parse_typos(stdout: &str) -> Vec<Finding> {
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|entry| entry["type"] == "typo")
        .map(|entry| {
            let corrections: Vec<&str> = entry["corrections"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let message = format!(
                "`{}` should be `{}`",
                entry["typo"].as_str().unwrap_or("?"),
                corrections.join("` or `")
            );
            let path = entry["path"].as_str().map(relative);
            problem("typos", path, entry["line_num"].as_u64(), message)
        })
        .collect()
}

fn parse_rumdl(stdout: &str) -> Result<Vec<Finding>, String> {
    let entries: Vec<Value> = serde_json::from_str(stdout)
        .map_err(|error| format!("unreadable rumdl output: {error}"))?;
    Ok(entries
        .iter()
        .map(|entry| {
            let rule = entry["rule"].as_str().unwrap_or("markdown");
            let path = entry["file"].as_str().map(relative);
            let message = entry["message"].as_str().unwrap_or_default().to_string();
            problem(rule, path, entry["line"].as_u64(), message)
        })
        .collect())
}

/// An array, or `null` when there is nothing to report.
fn parse_actionlint(stdout: &str) -> Result<Vec<Finding>, String> {
    let entries: Option<Vec<Value>> = serde_json::from_str(stdout.trim())
        .map_err(|error| format!("unreadable actionlint output: {error}"))?;
    Ok(entries
        .unwrap_or_default()
        .iter()
        .map(|entry| {
            let kind = entry["kind"].as_str().unwrap_or("actionlint");
            let path = entry["filepath"].as_str().map(relative);
            let message = entry["message"].as_str().unwrap_or_default().to_string();
            problem(kind, path, entry["line"].as_u64(), message)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(findings: &[Finding]) -> Vec<String> {
        findings.iter().map(Finding::compact).collect()
    }

    #[test]
    fn reads_typos_output() {
        let stdout = concat!(
            r#"{"type":"typo","path":"./a.rs","line_num":1,"byte_offset":3,"#,
            r#""typo":"bad","corrections":["good"]}"#,
        );
        assert_eq!(
            summary(&parse_typos(stdout)),
            ["error[typos] a.rs:1 `bad` should be `good`"]
        );
    }

    #[test]
    fn reads_rumdl_and_actionlint_output() {
        let rumdl = r#"[{"file":"t.md","line":3,"column":5,"rule":"MD057","message":"gone"}]"#;
        let findings = parse_rumdl(rumdl).expect("rumdl output");
        assert_eq!(summary(&findings), ["error[MD057] t.md:3 gone"]);
        let actionlint = r#"[{"message":"bad","filepath":".github/a.yml","line":2,"column":1,
            "kind":"syntax-check"}]"#;
        let findings = parse_actionlint(actionlint).expect("actionlint output");
        assert_eq!(
            summary(&findings),
            ["error[syntax-check] .github/a.yml:2 bad"]
        );
        assert!(parse_actionlint("null").expect("no findings").is_empty());
    }
}
