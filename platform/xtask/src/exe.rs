//! `cargo xtask exe`: build, inspect, hash, collect, and optionally launch Nalar.exe.

use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use nalar_graphics::RasterImage;
use nalar_graphics::encode::decode_nalar_png;
use object::pe;
use object::read::pe::PeFile64;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::report::{Finding, Level, Step};
use crate::{ci, github, purity, report, startup};

const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];
const SMOKE_TIMEOUT: Duration = Duration::from_secs(25);
const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);
const MINIMUM_AGREEMENT: f64 = 0.90;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Options {
    target: String,
    release: bool,
    smoke: bool,
    build_environment: Vec<(String, String)>,
}

impl Options {
    fn parse(args: &[&str]) -> Result<Self, String> {
        let mut options = Self {
            target: host_target().to_string(),
            release: false,
            smoke: false,
            build_environment: Vec::new(),
        };
        let mut arguments = args.iter();
        while let Some(argument) = arguments.next() {
            match *argument {
                "--release" => options.release = true,
                "--smoke" => options.smoke = true,
                "--target" => {
                    let target = arguments.next().ok_or(
                        "--target needs x86_64-pc-windows-msvc or aarch64-pc-windows-msvc",
                    )?;
                    options.target = (*target).to_string();
                }
                _ => {
                    if let Some(target) = argument.strip_prefix("--target=") {
                        options.target = target.to_string();
                    } else {
                        return Err(format!("unknown `cargo xtask exe` argument: {argument}"));
                    }
                }
            }
        }
        if !TARGETS.contains(&options.target.as_str()) {
            return Err(format!(
                "unsupported target {}; expected one of {}",
                options.target,
                TARGETS.join(", ")
            ));
        }
        Ok(options)
    }

    fn for_windows_lane() -> Self {
        Self {
            target: host_target().to_string(),
            release: false,
            smoke: true,
            build_environment: Vec::new(),
        }
    }
}

/// Process paths and environment for one real smoke launch. Keeping these explicit lets the
/// portability harness prove where the application wrote instead of inheriting the runner's data.
pub(crate) struct SmokeRequest {
    pub executable: PathBuf,
    pub working_directory: PathBuf,
    pub report: PathBuf,
    pub screenshot: PathBuf,
    pub startup: PathBuf,
    pub target: String,
    pub profile: String,
    pub arguments: Vec<OsString>,
    pub environment: Vec<(OsString, OsString)>,
    pub verify_warning_dialog: bool,
}

pub fn run(args: &[&str]) -> Result<ExitCode, String> {
    let options = Options::parse(args)?;
    let steps = execute(&ci::workspace_root(), &options);
    Ok(report::publish("exe", &steps))
}

/// Builds the release halo with explicit compile-time identity for the Nightly lane.
pub(crate) fn nightly(
    target: &str,
    build_environment: &[(String, String)],
) -> Result<ExitCode, String> {
    if !TARGETS.contains(&target) {
        return Err(format!("unsupported Nightly target {target}"));
    }
    let options = Options {
        target: target.to_string(),
        release: true,
        smoke: true,
        build_environment: build_environment.to_vec(),
    };
    let steps = execute(&ci::workspace_root(), &options);
    Ok(report::publish("nightly-exe", &steps))
}

/// The native Windows CI lane uses the same implementation as the standalone command.
pub fn windows_steps(root: &Path) -> Vec<Step> {
    execute(root, &Options::for_windows_lane())
}

fn execute(root: &Path, options: &Options) -> Vec<Step> {
    // A hash baseline is meaningful only for a fresh link, not a binary silently restored from
    // Cargo's cache. Cleaning just this package keeps dependency caches and forces Nalar to link.
    let mut steps = vec![clean_step(options)];
    if !steps[0].success {
        return steps;
    }
    steps.push(build_step(options));
    if !steps[1].success {
        return steps;
    }
    let profile = if options.release { "release" } else { "debug" };
    let built = root
        .join("target")
        .join(&options.target)
        .join(profile)
        .join("nalar.exe");
    let dist = root.join("target").join("dist").join(&options.target);
    let executable = dist.join("Nalar.exe");
    steps.push(run_step(
        "collect Nalar.exe",
        "copy the built binary into target/dist",
        || prepare_dist(&built, &dist, &executable),
    ));
    if !steps.last().is_some_and(|step| step.success) {
        return steps;
    }

    steps.push(purity::exe_structure_step_at(&executable));
    if !steps.last().is_some_and(|step| step.success) {
        return steps;
    }
    steps.push(run_step(
        "Nalar resources",
        "verify manifest, version and icon resources",
        || inspect_and_write_resources(&executable, &dist.join("resources.json")),
    ));
    if !steps.last().is_some_and(|step| step.success) {
        return steps;
    }
    steps.push(run_step(
        "SHA-256",
        "hash Nalar.exe and write SHA256SUMS",
        || hash_and_write(&executable, &dist.join("SHA256SUMS")),
    ));
    if !steps.last().is_some_and(|step| step.success) {
        return steps;
    }
    if options.smoke {
        steps.push(run_step(
            "launch and screenshot",
            "launch Nalar.exe, capture and close it",
            || launch_smoke(&dist, &options.target, profile),
        ));
    }
    // The structural exe check above happens before launch. This second, complete pass writes the
    // report after smoke evidence exists, so the report can include the matching startup artifact.
    steps.push(purity::all_step(
        root,
        &executable,
        None,
        profile,
        options.smoke,
    ));
    steps
}

fn clean_step(options: &Options) -> Step {
    let args = [
        "clean",
        "--locked",
        "--package",
        "nalar-windows",
        "--target",
        options.target.as_str(),
    ];
    ci::cargo_step(
        "clean Nalar.exe for a fresh link",
        &args,
        &[],
        ci::Output::CargoLog,
    )
}

fn build_step(options: &Options) -> Step {
    let mut args = vec![
        "build",
        "--locked",
        "--package",
        "nalar-windows",
        "--bin",
        "nalar",
        "--target",
        options.target.as_str(),
        "--message-format=json",
    ];
    if options.release {
        args.push("--release");
    }
    let environment = options
        .build_environment
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect::<Vec<_>>();
    ci::cargo_step(
        "build Nalar.exe",
        &args,
        &environment,
        ci::Output::CargoJson,
    )
}

fn prepare_dist(built: &Path, dist: &Path, executable: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(dist)
        .map_err(|error| format!("cannot create {}: {error}", dist.display()))?;
    for name in [
        "Nalar.exe",
        "SHA256SUMS",
        "resources.json",
        "smoke.json",
        "smoke.png",
        "startup.json",
    ] {
        let path = dist.join(name);
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| format!("cannot remove stale {}: {error}", path.display()))?;
        }
    }
    let bytes = std::fs::copy(built, executable).map_err(|error| {
        format!(
            "cannot copy {} to {}: {error}",
            built.display(),
            executable.display()
        )
    })?;
    Ok(vec![
        format!("collected {} bytes at {}", bytes, executable.display()),
        "canonical artifact name: Nalar.exe".to_string(),
    ])
}

fn inspect_and_write_resources(executable: &Path, report: &Path) -> Result<Vec<String>, String> {
    let summary = inspect_resources(executable)?;
    let bytes = serde_json::to_vec_pretty(&summary)
        .map_err(|error| format!("cannot encode resource report: {error}"))?;
    std::fs::write(report, bytes)
        .map_err(|error| format!("cannot write {}: {error}", report.display()))?;
    Ok(vec![
        format!(
            "resources: {} total, {} PNG icons, manifest/version present",
            summary["resource_count"].as_u64().unwrap_or(0),
            summary["icon_count"].as_u64().unwrap_or(0)
        ),
        format!("resource report: {}", report.display()),
    ])
}

fn inspect_resources(executable: &Path) -> Result<Value, String> {
    let data = std::fs::read(executable)
        .map_err(|error| format!("cannot read {}: {error}", executable.display()))?;
    let file = PeFile64::parse(data.as_slice())
        .map_err(|error| format!("cannot parse {} as PE32+: {error}", executable.display()))?;
    let resources = purity::exe::resources(&file)?;
    let manifest = only_resource(&resources, pe::RT_MANIFEST, 1, "manifest")?;
    let manifest_text = std::str::from_utf8(manifest.content)
        .map_err(|error| format!("manifest is not UTF-8: {error}"))?;
    for required in [
        "PerMonitorV2",
        "longPathAware",
        "activeCodePage",
        "UTF-8",
        "asInvoker",
        "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}",
    ] {
        if !manifest_text.contains(required) {
            return Err(format!("manifest lacks {required}"));
        }
    }
    let version = only_resource(&resources, pe::RT_VERSION, 1, "version")?;
    let numeric = expected_numeric_version();
    for required in [
        "Nalar",
        "Nalar.exe",
        "Nalar contributors",
        "FileDescription",
        numeric.as_str(),
    ] {
        if !contains_utf16(version.content, required) {
            return Err(format!("version resource lacks {required:?}"));
        }
    }
    if !version
        .content
        .windows(4)
        .any(|window| window == [0xBD, 0x04, 0xEF, 0xFE])
    {
        return Err("version resource lacks VS_FIXEDFILEINFO signature".to_string());
    }

    let group = only_resource(&resources, pe::RT_GROUP_ICON, 1, "icon group")?;
    let icons: Vec<_> = resources
        .iter()
        .filter(|resource| resource.kind == Some(pe::RT_ICON))
        .collect();
    let icon_summary = inspect_icon_group(group, &icons)?;
    Ok(json!({
        "resource_count": resources.len(),
        "manifest": {"name": 1, "language": manifest.language, "bytes": manifest.content.len()},
        "version": {"name": 1, "language": version.language, "bytes": version.content.len(), "numeric": numeric},
        "icon_count": icon_summary.len(),
        "icons": icon_summary
    }))
}

fn only_resource<'a, 'data>(
    resources: &'a [purity::exe::Resource<'data>],
    kind: u16,
    name: u16,
    description: &str,
) -> Result<&'a purity::exe::Resource<'data>, String> {
    let mut found = resources
        .iter()
        .filter(|resource| resource.kind == Some(kind) && resource.name == Some(name));
    let resource = found
        .next()
        .ok_or_else(|| format!("missing {description} resource type {kind}, name {name}"))?;
    if found.next().is_some() {
        return Err(format!(
            "duplicate {description} resource type {kind}, name {name}"
        ));
    }
    if resource.language != Some(0) {
        return Err(format!("{description} resource is not language-neutral"));
    }
    Ok(resource)
}

fn inspect_icon_group(
    group: &purity::exe::Resource<'_>,
    icons: &[&purity::exe::Resource<'_>],
) -> Result<Vec<Value>, String> {
    let data = group.content;
    if data.len() < 6 || read_u16(data, 0)? != 0 || read_u16(data, 2)? != 1 {
        return Err("invalid RT_GROUP_ICON header".to_string());
    }
    let count = usize::from(read_u16(data, 4)?);
    if count == 0 || count > 256 || data.len() != 6 + count * 14 {
        return Err("invalid RT_GROUP_ICON entry count or length".to_string());
    }
    if icons.len() != count {
        return Err(format!(
            "group lists {count} icons but PE holds {}",
            icons.len()
        ));
    }
    let mut summary = Vec::with_capacity(count);
    for index in 0..count {
        let at = 6 + index * 14;
        let entry = &data[at..at + 14];
        let id = u16::from_le_bytes([entry[12], entry[13]]);
        let expected_bytes = u32::from_le_bytes(
            entry[8..12]
                .try_into()
                .map_err(|_| "icon length".to_string())?,
        ) as usize;
        let icon = icons
            .iter()
            .copied()
            .find(|resource| resource.name == Some(id))
            .ok_or_else(|| format!("icon group references missing RT_ICON {id}"))?;
        if icon.language != Some(0) || icon.content.len() != expected_bytes {
            return Err(format!(
                "RT_ICON {id} has the wrong language or byte length"
            ));
        }
        let (width, height) = png_dimensions(icon.content)?;
        let directory_width = if entry[0] == 0 {
            256
        } else {
            u32::from(entry[0])
        };
        let directory_height = if entry[1] == 0 {
            256
        } else {
            u32::from(entry[1])
        };
        if (width, height) != (directory_width, directory_height) {
            return Err(format!(
                "RT_ICON {id} dimensions {width}x{height} differ from group {directory_width}x{directory_height}"
            ));
        }
        summary.push(json!({
            "id": id,
            "width": width,
            "height": height,
            "bytes": expected_bytes
        }));
    }
    Ok(summary)
}

fn png_dimensions(data: &[u8]) -> Result<(u32, u32), String> {
    if data.len() < 24
        || data.get(..8) != Some(b"\x89PNG\r\n\x1a\n")
        || data.get(8..12) != Some(13_u32.to_be_bytes().as_slice())
        || data.get(12..16) != Some(b"IHDR")
    {
        return Err("RT_ICON payload is not a bounded PNG with IHDR".to_string());
    }
    let width = u32::from_be_bytes(
        data[16..20]
            .try_into()
            .map_err(|_| "PNG width".to_string())?,
    );
    let height = u32::from_be_bytes(
        data[20..24]
            .try_into()
            .map_err(|_| "PNG height".to_string())?,
    );
    if width == 0 || height == 0 {
        return Err("PNG dimensions are zero".to_string());
    }
    Ok((width, height))
}

fn hash_and_write(executable: &Path, sums: &Path) -> Result<Vec<String>, String> {
    let bytes = std::fs::read(executable)
        .map_err(|error| format!("cannot read {}: {error}", executable.display()))?;
    let hash = sha256_hex(&bytes);
    std::fs::write(sums, format!("{hash}  Nalar.exe\n"))
        .map_err(|error| format!("cannot write {}: {error}", sums.display()))?;
    Ok(vec![
        format!("SHA-256 {hash}"),
        format!("checksums: {}", sums.display()),
    ])
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn launch_smoke(dist: &Path, target: &str, profile: &str) -> Result<Vec<String>, String> {
    let request = SmokeRequest {
        executable: dist.join("Nalar.exe"),
        working_directory: dist.to_path_buf(),
        report: dist.join("smoke.json"),
        screenshot: dist.join("smoke.png"),
        startup: dist.join("startup.json"),
        target: target.to_string(),
        profile: profile.to_string(),
        arguments: Vec::new(),
        environment: Vec::new(),
        verify_warning_dialog: false,
    };
    launch_smoke_request(&request)
}

pub(crate) fn launch_smoke_request(request: &SmokeRequest) -> Result<Vec<String>, String> {
    let desktop_notes = crate::desktop::prepare_smoke(&request.target)?;
    let executable = &request.executable;
    let screenshot = &request.screenshot;
    let report_path = &request.report;
    let mut command = Command::new(executable);
    command
        .current_dir(&request.working_directory)
        .args(&request.arguments)
        .envs(request.environment.iter().map(|(key, value)| (key, value)))
        .env_remove("NALAR_SMOKE_SHOW_WARNING")
        .env("NALAR_SMOKE_SCREENSHOT", screenshot)
        .env("NALAR_SMOKE_REPORT", report_path)
        .env("NALAR_SMOKE_TIMEOUT_MS", "15000")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if request.verify_warning_dialog {
        command.env("NALAR_SMOKE_SHOW_WARNING", "1");
    }
    let started = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot launch {}: {error}", executable.display()))?;
    // The hosted ARM64 shell can raise Start after the initial preparation. This host-side monitor
    // runs during warning automation, WaitForInputIdle and capture; Drop joins it on every error.
    let monitor = crate::desktop::monitor_smoke(&request.target);
    let monitor_active = monitor.is_some();
    let mut warning_notes = Vec::new();
    if request.verify_warning_dialog {
        match crate::desktop::wait_for_warning(child.id(), STARTUP_TIMEOUT) {
            Ok(note) => {
                warning_notes.push(note);
                warning_notes.push(
                    "fallback startup timing includes dialog automation and is not a baseline sample"
                        .to_string(),
                );
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        }
    }
    let startup_elapsed = match startup::measure(child.id(), started, STARTUP_TIMEOUT) {
        Ok(elapsed) => elapsed,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
    };
    let status = loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("cannot query Nalar.exe: {error}"))?
        {
            break status;
        }
        if started.elapsed() >= SMOKE_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "Nalar.exe exceeded {} seconds",
                SMOKE_TIMEOUT.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let monitor_notes = match monitor {
        Some(monitor) => monitor
            .finish()
            .map_err(|error| format!("{error}; hosted preparation notes={desktop_notes:?}"))?,
        None => Vec::new(),
    };
    let process_wall = started.elapsed();
    let report_bytes = std::fs::read(report_path).map_err(|error| {
        format!("Nalar.exe exited with {status}, but smoke report is unavailable: {error}")
    })?;
    let report: Value = serde_json::from_slice(&report_bytes)
        .map_err(|error| format!("invalid smoke report: {error}"))?;
    if let Err(error) = validate_smoke_report(&report, &request.target, status.success()) {
        return Err(format!(
            "hosted preparation notes={desktop_notes:?}; monitor_active={monitor_active}; monitor notes={monitor_notes:?}; {error}"
        ));
    }
    let png =
        std::fs::read(screenshot).map_err(|error| format!("cannot read screenshot: {error}"))?;
    let image =
        decode_nalar_png(&png).map_err(|error| format!("invalid screenshot PNG: {error}"))?;
    validate_screenshot(&report, &image, png.len())?;
    let binary = std::fs::read(executable)
        .map_err(|error| format!("cannot read {}: {error}", executable.display()))?;
    let binary_hash = sha256_hex(&binary);
    let runner = if github::in_actions() {
        startup::HOSTED_RUNNER
    } else {
        startup::LOCAL_RUNNER
    };
    let startup_path = &request.startup;
    let evidence = startup::write(
        startup_path,
        startup::Measurement {
            target: &request.target,
            profile: &request.profile,
            runner,
            startup: startup_elapsed,
            process_wall,
            binary_bytes: binary.len(),
            sha256: &binary_hash,
        },
    )?;
    let mut notes = desktop_notes;
    notes.extend(warning_notes);
    notes.extend(monitor_notes);
    notes.extend([
        format!("Nalar.exe exited cleanly with {status}"),
        format!(
            "screen capture {}x{}, {} colours, agreement {:.3}",
            image.width(),
            image.height(),
            image_color_count(&image),
            report["agreement"].as_f64().unwrap_or(0.0)
        ),
        format!(
            "startup {} ms ({} us; {}; {}; {}); artifact: {}",
            startup::milliseconds(evidence.startup_us),
            evidence.startup_us,
            startup::METRIC,
            evidence.profile,
            evidence.runner,
            startup_path.display()
        ),
        format!("startup metric limits: {}", startup::LIMITATIONS),
        format!("screenshot: {}", screenshot.display()),
        format!("smoke report: {}", report_path.display()),
    ]);
    Ok(notes)
}

fn validate_smoke_report(
    report: &Value,
    target: &str,
    process_success: bool,
) -> Result<(), String> {
    if !process_success {
        return Err(format!("Nalar.exe did not exit successfully: {report}"));
    }
    let expected_arch = if target.starts_with("aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let checks = [
        (
            report["status"].as_str() == Some("success"),
            "status is not success",
        ),
        (
            report["clean_close"].as_bool() == Some(true),
            "clean_close is not true",
        ),
        (
            report["destroyed"].as_bool() == Some(true),
            "window was not destroyed",
        ),
        (
            report["exit_code"].as_i64() == Some(0),
            "reported exit code is not zero",
        ),
        (
            report["visible"].as_bool() == Some(true),
            "window was not visible",
        ),
        (
            report["iconic"].as_bool() == Some(false),
            "window was iconic",
        ),
        (
            report["capture"].as_str() == Some("screen-client"),
            "capture was not from the screen client",
        ),
        (
            report["arch"].as_str() == Some(expected_arch),
            "architecture differs from the target",
        ),
        (
            report["agreement"]
                .as_f64()
                .is_some_and(|value| value >= MINIMUM_AGREEMENT),
            "pixel agreement is too low",
        ),
        (
            report["colors"].as_u64().is_some_and(|value| value >= 8),
            "too few capture colours",
        ),
    ];
    for (passed, message) in checks {
        if !passed {
            return Err(format!(
                "smoke report check failed: {message}; report={report}"
            ));
        }
    }
    Ok(())
}

fn validate_screenshot(report: &Value, image: &RasterImage, byte_len: usize) -> Result<(), String> {
    let width = report["width"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok());
    let height = report["height"]
        .as_u64()
        .and_then(|value| u32::try_from(value).ok());
    if width != Some(image.width()) || height != Some(image.height()) {
        return Err("screenshot dimensions differ from smoke report".to_string());
    }
    if report["screenshot_bytes"].as_u64() != Some(byte_len as u64) {
        return Err("screenshot byte length differs from smoke report".to_string());
    }
    if image_color_count(image) < 8 {
        return Err("decoded screenshot has too few colours".to_string());
    }
    Ok(())
}

fn image_color_count(image: &RasterImage) -> usize {
    image
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .len()
}

fn expected_numeric_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let core = version.split(['-', '+']).next().unwrap_or(version);
    format!("{core}.0")
}

fn contains_utf16(data: &[u8], text: &str) -> bool {
    let needle: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    !needle.is_empty() && data.windows(needle.len()).any(|window| window == needle)
}

fn read_u16(data: &[u8], at: usize) -> Result<u16, String> {
    let bytes = data
        .get(at..at + 2)
        .ok_or_else(|| "truncated 16-bit resource value".to_string())?;
    Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
}

pub(crate) fn host_target() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        TARGETS[1]
    } else {
        TARGETS[0]
    }
}

fn run_step(
    name: &'static str,
    command: impl Into<String>,
    run: impl FnOnce() -> Result<Vec<String>, String>,
) -> Step {
    let start = Instant::now();
    let command = command.into();
    match run() {
        Ok(notes) => Step {
            name,
            command,
            success: true,
            duration: start.elapsed(),
            findings: Vec::new(),
            notes,
            tail: Vec::new(),
        },
        Err(message) => Step {
            name,
            command,
            success: false,
            duration: start.elapsed(),
            findings: vec![Finding {
                level: Level::Error,
                tool: name,
                code: None,
                message: message.clone(),
                file: None,
                line: None,
            }],
            notes: Vec::new(),
            tail: vec![message],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exe_options_and_rejects_unknown_targets() {
        let options = Options::parse(&[
            "--target",
            "aarch64-pc-windows-msvc",
            "--release",
            "--smoke",
        ])
        .expect("valid options");
        assert_eq!(options.target, TARGETS[1]);
        assert!(options.release && options.smoke);
        assert_eq!(
            Options::parse(&["--target=x86_64-pc-windows-msvc"])
                .expect("equals target")
                .target,
            TARGETS[0]
        );
        assert!(Options::parse(&["--target", "x86_64-unknown-linux-gnu"]).is_err());
        assert!(Options::parse(&["--unknown"]).is_err());
        assert!(Options::parse(&["--target"]).is_err());
    }

    #[test]
    fn hashes_the_standard_abc_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn finds_utf16_version_strings_and_png_dimensions() {
        let text: Vec<u8> = "Nalar.exe"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        assert!(contains_utf16(&text, "Nalar.exe"));
        assert!(!contains_utf16(&text, "Other"));
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&13_u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&256_u32.to_be_bytes());
        png.extend_from_slice(&128_u32.to_be_bytes());
        assert_eq!(png_dimensions(&png).expect("PNG dimensions"), (256, 128));
        assert!(png_dimensions(b"not a png").is_err());
    }

    #[test]
    fn icon_group_must_reference_the_same_png_dimensions_and_bytes() {
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend_from_slice(&13_u32.to_be_bytes());
        png.extend_from_slice(b"IHDR");
        png.extend_from_slice(&16_u32.to_be_bytes());
        png.extend_from_slice(&16_u32.to_be_bytes());
        let icon = purity::exe::Resource {
            kind: Some(pe::RT_ICON),
            name: Some(7),
            language: Some(0),
            content: &png,
        };
        let icons = [&icon];
        let mut data = vec![0, 0, 1, 0, 1, 0];
        data.extend_from_slice(&[16, 16, 0, 0]);
        data.extend_from_slice(&1_u16.to_le_bytes());
        data.extend_from_slice(&32_u16.to_le_bytes());
        data.extend_from_slice(&(png.len() as u32).to_le_bytes());
        data.extend_from_slice(&7_u16.to_le_bytes());
        let group = purity::exe::Resource {
            kind: Some(pe::RT_GROUP_ICON),
            name: Some(1),
            language: Some(0),
            content: &data,
        };
        let summary = inspect_icon_group(&group, &icons).expect("valid icon group");
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0]["id"], json!(7));
        assert_eq!(summary[0]["width"], json!(16));
        assert!(inspect_icon_group(&group, &[]).is_err());
    }

    #[test]
    fn smoke_report_must_prove_a_clean_visible_exit() {
        let report = json!({
            "status": "success",
            "clean_close": true,
            "destroyed": true,
            "exit_code": 0,
            "visible": true,
            "iconic": false,
            "capture": "screen-client",
            "arch": "x86_64",
            "agreement": 0.99,
            "colors": 20
        });
        assert!(validate_smoke_report(&report, TARGETS[0], true).is_ok());
        assert!(validate_smoke_report(&report, TARGETS[0], false).is_err());
        let mut hidden = report.clone();
        hidden["visible"] = json!(false);
        assert!(validate_smoke_report(&hidden, TARGETS[0], true).is_err());
    }
}
