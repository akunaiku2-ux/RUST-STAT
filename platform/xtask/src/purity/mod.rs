//! `cargo xtask purity`: the product is written in Rust only (master prompt A.14).

mod deps;
pub(crate) mod exe;
mod pkg;
mod src;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use crate::report::{self, Finding, Level, Step};
use crate::{ci, github};

const USAGE: &str = "usage: cargo xtask purity src|deps|exe <file>|pkg <dir|zip>|all [--exe <file>] [--pkg <dir|zip>]";

/// The C runtime linked by the toolchain is not project code, and the report says so (A.14.4).
const TOOLCHAIN_NOTE: &str = "The MSVC C runtime is linked statically (`crt-static`). Like `link.exe` \
    and the Windows SDK it belongs to the toolchain, not to the project code. `purity exe` rejects \
    a binary that imports `vcruntime*` or `msvcp*`.";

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

/// Checks one built Windows executable for callers that assemble a larger lane.
pub fn exe_step(path: &Path) -> Step {
    step("purity exe", || exe::check(path, exe::SYSTEM_DLLS)).0
}

pub fn run(root: &Path, args: &[&str]) -> Result<ExitCode, String> {
    let single = match args {
        ["src"] => src_step(root),
        ["deps"] => deps_step(root),
        ["exe", file] => {
            let file = PathBuf::from(file);
            exe_step(&file)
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
    write_report(&render(&results, exe_file.is_some(), package.is_some()))?;
    let steps: Vec<Step> = results.into_iter().map(|(step, _)| step).collect();
    Ok(report::publish("purity", &steps))
}

/// `PURITY-REPORT.md`: one row per check, then each check's notes, details and findings.
fn render(results: &[(Step, Vec<String>)], exe_checked: bool, pkg_checked: bool) -> String {
    let mut lines = vec!["# PURITY-REPORT".to_string(), String::new()];
    lines.push(TOOLCHAIN_NOTE.to_string());
    lines.push(String::new());
    lines.push("| Check | Result |".to_string());
    lines.push("|---|---|".to_string());
    for (step, _) in results {
        let result = if step.success { "passed" } else { "FAILED" };
        lines.push(format!("| `{}` | {result} |", step.command));
    }
    if !exe_checked {
        lines.push("| `purity exe` | not checked: no binary given |".to_string());
    }
    if !pkg_checked {
        lines.push("| `purity pkg` | not checked: no package given |".to_string());
    }
    for (step, details) in results {
        lines.push(String::new());
        lines.push(format!("## {}", step.name));
        lines.push(String::new());
        lines.extend(step.notes.iter().cloned());
        lines.extend(details.iter().cloned());
        lines.extend(step.findings.iter().map(|f| format!("- {}", f.compact())));
    }
    lines.join("\n")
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_states_the_toolchain_runtime_and_what_was_not_checked() {
        let report = render(&[step("purity src", || Ok(Check::default()))], false, false);
        assert!(report.contains(TOOLCHAIN_NOTE));
        assert!(report.contains("| `cargo xtask purity src` | passed |"));
        assert!(report.contains("| `purity exe` | not checked: no binary given |"));
        assert!(report.contains("| `purity pkg` | not checked: no package given |"));
    }
}
