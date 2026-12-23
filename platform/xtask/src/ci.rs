//! CI lanes. Each step runs cargo, parses its output into findings and reports them.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use crate::diagnostics::{self, CargoLine};
use crate::report::{self, Finding, Step};
use crate::{github, purity, status, workflows};

#[derive(Clone, Copy)]
enum Output {
    Rustfmt,
    CargoJson,
}

/// Fast lane: Linux, no Windows-specific code, must pass before any Windows job runs.
pub fn fast() -> ExitCode {
    github::silence_rust_matchers();
    let steps = vec![
        check_step("lint-workflows", workflows::lint),
        purity::src_step(&workspace_root()),
        purity::deps_step(&workspace_root()),
        cargo_step(
            "rustfmt",
            &["fmt", "--all", "--check", "--", "--color=never"],
            &[],
            Output::Rustfmt,
        ),
        cargo_step(
            "clippy",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--message-format=json",
                "--",
                "-D",
                "warnings",
            ],
            &[],
            Output::CargoJson,
        ),
        cargo_step(
            "test",
            &[
                "test",
                "--workspace",
                "--no-fail-fast",
                "--message-format=json",
            ],
            &[],
            Output::CargoJson,
        ),
        cargo_step(
            "doc",
            &["doc", "--workspace", "--no-deps", "--message-format=json"],
            &[("RUSTDOCFLAGS", "-D warnings")],
            Output::CargoJson,
        ),
    ];
    report::publish("ci-fast", &steps)
}

/// Guard lane: every pull request and push to `main`, documentation-only changes included.
pub fn guard() -> Result<ExitCode, String> {
    let root = workspace_root();
    let steps = [
        crate::guard::step(&root),
        purity::src_step(&root),
        purity::deps_step(&root),
        status::step(&root)?,
    ];
    Ok(report::publish("ci-guard", &steps))
}

/// Runs an in-process check; any finding fails the step.
pub fn check_step(name: &'static str, check: fn(&Path) -> Vec<Finding>) -> Step {
    let start = Instant::now();
    let findings = check(&workspace_root());
    Step {
        name,
        command: format!("cargo xtask {name}"),
        success: findings.is_empty(),
        duration: start.elapsed(),
        findings,
        notes: Vec::new(),
        tail: Vec::new(),
    }
}

/// Absolute path of the workspace root (two levels above this crate).
pub fn workspace_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .unwrap_or(manifest)
        .to_path_buf()
}

fn cargo_step(name: &'static str, args: &[&str], envs: &[(&str, &str)], output: Output) -> Step {
    let root = workspace_root();
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let command = format!("cargo {}", args.join(" "));
    println!("::group::{command}");
    let start = Instant::now();
    let result = Command::new(cargo)
        .args(args)
        .current_dir(&root)
        .env("CARGO_TERM_COLOR", "never")
        .envs(envs.iter().copied())
        .output();
    let mut step = Step {
        name,
        command,
        success: false,
        duration: start.elapsed(),
        findings: Vec::new(),
        notes: Vec::new(),
        tail: Vec::new(),
    };
    match result {
        Err(error) => step.tail.push(format!("failed to start cargo: {error}")),
        Ok(out) => {
            step.success = out.status.success();
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            eprint!("{stderr}");
            let text = match output {
                Output::Rustfmt => {
                    println!("{stdout}");
                    step.findings = diagnostics::parse_rustfmt(&stdout, &root);
                    stdout.lines().collect()
                }
                Output::CargoJson => collect_json(&stdout, &mut step.findings),
            };
            step.notes = text
                .iter()
                .filter(|line| line.starts_with("test result:"))
                .map(|line| line.to_string())
                .collect();
            if !step.success && step.findings.is_empty() {
                let lines: Vec<&str> = stderr.lines().chain(text).collect();
                let skip = lines.len().saturating_sub(40);
                step.tail = lines.iter().skip(skip).map(|l| l.to_string()).collect();
            }
        }
    }
    println!("::endgroup::");
    step
}

/// Splits `--message-format=json` output into compiler findings and plain text lines.
fn collect_json<'a>(stdout: &'a str, findings: &mut Vec<Finding>) -> Vec<&'a str> {
    let mut text = Vec::new();
    for line in stdout.lines() {
        match diagnostics::parse_cargo_line(line) {
            Some(CargoLine::Diagnostic { finding, rendered }) => {
                print!("{rendered}");
                findings.extend(finding);
            }
            Some(CargoLine::Other) => {}
            None => {
                println!("{line}");
                text.push(line);
            }
        }
    }
    findings.extend(diagnostics::parse_test_failures(&text));
    text
}
