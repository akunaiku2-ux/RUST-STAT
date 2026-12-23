//! Project automation for Nalar (`cargo xtask <command>`).
//!
//! Workflow files only call this binary (master prompt A.14.2).

// Deliberate violation (P-030 test): keeps the dependency used.
use stacker as _;

mod ci;
mod diagnostics;
mod git;
mod github;
mod guard;
mod ledger;
mod ownership;
mod purity;
mod report;
mod status;
mod workflows;

use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <command>

commands:
  ci fast          run the fast lane: workflow lint, purity, format, clippy, tests and docs
  ci guard         run the guard lane: workstream guard, purity and ledger checks
  guard            check workstream boundaries of the branch, pull request or push
  lint-workflows   check the YAML under .github/
  purity           check that only Rust is built: src, deps, exe <file>, pkg <path>, all
  status           summarise the task ledgers and check their consistency
  help             show this text";

/// Exit code for a command line that names no command.
const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    std::panic::set_hook(Box::new(|info| fail("xtask panic", &info.to_string())));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(code) => code,
        Err(error) => {
            fail("xtask", &error);
            ExitCode::FAILURE
        }
    }
}

/// Runs one command; errors are problems that stop it before it can report findings.
fn run(args: &[&str]) -> Result<ExitCode, String> {
    match args {
        ["ci", "fast"] => Ok(ci::fast()),
        ["ci", "guard"] => ci::guard(),
        ["guard"] => {
            let step = guard::step(&ci::workspace_root());
            Ok(report::publish("guard", &[step]))
        }
        ["lint-workflows"] => {
            let step = ci::check_step("lint-workflows", workflows::lint);
            Ok(report::publish("lint-workflows", &[step]))
        }
        ["purity", rest @ ..] => purity::run(&ci::workspace_root(), rest),
        ["status"] => status::run(&ci::workspace_root()),
        [] | ["help"] => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        other => {
            eprintln!("unknown command: {}\n\n{USAGE}", other.join(" "));
            Ok(ExitCode::from(USAGE_ERROR))
        }
    }
}

/// Prints an error to stderr and, in Actions, as an annotation.
fn fail(title: &str, message: &str) {
    eprintln!("{title}: {message}");
    if github::in_actions() {
        println!("{}", github::annotation("error", title, message));
    }
}
