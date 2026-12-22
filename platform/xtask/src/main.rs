//! Project automation for Nalar (`cargo xtask <command>`).
//!
//! Workflow files only call this binary (master prompt A.14.2).

mod ci;
mod diagnostics;
mod github;
mod report;
mod workflows;

use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <command>

commands:
  ci fast          run the fast lane: workflow lint, format, clippy, tests and docs
  lint-workflows   check the YAML under .github/
  help             show this text";

fn main() -> ExitCode {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("{info}");
        if github::in_actions() {
            println!(
                "{}",
                github::annotation("error", "xtask panic", &info.to_string())
            );
        }
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["ci", "fast"] => ci::fast(),
        ["lint-workflows"] => {
            let step = ci::check_step("lint-workflows", workflows::lint);
            report::publish("lint-workflows", &[step])
        }
        [] | ["help"] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command: {}\n\n{USAGE}", other.join(" "));
            ExitCode::from(2)
        }
    }
}
