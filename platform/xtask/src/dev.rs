//! `cargo xtask dev rust|windows`: one experiment on a runner, dispatched by an agent on its
//! branch without a pull request (master prompt A.3.3 point 9 and D.2). Inputs arrive as
//! environment variables, so that no input is part of a command line a shell reads.

use std::process::ExitCode;

use crate::ci::{self, Output};
use crate::{exe, notices, portable, purity, report};

/// What the `command` input of `dev-windows` may select.
#[derive(Debug)]
enum Experiment {
    Test,
    CiWindows,
    PurityAll,
    ExeSmoke,
    Notices,
    Portable,
}

impl Experiment {
    fn parse(command: &str) -> Result<Self, String> {
        match command {
            "test" => Ok(Self::Test),
            "ci windows" => Ok(Self::CiWindows),
            "purity all" => Ok(Self::PurityAll),
            "exe --smoke" => Ok(Self::ExeSmoke),
            "notices" => Ok(Self::Notices),
            "portable" => Ok(Self::Portable),
            other => Err(format!("`{other}` is not an allowed dev command")),
        }
    }
}

/// The inputs of a test experiment.
#[derive(Default)]
struct Inputs {
    package: String,
    filter: String,
    features: String,
    release: bool,
}

impl Inputs {
    fn read() -> Self {
        let value = |name: &str| std::env::var(name).unwrap_or_default().trim().to_string();
        Self {
            package: value("DEV_PACKAGE"),
            filter: value("DEV_FILTER"),
            features: value("DEV_FEATURES"),
            release: value("DEV_RELEASE") == "true",
        }
    }

    /// Arguments of `cargo test`; values that cargo or the test binary would read as options
    /// are refused.
    fn test_args(&self) -> Result<Vec<&str>, String> {
        for value in [&self.package, &self.filter, &self.features] {
            if value.starts_with('-') {
                return Err(format!("input `{value}` must not start with `-`"));
            }
        }
        let mut args = vec![
            "test",
            "--locked",
            "--no-fail-fast",
            "--message-format=json",
        ];
        if self.package.is_empty() {
            args.push("--workspace");
        } else {
            args.extend(["--package", self.package.as_str()]);
        }
        if !self.features.is_empty() {
            args.extend(["--features", self.features.as_str()]);
        }
        if self.release {
            args.push("--release");
        }
        // Measurements and other output of the tests belong in the summary.
        args.extend(["--", "--nocapture"]);
        if !self.filter.is_empty() {
            args.push(&self.filter);
        }
        Ok(args)
    }
}

pub fn rust() -> Result<ExitCode, String> {
    test("dev-rust", &Inputs::read())
}

pub fn windows() -> Result<ExitCode, String> {
    let command = std::env::var("DEV_COMMAND").unwrap_or_default();
    match Experiment::parse(&command)? {
        Experiment::Test => {
            let lane = format!("dev-windows-{}", ci::runner_arch());
            test(&lane, &Inputs::read())
        }
        Experiment::CiWindows => Ok(ci::windows()),
        Experiment::PurityAll => purity::run(&ci::workspace_root(), &["all"]),
        Experiment::ExeSmoke => {
            let inputs = Inputs::read();
            let mut args = vec!["--smoke"];
            if inputs.release {
                args.push("--release");
            }
            exe::run(&args)
        }
        Experiment::Notices => generate_notices(),
        Experiment::Portable => make_portable(),
    }
}

fn generate_notices() -> Result<ExitCode, String> {
    notices::run(&["--target", exe::host_target()])
}

fn make_portable() -> Result<ExitCode, String> {
    let release = Inputs::read().release;
    let mut args = vec!["--smoke"];
    if release {
        args.push("--release");
    }
    let built = exe::run(&args)?;
    if built != ExitCode::SUCCESS {
        return Ok(built);
    }
    let notices = generate_notices()?;
    if notices != ExitCode::SUCCESS {
        return Ok(notices);
    }
    let (channel, profile) = if release {
        ("nightly", "release")
    } else {
        ("development", "debug")
    };
    portable::run(&[
        "--target",
        exe::host_target(),
        "--channel",
        channel,
        "--profile",
        profile,
    ])
}

fn test(lane: &str, inputs: &Inputs) -> Result<ExitCode, String> {
    let args = inputs.test_args()?;
    let step = ci::cargo_step("test", &args, &[], Output::CargoLog);
    Ok(report::publish(lane, &[step]))
}

#[cfg(test)]
mod tests {
    use yaml_rust2::YamlLoader;

    use super::*;

    #[test]
    fn builds_test_arguments_from_the_inputs() {
        let inputs = Inputs {
            package: "xtask".to_string(),
            filter: "digest".to_string(),
            features: String::new(),
            release: true,
        };
        let args = inputs.test_args().expect("valid inputs");
        let expected = "test --locked --no-fail-fast --message-format=json --package xtask \
                        --release -- --nocapture digest";
        assert_eq!(args.join(" "), expected);
        let whole = Inputs::default();
        assert!(
            whole
                .test_args()
                .expect("valid inputs")
                .contains(&"--workspace")
        );
        let option = Inputs {
            package: "--config=x".to_string(),
            ..Inputs::default()
        };
        assert!(option.test_args().is_err());
    }

    #[test]
    fn accepts_every_command_that_the_windows_workflow_offers() {
        let workflow = include_str!("../../../.github/workflows/dev-windows.yml");
        let documents = YamlLoader::load_from_str(workflow).expect("valid YAML");
        let input = &documents[0]["on"]["workflow_dispatch"]["inputs"]["command"];
        let options = input["options"].as_vec().expect("options");
        assert_eq!(options.len(), 6);
        for option in options {
            let command = option.as_str().expect("a string");
            assert!(Experiment::parse(command).is_ok(), "{command}");
        }
        assert!(Experiment::parse("ci guard").is_err());
    }
}
