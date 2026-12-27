//! CI lanes. Each step runs cargo, parses its output into findings and reports them.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use crate::diagnostics::{self, CargoLine};
use crate::git::Repo;
use crate::report::{self, Finding, Level, Step};
use crate::{exe, github, guard, purity, quality, registry, schema, status, workflows};

#[derive(Clone, Copy)]
pub enum Output {
    Rustfmt,
    CargoJson,
    /// Like `CargoJson`, but the last lines of program output become notes.
    CargoLog,
}

/// Lines of program output kept by `Output::CargoLog`.
const LOG_LINES: usize = 100;

/// Target checked by the fast lane so that errors in Windows-only code show before Windows runners.
const WINDOWS_TARGET: &str = "x86_64-pc-windows-msvc";

/// Fast lane: Linux, must pass before any Windows job runs.
pub fn fast() -> ExitCode {
    github::silence_rust_matchers();
    let steps = vec![
        check_step("lint-workflows", workflows::lint),
        purity::src_step(&workspace_root()),
        purity::deps_step(&workspace_root()),
        registry::step(&workspace_root()),
        schema::step(&workspace_root()),
        cargo_step(
            "rustfmt",
            &["fmt", "--all", "--check", "--", "--color=never"],
            &[],
            Output::Rustfmt,
        ),
        clippy_step("clippy", &[]),
        clippy_step("clippy (windows)", &["--target", WINDOWS_TARGET]),
        test_step(),
        cargo_step(
            "doc",
            &[
                "doc",
                "--locked",
                "--workspace",
                "--no-deps",
                "--message-format=json",
            ],
            &[("RUSTDOCFLAGS", "-D warnings")],
            Output::CargoJson,
        ),
        lockfile_step(),
    ];
    report::publish("ci-fast", &steps)
}

/// Windows lane: native checks plus the real Nalar.exe launch/screenshot/artifact evidence.
pub fn windows() -> ExitCode {
    github::silence_rust_matchers();
    let mut steps = vec![clippy_step("clippy", &[]), test_step(), lockfile_step()];
    if steps.iter().all(|step| step.success) {
        steps.extend(exe::windows_steps(&workspace_root()));
    }
    let lane = format!("ci-windows-{}", runner_arch());
    report::publish(&lane, &steps)
}

/// Architecture of this machine as the lane names spell it.
pub fn runner_arch() -> &'static str {
    if std::env::consts::ARCH == "aarch64" {
        "arm64"
    } else {
        "x64"
    }
}

/// Sets the `windows` step output: false when a change touches documentation only.
pub fn changes() -> Result<ExitCode, String> {
    let needed = match guard::changed_paths(&workspace_root()) {
        Ok(paths) => paths.iter().any(|path| !is_documentation(path)),
        Err(error) => {
            println!("cannot list the changes, so every job runs: {error}");
            true
        }
    };
    github::set_output("windows", if needed { "true" } else { "false" })?;
    println!("windows={needed}");
    Ok(ExitCode::SUCCESS)
}

/// Documentation cannot change what the Windows lane builds and tests.
fn is_documentation(path: &str) -> bool {
    let root_document =
        !path.contains('/') && (path.ends_with(".md") || path.starts_with("LICENSE"));
    path.starts_with("docs/") || root_document
}

fn clippy_step(name: &'static str, extra: &[&str]) -> Step {
    let mut args = vec!["clippy", "--locked", "--workspace", "--all-targets"];
    args.extend_from_slice(extra);
    args.extend(["--message-format=json", "--", "-D", "warnings"]);
    cargo_step(name, &args, &[], Output::CargoJson)
}

fn test_step() -> Step {
    let args = [
        "test",
        "--locked",
        "--workspace",
        "--no-fail-fast",
        "--message-format=json",
    ];
    cargo_step("test", &args, &[], Output::CargoJson)
}

/// The build steps use `--locked`, but `cargo xtask` itself resolves dependencies first and
/// rewrites a stale lockfile, so the committed file must also be unchanged by the run.
fn lockfile_step() -> Step {
    let start = Instant::now();
    let root = workspace_root();
    let repo = Repo { root: &root };
    let mut step = Step {
        name: "lockfile",
        command: "git status --porcelain -- Cargo.lock".to_string(),
        success: true,
        duration: start.elapsed(),
        findings: Vec::new(),
        notes: Vec::new(),
        tail: Vec::new(),
    };
    let message = match repo.run(&["status", "--porcelain", "--", "Cargo.lock"]) {
        Ok(status) if status.trim().is_empty() => return step,
        Ok(_) => "Cargo.lock is not committed or out of date: run `gh workflow run autofix.yml \
                  --ref <branch>`"
            .to_string(),
        Err(error) => error,
    };
    step.success = false;
    step.findings.push(Finding {
        level: Level::Error,
        tool: "lockfile",
        code: None,
        message,
        file: Some("Cargo.lock".to_string()),
        line: None,
    });
    step
}

/// Guard lane: every pull request and push to `main`, documentation-only changes included.
pub fn guard() -> Result<ExitCode, String> {
    let root = workspace_root();
    let mut steps = vec![
        crate::guard::step(&root),
        purity::src_step(&root),
        purity::deps_step(&root),
        schema::step(&root),
        status::step(&root)?,
    ];
    steps.extend(quality::steps(&root));
    let code = report::publish("ci-guard", &steps);
    if github::dispatched() {
        let passed = steps.iter().all(|step| step.success);
        let state = if passed { "success" } else { "failure" };
        github::commit_status("ci-guard", state, "cargo xtask ci guard")?;
    }
    Ok(code)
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

/// Runs cargo in the workspace root and turns its output into a step.
pub fn cargo_step(
    name: &'static str,
    args: &[&str],
    envs: &[(&str, &str)],
    output: Output,
) -> Step {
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
                Output::CargoJson | Output::CargoLog => collect_json(&stdout, &mut step.findings),
            };
            let skip = match output {
                Output::CargoLog => text.len().saturating_sub(LOG_LINES),
                _ => 0,
            };
            step.notes = text
                .iter()
                .skip(skip)
                .filter(|line| {
                    matches!(output, Output::CargoLog) || line.starts_with("test result:")
                })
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
