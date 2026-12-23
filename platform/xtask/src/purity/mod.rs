//! `cargo xtask purity`: the product is written in Rust only (master prompt A.14).

mod deps;
mod exe;
mod pkg;
mod src;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use crate::report::{self, Finding, Level, Step};
use crate::{ci, github};

const USAGE: &str = "usage: cargo xtask purity src|deps|exe <file>|pkg <dir|zip>|all [--exe <file>] [--pkg <dir|zip>]";

/// Result of one purity check.
#[derive(Default)]
pub struct Check {
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    /// Markdown lines of this check's section in `PURITY-REPORT.md`.
    pub details: Vec<String>,
}

impl Check {
    pub fn problem(&mut self, path: Option<&str>, message: String) {
        self.findings.push(Finding {
            level: Level::Error,
            tool: "purity",
            code: None,
            message,
            file: path.map(String::from),
            line: None,
        });
    }
}

/// Runs one check; an error that stops it fails the step.
fn step(name: &'static str, run: impl FnOnce() -> Result<Check, String>) -> (Step, Vec<String>) {
    let start = Instant::now();
    let check = run().unwrap_or_else(|error| {
        let mut check = Check::default();
        check.problem(None, error);
        check
    });
    let step = Step {
        name,
        command: format!("cargo xtask {name}"),
        success: check.findings.is_empty(),
        duration: start.elapsed(),
        findings: check.findings,
        notes: check.notes,
        tail: Vec::new(),
    };
    (step, check.details)
}

pub fn src_step(root: &Path) -> Step {
    step("purity src", || src::check(root)).0
}

pub fn deps_step(root: &Path) -> Step {
    step("purity deps", || deps::check(root)).0
}

pub fn run(root: &Path, args: &[&str]) -> Result<ExitCode, String> {
    let single = match args {
        ["src"] => src_step(root),
        ["deps"] => deps_step(root),
        ["exe", file] => {
            let file = PathBuf::from(file);
            step("purity exe", || exe::check(&file, exe::SYSTEM_DLLS)).0
        }
        ["pkg", path] => {
            let path = PathBuf::from(path);
            step("purity pkg", || pkg::check(&path)).0
        }
        ["all", options @ ..] => return all(root, options),
        _ => return Err(USAGE.to_string()),
    };
    Ok(report::publish("purity", &[single]))
}

/// Every check, summarised in `target/PURITY-REPORT.md`.
fn all(root: &Path, options: &[&str]) -> Result<ExitCode, String> {
    let (mut exe_file, mut package) = (None, None);
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match (*option, options.next()) {
            ("--exe", Some(value)) => exe_file = Some(PathBuf::from(value)),
            ("--pkg", Some(value)) => package = Some(PathBuf::from(value)),
            _ => return Err(USAGE.to_string()),
        }
    }
    let mut results = vec![
        step("purity src", || src::check(root)),
        step("purity deps", || deps::check(root)),
    ];
    if let Some(file) = &exe_file {
        results.push(step("purity exe", || exe::check(file, exe::SYSTEM_DLLS)));
    }
    if let Some(path) = &package {
        results.push(step("purity pkg", || pkg::check(path)));
    }
    let mut lines = vec!["# PURITY-REPORT".to_string(), String::new()];
    lines.push("| Check | Result |".to_string());
    lines.push("|---|---|".to_string());
    for (step, _) in &results {
        let result = if step.success { "passed" } else { "FAILED" };
        lines.push(format!("| `{}` | {result} |", step.command));
    }
    if exe_file.is_none() {
        lines.push("| `purity exe` | not checked: no binary given |".to_string());
    }
    if package.is_none() {
        lines.push("| `purity pkg` | not checked: no package given |".to_string());
    }
    for (step, details) in &results {
        lines.push(String::new());
        lines.push(format!("## {}", step.name));
        lines.push(String::new());
        lines.extend(step.notes.iter().cloned());
        lines.extend(details.iter().cloned());
        lines.extend(step.findings.iter().map(|f| format!("- {}", f.compact())));
    }
    write_report(&lines.join("\n"))?;
    let steps: Vec<Step> = results.into_iter().map(|(step, _)| step).collect();
    Ok(report::publish("purity", &steps))
}

fn write_report(report: &str) -> Result<(), String> {
    let dir = ci::workspace_root().join("target");
    let path = dir.join("PURITY-REPORT.md");
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, report))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    println!("{report}");
    github::append_summary(&format!("{report}\n"));
    Ok(())
}
