//! `cargo xtask dev rust|windows`: one experiment on a runner, dispatched by an agent on its
//! branch without a pull request (master prompt A.3.3 point 9 and D.2). Inputs arrive as
//! environment variables, so that no input is part of a command line a shell reads.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::ci::{self, Output};
use crate::{exe, github, notices, portable, purity, report};

const SCREENSHOT_STAGING: &str = "target/dev-screenshots";
const SCREENSHOT_ROOTS: [&str; 2] = ["target/dist", "target/portable-acceptance"];
const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// What the `command` input of `dev-windows` may select.
#[derive(Clone, Copy, Debug)]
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

#[derive(Debug, Eq, PartialEq)]
struct Screenshot {
    source: String,
    artifact: String,
    bytes: usize,
    sha256: String,
}

pub fn rust() -> Result<ExitCode, String> {
    test("dev-rust", &Inputs::read())
}

pub fn windows() -> Result<ExitCode, String> {
    let upload = screenshot_upload_requested()?;
    let command = std::env::var("DEV_COMMAND").unwrap_or_default();
    let experiment = Experiment::parse(&command)?;
    let root = ci::workspace_root();
    prepare_screenshots(&root)?;
    let result = run_windows_experiment(experiment);
    let captured = collect_screenshots(&root, upload);
    finish_windows(result, captured, upload)
}

fn run_windows_experiment(experiment: Experiment) -> Result<ExitCode, String> {
    match experiment {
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

fn finish_windows(
    result: Result<ExitCode, String>,
    captured: Result<Vec<Screenshot>, String>,
    upload: bool,
) -> Result<ExitCode, String> {
    match (result, captured) {
        (Ok(code), Ok(screenshots)) => {
            summarize_screenshots(upload, &screenshots);
            ensure_screenshot_request(upload, &screenshots)?;
            Ok(code)
        }
        (Err(error), Ok(screenshots)) => {
            summarize_screenshots(upload, &screenshots);
            Err(error)
        }
        (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(capture)) => Err(format!(
            "{error}; screenshot collection also failed: {capture}"
        )),
    }
}

fn screenshot_upload_requested() -> Result<bool, String> {
    let value = std::env::var("DEV_UPLOAD_SCREENSHOT").unwrap_or_default();
    parse_switch(&value).map_err(|error| format!("invalid DEV_UPLOAD_SCREENSHOT: {error}"))
}

fn parse_switch(value: &str) -> Result<bool, String> {
    match value.trim() {
        "" | "false" => Ok(false),
        "true" => Ok(true),
        other => Err(format!("expected `true` or `false`, found `{other}`")),
    }
}

/// Remove cached images before an experiment so a requested upload can never reuse an old PNG.
fn prepare_screenshots(root: &Path) -> Result<(), String> {
    remove_dir_if_exists(&root.join(SCREENSHOT_STAGING))?;
    for relative in SCREENSHOT_ROOTS {
        remove_smoke_pngs(&root.join(relative))?;
    }
    Ok(())
}

fn remove_dir_if_exists(path: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot remove {}: {error}", path.display())),
    }
}

fn remove_smoke_pngs(directory: &Path) -> Result<(), String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
    };
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if file_type.is_dir() {
            remove_smoke_pngs(&path)?;
        } else if file_type.is_file() && entry.file_name() == "smoke.png" {
            std::fs::remove_file(&path)
                .map_err(|error| format!("cannot remove stale {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// Move fresh images out of the general artifact paths. The optional screenshot artifact thus
/// contains exactly these files and its manifest, while the default artifact contains no PNG.
fn collect_screenshots(root: &Path, upload: bool) -> Result<Vec<Screenshot>, String> {
    let target = root.join("target");
    let staging = root.join(SCREENSHOT_STAGING);
    let mut paths = Vec::new();
    for relative in SCREENSHOT_ROOTS {
        collect_smoke_pngs(&root.join(relative), &mut paths)?;
    }
    paths.sort();
    let mut screenshots = Vec::new();
    for path in paths {
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("cannot read screenshot {}: {error}", path.display()))?;
        if bytes.len() < PNG_SIGNATURE.len() || &bytes[..PNG_SIGNATURE.len()] != PNG_SIGNATURE {
            return Err(format!("screenshot {} is not a PNG", path.display()));
        }
        let relative = path
            .strip_prefix(&target)
            .map_err(|error| format!("screenshot {} escapes target: {error}", path.display()))?;
        let destination = staging.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        let source = slash_path(path.strip_prefix(root).map_err(|error| {
            format!("screenshot {} escapes workspace: {error}", path.display())
        })?);
        let artifact = slash_path(relative);
        let sha256 = exe::sha256_hex(&bytes);
        std::fs::rename(&path, &destination).map_err(|error| {
            format!(
                "cannot stage screenshot {} as {}: {error}",
                path.display(),
                destination.display()
            )
        })?;
        screenshots.push(Screenshot {
            source,
            artifact,
            bytes: bytes.len(),
            sha256,
        });
    }
    std::fs::create_dir_all(&staging)
        .map_err(|error| format!("cannot create {}: {error}", staging.display()))?;
    let entries: Vec<serde_json::Value> = screenshots
        .iter()
        .map(|shot| {
            serde_json::json!({
                "source": shot.source.as_str(),
                "artifact": shot.artifact.as_str(),
                "bytes": shot.bytes,
                "sha256": shot.sha256.as_str(),
            })
        })
        .collect();
    let manifest = serde_json::json!({
        "schema": 1,
        "upload_requested": upload,
        "screenshots": entries,
    });
    let manifest = format!(
        "{}\n",
        serde_json::to_string_pretty(&manifest)
            .map_err(|error| format!("cannot encode screenshot manifest: {error}"))?
    );
    std::fs::write(staging.join("manifest.json"), manifest)
        .map_err(|error| format!("cannot write screenshot manifest: {error}"))?;
    Ok(screenshots)
}

fn collect_smoke_pngs(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
    };
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if file_type.is_dir() {
            collect_smoke_pngs(&path, paths)?;
        } else if file_type.is_file() && entry.file_name() == "smoke.png" {
            paths.push(path);
        }
    }
    Ok(())
}

fn slash_path(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn ensure_screenshot_request(upload: bool, screenshots: &[Screenshot]) -> Result<(), String> {
    if upload && screenshots.is_empty() {
        return Err(
            "screenshot upload was requested, but the experiment produced no fresh smoke.png"
                .to_string(),
        );
    }
    Ok(())
}

fn summarize_screenshots(upload: bool, screenshots: &[Screenshot]) {
    let mut markdown = format!(
        "\n### dev-windows screenshot capture\n\n- Upload requested: **{upload}**\n- Fresh PNG files staged: **{}**\n",
        screenshots.len()
    );
    for shot in screenshots {
        markdown.push_str(&format!(
            "- `{}`: {} bytes; SHA-256 `{}`; source `{}`\n",
            shot.artifact, shot.bytes, shot.sha256, shot.source
        ));
    }
    github::append_summary(&markdown);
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

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("xtask-dev-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch directory");
        root
    }

    fn png(path: &Path, payload: &[u8]) {
        std::fs::create_dir_all(path.parent().expect("PNG parent")).expect("PNG parent");
        let mut bytes = PNG_SIGNATURE.to_vec();
        bytes.extend_from_slice(payload);
        std::fs::write(path, bytes).expect("PNG fixture");
    }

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

    #[test]
    fn parses_the_screenshot_switch_strictly() {
        assert!(!parse_switch("").expect("default"));
        assert!(!parse_switch(" false ").expect("false"));
        assert!(parse_switch("true").expect("true"));
        for invalid in ["1", "yes", "TRUE", "false true"] {
            assert!(parse_switch(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn stages_only_fresh_pngs_and_writes_their_manifest() {
        let root = scratch("screenshots");
        let staging = root.join(SCREENSHOT_STAGING);
        std::fs::create_dir_all(&staging).expect("stale staging");
        std::fs::write(staging.join("stale"), b"stale").expect("stale file");
        let dist = root.join("target/dist");
        let acceptance = root.join("target/portable-acceptance");
        png(&dist.join("smoke.png"), b"stale");
        prepare_screenshots(&root).expect("remove stale images");
        assert!(!dist.join("smoke.png").exists());
        assert!(!staging.exists());

        png(&dist.join("smoke.png"), b"dist");
        png(
            &acceptance.join("x64/marker/NalarData/settings/smoke.png"),
            b"portable",
        );
        std::fs::write(dist.join("smoke.json"), b"{}\n").expect("report");
        let shots = collect_screenshots(&root, true).expect("collect screenshots");
        assert_eq!(shots.len(), 2);
        assert_eq!(shots[0].artifact, "dist/smoke.png");
        assert_eq!(shots[0].source, "target/dist/smoke.png");
        assert_eq!(shots[0].bytes, PNG_SIGNATURE.len() + 4);
        assert_eq!(shots[0].sha256.len(), 64);
        assert!(!dist.join("smoke.png").exists());
        assert!(staging.join("dist/smoke.png").is_file());
        assert!(
            staging
                .join("portable-acceptance/x64/marker/NalarData/settings/smoke.png")
                .is_file()
        );
        assert!(dist.join("smoke.json").is_file());
        let manifest: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(staging.join("manifest.json")).expect("manifest"),
        )
        .expect("manifest JSON");
        assert_eq!(manifest["schema"], 1);
        assert_eq!(manifest["upload_requested"], true);
        assert_eq!(manifest["screenshots"].as_array().map(Vec::len), Some(2));
        assert!(ensure_screenshot_request(true, &shots).is_ok());
        std::fs::remove_dir_all(root).expect("clean scratch");
    }

    #[test]
    fn rejects_a_requested_upload_without_a_fresh_png() {
        let root = scratch("missing-screenshot");
        prepare_screenshots(&root).expect("prepare");
        let shots = collect_screenshots(&root, true).expect("empty capture");
        assert!(shots.is_empty());
        assert!(ensure_screenshot_request(true, &shots).is_err());
        assert!(ensure_screenshot_request(false, &shots).is_ok());
        assert!(
            root.join(SCREENSHOT_STAGING)
                .join("manifest.json")
                .is_file()
        );
        std::fs::remove_dir_all(root).expect("clean scratch");
    }

    #[test]
    fn workflow_makes_screenshot_upload_optional_and_fail_closed() {
        let workflow = include_str!("../../../.github/workflows/dev-windows.yml");
        let documents = YamlLoader::load_from_str(workflow).expect("valid YAML");
        let inputs = &documents[0]["on"]["workflow_dispatch"]["inputs"];
        assert_eq!(
            inputs["upload_screenshot"]["type"].as_str(),
            Some("boolean")
        );
        assert_eq!(
            inputs["upload_screenshot"]["default"].as_bool(),
            Some(false)
        );
        let steps = documents[0]["jobs"]["dev-windows"]["steps"]
            .as_vec()
            .expect("steps");
        let experiment = steps
            .iter()
            .find(|step| step["run"].as_str() == Some("cargo xtask dev windows"))
            .expect("experiment step");
        assert_eq!(
            experiment["env"]["DEV_UPLOAD_SCREENSHOT"].as_str(),
            Some("${{ inputs.upload_screenshot }}")
        );
        let uploads: Vec<_> = steps
            .iter()
            .filter(|step| step["uses"].as_str() == Some("actions/upload-artifact@v7"))
            .collect();
        assert_eq!(uploads.len(), 2);
        let general = uploads
            .iter()
            .find(|step| step["with"]["name"].as_str() == Some("dev-windows-${{ inputs.target }}"))
            .expect("general artifact");
        assert!(
            !general["with"]["path"]
                .as_str()
                .expect("general paths")
                .contains(SCREENSHOT_STAGING)
        );
        let screenshots = uploads
            .iter()
            .find(|step| {
                step["with"]["name"].as_str()
                    == Some("dev-windows-${{ inputs.target }}-screenshots")
            })
            .expect("screenshot artifact");
        assert!(
            screenshots["if"]
                .as_str()
                .expect("screenshot condition")
                .contains("inputs.upload_screenshot")
        );
        assert_eq!(
            screenshots["with"]["path"].as_str(),
            Some("target/dev-screenshots/")
        );
        assert_eq!(
            screenshots["with"]["if-no-files-found"].as_str(),
            Some("error")
        );
    }
}
