//! Project automation for Nalar (`cargo xtask <command>`).
//!
//! Workflow files only call this binary (master prompt A.14.2).

mod autofix;
mod ci;
mod derived;
mod desktop;
mod dev;
mod diagnostics;
mod digest;
mod exe;
mod git;
mod github;
mod guard;
mod ledger;
mod nightly;
mod notices;
mod ownership;
mod portable;
mod purity;
mod quality;
mod readme;
mod registry;
mod report;
mod schema;
mod startup;
mod status;
// SAFETY: this module confines the documented Win32 dialog calls, validates every HWND/PID, and
// keeps every cross-process buffer alive for its bounded synchronous message.
#[allow(unsafe_code)]
#[cfg(windows)]
mod windows_dialog;
mod workflows;

use std::path::Path;
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask <command>

commands:
  ci fast          run the fast lane: workflow lint, purity, format, clippy, tests and docs
  ci windows       run Windows clippy/tests plus the Nalar.exe smoke/artifact lane
  ci guard         run the guard lane: workstream guard, purity and ledger checks
  changes          set the `windows` step output: whether the Windows lane is needed
  digest <dir>     merge the job digests below <dir> into one pull request comment
  exe [--target <triple>] [--release] [--smoke]
                   build, inspect, hash and collect Nalar.exe; optionally launch it
  portable --target <triple> --channel <nightly|development> [--profile <debug|release>]
                   verify the five-file ZIP, clean extraction, four launches and data writes
  notices --target <triple> [--output <file>]
                   generate fail-closed dependency and asset notices
  nightly verify | build --target <triple> | assemble | publish
                   verify exact CI/guard/SHA, build or assemble Nightly; publish is opt-in
  nightly verify-download --target <triple> --expected-dir <dir> --output-dir <dir>
                   download public assets, then verify hash, purity, startup and portable launches
  autofix          format, lock and fix the current branch, then push and run CI
  dev rust         run the tests of a dispatched `dev-rust` experiment
  dev windows      run the command of a dispatched `dev-windows` experiment
  guard            check workstream boundaries of the branch, pull request or push
  lint-workflows   check the YAML under .github/
  purity           check that only Rust is built: src, deps, exe <file>, pkg <path>, all
  quality          check spelling, Markdown, workflows, secrets and repository hygiene
  readme guard     check README.md and the SVG assets it embeds (structure, media, voice)
  registry         write contracts/v1/method-registry.json from master prompt A.8
  registry-check   check registry counts, additions, the engine catalog and status documents
  schemas          write contracts/v1 schemas and fixtures from stat-contract
  schemas-check    check schema/fixture freshness, metaschemas, instances and serde
  status           write docs/STATUS.md and other derived documents, then check the ledgers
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
        ["ci", "windows"] => Ok(ci::windows()),
        ["changes"] => ci::changes(),
        ["digest", dir] => digest::run(Path::new(dir)),
        ["exe", rest @ ..] => exe::run(rest),
        ["portable", rest @ ..] => portable::run(rest),
        ["notices", rest @ ..] => notices::run(rest),
        ["nightly", rest @ ..] => nightly::run(rest),
        ["autofix"] => autofix::run(&ci::workspace_root()),
        ["dev", "rust"] => dev::rust(),
        ["dev", "windows"] => dev::windows(),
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
        ["readme", "guard"] => {
            let step = readme::step(&ci::workspace_root());
            Ok(report::publish("readme", &[step]))
        }
        ["quality"] => {
            let steps = quality::steps(&ci::workspace_root());
            Ok(report::publish("quality", &steps))
        }
        ["registry"] => {
            registry::write(&ci::workspace_root())?;
            Ok(ExitCode::SUCCESS)
        }
        ["registry-check"] => {
            let step = registry::step(&ci::workspace_root());
            Ok(report::publish("registry-check", &[step]))
        }
        ["schemas"] => {
            schema::write(&ci::workspace_root())?;
            Ok(ExitCode::SUCCESS)
        }
        ["schemas-check"] => {
            let step = schema::step(&ci::workspace_root());
            Ok(report::publish("contract-schemas", &[step]))
        }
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
