//! `cargo xtask purity`: the product is written in Rust only (master prompt A.14).

mod deps;
pub(crate) mod exe;
pub(crate) mod pkg;
mod src;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use crate::github;
use crate::report::{self, Finding, Level, Step};

const USAGE: &str = "usage: cargo xtask purity src|deps|exe <file> [--profile debug|release]|pkg <dir|zip>|all [--exe <file>] [--pkg <dir|zip>] [--profile debug|release]";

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
pub fn exe_step_at(root: &Path, path: &Path) -> Step {
    step("purity exe", || exe::check_at(root, path, exe::SYSTEM_DLLS)).0
}

pub fn exe_step_at_profile(root: &Path, path: &Path, profile: &str) -> Step {
    step("purity exe", || {
        exe::check_at_profile(root, path, exe::SYSTEM_DLLS, profile)
    })
    .0
}

/// Pre-launch structural gate; the complete baseline/startup gate runs after smoke evidence.
pub fn exe_structure_step_at(path: &Path) -> Step {
    let (mut step, _) = step("purity exe", || {
        exe::check_structure_at(path, exe::SYSTEM_DLLS)
    });
    step.name = "purity exe structure";
    step.command = "pre-launch structural PE inspection".to_string();
    step
}

fn validate_profile(profile: &str) -> Result<(), String> {
    if matches!(profile, "debug" | "release") {
        Ok(())
    } else {
        Err(format!(
            "unsupported purity profile `{profile}`; expected debug or release"
        ))
    }
}

pub fn run(root: &Path, args: &[&str]) -> Result<ExitCode, String> {
    let single = match args {
        ["src"] => src_step(root),
        ["deps"] => deps_step(root),
        ["exe", file] => {
            let file = PathBuf::from(file);
            exe_step_at(root, &file)
        }
        ["exe", file, "--profile", profile] => {
            validate_profile(profile)?;
            let file = PathBuf::from(file);
            exe_step_at_profile(root, &file, profile)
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
    let (mut exe_file, mut package, mut profile) = (None, None, "debug");
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match (*option, options.next()) {
            ("--exe", Some(value)) => exe_file = Some(PathBuf::from(value)),
            ("--pkg", Some(value)) => package = Some(PathBuf::from(value)),
            ("--profile", Some(value)) => {
                validate_profile(value)?;
                profile = *value;
            }
            _ => return Err(USAGE.to_string()),
        }
    }
    let results = collect(root, exe_file.as_deref(), package.as_deref(), profile);
    let report = render(&results, exe_file.is_some(), package.is_some());
    let report_path = write_report_at(root, &report)?;
    if let Some(file) = exe_file.as_deref() {
        copy_report_beside_executable(&report_path, file)?;
    }
    let steps: Vec<Step> = results.into_iter().map(|(step, _)| step).collect();
    Ok(report::publish("purity", &steps))
}

/// Runs the complete check set as one lane step and writes the report after smoke evidence exists.
pub fn all_step(
    root: &Path,
    exe_file: &Path,
    package: Option<&Path>,
    profile: &str,
    startup_required: bool,
) -> Step {
    let started = Instant::now();
    let results = collect_with_startup(root, Some(exe_file), package, profile, startup_required);
    let report = render(&results, true, package.is_some());
    let (write_ok, write_error, report_path) = match write_report_at(root, &report)
        .and_then(|path| copy_report_beside_executable(&path, exe_file).map(|()| path))
    {
        Ok(path) => (true, None, Some(path)),
        Err(error) => (false, Some(error), None),
    };
    let mut findings: Vec<Finding> = results
        .iter()
        .flat_map(|(step, _)| step.findings.iter().cloned())
        .collect();
    let mut notes: Vec<String> = results
        .iter()
        .flat_map(|(step, _)| step.notes.iter().cloned())
        .collect();
    if let Some(error) = write_error {
        findings.push(Finding {
            level: Level::Error,
            tool: "purity",
            code: None,
            message: error,
            file: None,
            line: None,
        });
    }
    if let Some(path) = report_path {
        notes.push(format!("PURITY-REPORT.md: {}", path.display()));
    }
    let success = write_ok && results.iter().all(|(step, _)| step.success);
    let mut command = format!(
        "cargo xtask purity all --exe {} --profile {profile}",
        exe_file.display()
    );
    if let Some(path) = package {
        command.push_str(&format!(" --pkg {}", path.display()));
    }
    Step {
        name: "purity all",
        command,
        success,
        duration: started.elapsed(),
        findings,
        notes,
        tail: Vec::new(),
    }
}

fn collect(
    root: &Path,
    exe_file: Option<&Path>,
    package: Option<&Path>,
    profile: &str,
) -> Vec<(Step, Vec<String>)> {
    collect_with_startup(root, exe_file, package, profile, false)
}

fn collect_with_startup(
    root: &Path,
    exe_file: Option<&Path>,
    package: Option<&Path>,
    profile: &str,
    startup_required: bool,
) -> Vec<(Step, Vec<String>)> {
    let mut results = vec![
        step("purity src", || src::check(root)),
        step("purity deps", || deps::check(root)),
    ];
    if let Some(file) = exe_file {
        results.push(step("purity exe", || {
            exe::check_all_at(root, file, exe::SYSTEM_DLLS, profile, startup_required)
        }));
    }
    if let Some(path) = package {
        results.push(step("purity pkg", || pkg::check(path)));
    }
    results
}

fn copy_report_beside_executable(report: &Path, executable: &Path) -> Result<(), String> {
    let Some(parent) = executable.parent() else {
        return Ok(());
    };
    let destination = parent.join("PURITY-REPORT.md");
    std::fs::copy(report, &destination).map_err(|error| {
        format!(
            "cannot copy {} to {}: {error}",
            report.display(),
            destination.display()
        )
    })?;
    Ok(())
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

fn write_report_at(root: &Path, report: &str) -> Result<PathBuf, String> {
    let dir = root.join("target");
    let path = dir.join("PURITY-REPORT.md");
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&path, report))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    println!("{report}");
    github::append_summary(&format!("{report}\n"));
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_are_explicit_and_limited_to_recorded_cargo_profiles() {
        assert!(validate_profile("debug").is_ok());
        assert!(validate_profile("release").is_ok());
        assert!(validate_profile("Debug").is_err());
        assert!(validate_profile("bench").is_err());
    }

    #[test]
    fn report_states_the_toolchain_runtime_and_what_was_not_checked() {
        let report = render(&[step("purity src", || Ok(Check::default()))], false, false);
        assert!(report.contains(TOOLCHAIN_NOTE));
        assert!(report.contains("| `cargo xtask purity src` | passed |"));
        assert!(report.contains("| `purity exe` | not checked: no binary given |"));
        assert!(report.contains("| `purity pkg` | not checked: no package given |"));
    }
}
