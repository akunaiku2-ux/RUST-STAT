//! `cargo xtask portable`: assemble, independently inspect, extract, and launch the D.7 package.
//!
//! The zip crate writes the archive; the separate miniz-based `purity pkg` reader checks its
//! central directory, entry names, order and exact bytes. No installer or extracted script is used.
//! Four real launches then verify marker, argument, standard, and fallback data-location behavior.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use serde_json::{Value, json};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::ci;
use crate::exe::{self, SmokeRequest};
use crate::purity::pkg;
use crate::report::{self, Finding, Level, Step};

const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];
const ENTRY_NAMES: [&str; 5] = [
    "Nalar.exe",
    "portable.mode",
    "LICENSE",
    "THIRD_PARTY_LICENSES.txt",
    "README-portable.txt",
];
const USAGE: &str = "usage: cargo xtask portable --target <windows-triple> --channel <nightly|development> [--profile <debug|release>] [--exe <file>] [--notices <file>] [--output-dir <dir>]";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Channel {
    Nightly,
    Development,
}

impl Channel {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "nightly" => Ok(Self::Nightly),
            "development" => Ok(Self::Development),
            _ => Err(format!("unsupported package channel `{value}`")),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Nightly => "nightly",
            Self::Development => "development",
        }
    }
}

#[derive(Debug)]
struct Options {
    target: String,
    channel: Channel,
    executable: PathBuf,
    notices: PathBuf,
    output: PathBuf,
    profile: String,
}

impl Options {
    fn parse(args: &[&str], root: &Path) -> Result<Self, String> {
        let mut target = None;
        let mut channel = None;
        let mut executable = None;
        let mut notices = None;
        let mut output = None;
        let mut profile = None;
        let mut arguments = args.iter();
        while let Some(argument) = arguments.next() {
            let value = arguments
                .next()
                .ok_or_else(|| format!("{argument} needs a value"))?;
            match *argument {
                "--target" => target = Some((*value).to_string()),
                "--channel" => channel = Some(Channel::parse(value)?),
                "--exe" => executable = Some(PathBuf::from(value)),
                "--notices" => notices = Some(PathBuf::from(value)),
                "--output-dir" => output = Some(PathBuf::from(value)),
                "--profile" => profile = Some((*value).to_string()),
                _ => {
                    return Err(format!(
                        "unknown `cargo xtask portable` argument: {argument}"
                    ));
                }
            }
        }
        let target = target.ok_or_else(|| USAGE.to_string())?;
        if !TARGETS.contains(&target.as_str()) {
            return Err(format!(
                "unsupported target {target}; expected one of {}",
                TARGETS.join(", ")
            ));
        }
        let channel = channel.ok_or_else(|| USAGE.to_string())?;
        let profile = profile.unwrap_or_else(|| {
            match channel {
                Channel::Nightly => "release",
                Channel::Development => "debug",
            }
            .to_string()
        });
        if !matches!(profile.as_str(), "debug" | "release") {
            return Err(format!("unsupported package profile `{profile}`"));
        }
        let dist = root.join("target/dist").join(&target);
        Ok(Self {
            executable: executable.unwrap_or_else(|| dist.join("Nalar.exe")),
            notices: notices.unwrap_or_else(|| dist.join("THIRD_PARTY_LICENSES.txt")),
            output: output.unwrap_or(dist),
            target,
            channel,
            profile,
        })
    }

    fn stem(&self) -> String {
        package_stem(self.channel, &self.target)
    }
}

fn target_architecture(target: &str) -> &'static str {
    if target.starts_with("aarch64") {
        "arm64"
    } else {
        "x64"
    }
}

fn package_stem(channel: Channel, target: &str) -> String {
    format!(
        "Nalar-{}-win-{}",
        channel.as_str(),
        target_architecture(target)
    )
}

/// Canonical Nightly asset stem shared with assembly and public-download verification.
pub(crate) fn nightly_stem(target: &str) -> Result<String, String> {
    if !TARGETS.contains(&target) {
        return Err(format!("unsupported Nightly target {target}"));
    }
    Ok(package_stem(Channel::Nightly, target))
}

pub(crate) fn nightly_architecture(target: &str) -> Result<&'static str, String> {
    if !TARGETS.contains(&target) {
        return Err(format!("unsupported Nightly target {target}"));
    }
    Ok(target_architecture(target))
}

pub fn run(args: &[&str]) -> Result<ExitCode, String> {
    let root = ci::workspace_root();
    let options = Options::parse(args, &root)?;
    let step = package_step(&root, &options);
    Ok(report::publish("portable", &[step]))
}

/// Verifies an already downloaded canonical EXE/ZIP pair without rewriting either artifact.
pub(crate) fn verify_downloaded(
    root: &Path,
    target: &str,
    directory: &Path,
) -> Result<Vec<String>, String> {
    if !TARGETS.contains(&target) {
        return Err(format!("unsupported downloaded target {target}"));
    }
    let stem = package_stem(Channel::Nightly, target);
    let options = Options {
        target: target.to_string(),
        channel: Channel::Nightly,
        executable: directory.join(format!("{stem}.exe")),
        notices: directory.join("THIRD_PARTY_LICENSES.txt"),
        output: directory.to_path_buf(),
        profile: "release".to_string(),
    };
    verify_acceptance(root, &options)
}

fn package_step(root: &Path, options: &Options) -> Step {
    let started = Instant::now();
    let result = write_and_verify(root, options).and_then(|mut notes| {
        notes.extend(verify_acceptance(root, options)?);
        Ok(notes)
    });
    let (success, findings, notes, tail) = match result {
        Ok(notes) => (true, Vec::new(), notes, Vec::new()),
        Err(message) => (
            false,
            vec![Finding {
                level: Level::Error,
                tool: "portable",
                code: None,
                message: message.clone(),
                file: None,
                line: None,
            }],
            Vec::new(),
            vec![message],
        ),
    };
    Step {
        name: "portable package, independent reader, and four clean launches",
        command: format!(
            "cargo xtask portable --target {} --channel {}",
            options.target,
            options.channel.as_str()
        ),
        success,
        duration: started.elapsed(),
        findings,
        notes,
        tail,
    }
}

fn write_and_verify(root: &Path, options: &Options) -> Result<Vec<String>, String> {
    let inputs = Inputs::read(root, options)?;
    let stem = options.stem();
    let executable_path = options.output.join(format!("{stem}.exe"));
    let archive_path = options.output.join(format!("{stem}-portable.zip"));
    std::fs::create_dir_all(&options.output).map_err(|error| {
        format!(
            "cannot create package directory {}: {error}",
            options.output.display()
        )
    })?;
    std::fs::write(&executable_path, &inputs.executable)
        .map_err(|error| format!("cannot write {}: {error}", executable_path.display()))?;
    write_archive(&archive_path, &inputs.entries())?;

    // This read deliberately does not use zip::ZipArchive. It parses the central directory and
    // decompresses with miniz_oxide through the pre-existing independent purity reader.
    let found = pkg::read_entries(&archive_path)?;
    let expected: Vec<(String, Vec<u8>)> = inputs
        .entries()
        .into_iter()
        .map(|(name, bytes)| (name.to_string(), bytes.to_vec()))
        .collect();
    if found != expected {
        return Err(format!(
            "independent reader returned different entries or bytes for {}",
            archive_path.display()
        ));
    }
    let check = pkg::check(&archive_path)?;
    if !check.findings.is_empty() {
        let messages = check
            .findings
            .iter()
            .map(|finding| finding.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!(
            "purity pkg rejected {}: {messages}",
            archive_path.display()
        ));
    }
    if std::fs::read(&executable_path).map_err(|error| error.to_string())? != inputs.executable {
        return Err("standalone executable differs from the executable inside the ZIP".to_string());
    }
    Ok(vec![
        format!(
            "standalone: {} ({} bytes)",
            executable_path.display(),
            inputs.executable.len()
        ),
        format!(
            "ZIP: {} ({} bytes)",
            archive_path.display(),
            std::fs::metadata(&archive_path)
                .map_err(|error| error.to_string())?
                .len()
        ),
        "independent reader: exact five entries, stable order, empty marker and identical bytes"
            .to_string(),
    ])
}

struct Launch {
    name: &'static str,
    executable: PathBuf,
    arguments: Vec<OsString>,
    requested: &'static str,
    active: &'static str,
    settings: PathBuf,
    local: PathBuf,
    allowed: Vec<PathBuf>,
    fallback: bool,
}

/// Materializes the ZIP through the independent reader, then exercises marker, argument,
/// standard, and real write-fallback launches. Every launch has a fresh directory and decoy
/// standard roots. Filesystem snapshots include harness-independent application writes; smoke
/// evidence is deliberately placed inside the already-selected active data stores.
fn verify_acceptance(root: &Path, options: &Options) -> Result<Vec<String>, String> {
    if !cfg!(windows) {
        return Err("portable launch acceptance requires a Windows host".to_string());
    }
    if options.target != exe::host_target() {
        return Err(format!(
            "portable launch target {} does not match host {}",
            options.target,
            exe::host_target()
        ));
    }
    let scratch = root
        .join("target/portable-acceptance")
        .join(&options.target);
    let evidence = root.join("target/portable-evidence").join(&options.target);
    if scratch.exists() {
        std::fs::remove_dir_all(&scratch)
            .map_err(|error| format!("cannot clean {}: {error}", scratch.display()))?;
    }
    if evidence.exists() {
        std::fs::remove_dir_all(&evidence)
            .map_err(|error| format!("cannot clean {}: {error}", evidence.display()))?;
    }
    std::fs::create_dir_all(&scratch)
        .and_then(|()| std::fs::create_dir_all(&evidence))
        .map_err(|error| format!("cannot create acceptance directories: {error}"))?;

    let archive = options
        .output
        .join(format!("{}-portable.zip", options.stem()));
    let entries = pkg::read_entries(&archive)?;
    let expected_names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
    if expected_names.as_slice() != ENTRY_NAMES.as_slice() {
        return Err(format!(
            "clean extraction refused non-canonical entries: {expected_names:?}"
        ));
    }
    let package = scratch.join("marker");
    std::fs::create_dir_all(&package).map_err(|error| error.to_string())?;
    for (name, bytes) in &entries {
        // Names were compared with the fixed flat list above, so none can escape this directory.
        let path = package.join(name);
        std::fs::write(&path, bytes)
            .map_err(|error| format!("cannot extract {}: {error}", path.display()))?;
        if std::fs::read(&path)
            .map_err(|error| error.to_string())?
            .as_slice()
            != bytes.as_slice()
        {
            return Err(format!("clean extraction changed {name}"));
        }
    }
    let package_check = pkg::check(&package)?;
    if !package_check.findings.is_empty() {
        return Err(format!(
            "cleanly extracted package failed purity: {:?}",
            package_check.findings
        ));
    }
    let standalone = options.output.join(format!("{}.exe", options.stem()));
    let standalone_bytes = std::fs::read(&standalone)
        .map_err(|error| format!("cannot read standalone EXE: {error}"))?;
    if entries[0].1.as_slice() != standalone_bytes.as_slice() {
        return Err("standalone and packaged EXE bytes differ before launch".to_string());
    }

    let argument_dir = scratch.join("argument");
    let standard_dir = scratch.join("standard");
    let fallback_dir = scratch.join("fallback");
    for directory in [&argument_dir, &standard_dir, &fallback_dir] {
        std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        std::fs::write(directory.join("Nalar.exe"), &standalone_bytes)
            .map_err(|error| error.to_string())?;
    }
    // A regular file where NalarData must be a directory fails on every Windows privilege level.
    // This is a real write obstruction, not an ACL/read-only simulation.
    std::fs::write(
        fallback_dir.join("NalarData"),
        b"intentional non-directory obstruction",
    )
    .map_err(|error| error.to_string())?;

    let mut launches = Vec::new();
    for (name, directory, arguments, requested, active, fallback) in [
        (
            "marker",
            package.clone(),
            Vec::new(),
            "portable",
            "portable",
            false,
        ),
        (
            "argument",
            argument_dir,
            vec![OsString::from("--portable")],
            "portable",
            "portable",
            false,
        ),
        (
            "standard",
            standard_dir,
            Vec::new(),
            "standard",
            "standard",
            false,
        ),
        (
            "fallback",
            fallback_dir,
            vec![OsString::from("--portable")],
            "portable",
            "standard",
            true,
        ),
    ] {
        let roaming = scratch.join(format!("{name}-roaming"));
        let local = scratch.join(format!("{name}-local"));
        std::fs::create_dir_all(&roaming)
            .and_then(|()| std::fs::create_dir_all(&local))
            .map_err(|error| error.to_string())?;
        let standard_settings = roaming.join("Nalar");
        let standard_local = local.join("Nalar");
        let portable_root = directory.join("NalarData");
        let (settings, local, allowed) = if active == "portable" {
            (
                portable_root.join("settings"),
                portable_root.join("local"),
                vec![portable_root],
            )
        } else {
            (
                standard_settings.clone(),
                standard_local.clone(),
                vec![standard_settings, standard_local],
            )
        };
        launches.push(Launch {
            name,
            executable: directory.join("Nalar.exe"),
            arguments,
            requested,
            active,
            settings,
            local,
            allowed,
            fallback,
        });
    }

    let mut notes = vec![
        format!(
            "clean extraction: {} (exact five entries)",
            package.display()
        ),
        "fallback obstruction: a regular file named NalarData; not an ACL/read-only test"
            .to_string(),
    ];
    for launch in &launches {
        notes.extend(run_launch(&scratch, &evidence, launch, &options.profile)?);
    }
    if std::fs::read(package.join("Nalar.exe"))
        .map_err(|error| error.to_string())?
        .as_slice()
        != standalone_bytes.as_slice()
        || std::fs::read(options.output.join(format!("{}.exe", options.stem())))
            .map_err(|error| error.to_string())?
            .as_slice()
            != standalone_bytes.as_slice()
    {
        return Err("standalone or packaged EXE changed during acceptance".to_string());
    }
    if std::fs::metadata(package.join("portable.mode"))
        .map_err(|error| error.to_string())?
        .len()
        != 0
    {
        return Err("portable marker changed during acceptance".to_string());
    }
    notes.push("standalone and clean-extracted EXE bytes still match after all launches".into());
    Ok(notes)
}

fn run_launch(
    scratch: &Path,
    evidence: &Path,
    launch: &Launch,
    profile: &str,
) -> Result<Vec<String>, String> {
    let roaming = scratch.join(format!("{}-roaming", launch.name));
    let local = scratch.join(format!("{}-local", launch.name));
    let working = scratch.join(format!("{}-cwd", launch.name));
    let temporary = scratch.join(format!("{}-temp", launch.name));
    std::fs::create_dir_all(&working)
        .and_then(|()| std::fs::create_dir_all(&temporary))
        .map_err(|error| error.to_string())?;
    let report = launch.settings.join("smoke.json");
    let screenshot = launch.settings.join("smoke.png");
    let startup = launch.settings.join("startup.json");
    let environment = vec![
        (OsString::from("APPDATA"), roaming.into_os_string()),
        (OsString::from("LOCALAPPDATA"), local.into_os_string()),
        (OsString::from("TEMP"), temporary.clone().into_os_string()),
        (OsString::from("TMP"), temporary.into_os_string()),
    ];
    let request = SmokeRequest {
        executable: launch.executable.clone(),
        working_directory: working,
        report,
        screenshot,
        startup,
        target: exe::host_target().to_string(),
        profile: profile.to_string(),
        arguments: launch.arguments.clone(),
        environment,
        verify_warning_dialog: launch.fallback,
    };
    let before = snapshot(scratch)?;
    let launched = exe::launch_smoke_request(&request);
    let after = snapshot(scratch)?;
    write_snapshot(evidence, launch.name, "before", &before)?;
    write_snapshot(evidence, launch.name, "after", &after)?;
    let changed = changed_paths(&before, &after);
    write_changes(evidence, launch.name, &changed)?;
    let launch_notes = match launched {
        Ok(notes) => notes,
        Err(error) => {
            return Err(format!(
                "{} launch failed: {error}; changed paths: {changed:?}",
                launch.name
            ));
        }
    };
    validate_changes(scratch, launch, &before, &after, &changed)?;
    validate_runtime(launch, &request.report)?;
    let mut notes = launch_notes;
    notes.extend([
        format!(
            "{}: requested={}, active={}, settings={}, local={}",
            launch.name,
            launch.requested,
            launch.active,
            launch.settings.display(),
            launch.local.display()
        ),
        format!(
            "{}: before/after acceptance-root changes={} (all within selected data): {:?}",
            launch.name,
            changed.len(),
            changed
        ),
        format!(
            "{}: snapshots {}/before.json and after.json",
            launch.name,
            evidence.join(launch.name).display()
        ),
    ]);
    if launch.fallback {
        notes.push(format!(
            "{}: visible fallback dialog observed and closed; active runtime reports standard mode",
            launch.name
        ));
    }
    Ok(notes)
}

fn snapshot(root: &Path) -> Result<BTreeMap<String, Value>, String> {
    fn visit(
        root: &Path,
        directory: &Path,
        entries: &mut BTreeMap<String, Value>,
    ) -> Result<(), String> {
        for item in std::fs::read_dir(directory)
            .map_err(|error| format!("cannot snapshot {}: {error}", directory.display()))?
        {
            let item = item.map_err(|error| error.to_string())?;
            let path = item.path();
            let relative = snapshot_key(root, &path)?;
            let metadata = std::fs::symlink_metadata(&path)
                .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
            if metadata.file_type().is_symlink() {
                return Err(format!("snapshot refuses symbolic link {}", path.display()));
            }
            if metadata.is_dir() {
                entries.insert(relative, json!({"kind": "directory"}));
                visit(root, &path, entries)?;
            } else if metadata.is_file() {
                let bytes = std::fs::read(&path)
                    .map_err(|error| format!("cannot hash {}: {error}", path.display()))?;
                entries.insert(
                    relative,
                    json!({
                        "kind": "file",
                        "bytes": bytes.len(),
                        "sha256": exe::sha256_hex(&bytes),
                    }),
                );
            } else {
                return Err(format!("snapshot refuses special file {}", path.display()));
            }
        }
        Ok(())
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries)?;
    Ok(entries)
}

fn snapshot_key(root: &Path, path: &Path) -> Result<String, String> {
    let relative = path.strip_prefix(root).map_err(|error| {
        format!(
            "cannot make {} relative to {}: {error}",
            path.display(),
            root.display()
        )
    })?;
    let mut parts = Vec::new();
    for component in relative.components() {
        let std::path::Component::Normal(part) = component else {
            return Err(format!(
                "snapshot path {} is not a normal relative path",
                path.display()
            ));
        };
        parts.push(part.to_string_lossy().into_owned());
    }
    if parts.is_empty() {
        return Err(format!(
            "snapshot path {} is the acceptance root",
            path.display()
        ));
    }
    Ok(parts.join("/"))
}

fn changed_paths(before: &BTreeMap<String, Value>, after: &BTreeMap<String, Value>) -> Vec<String> {
    before
        .keys()
        .chain(after.keys())
        .filter(|path| before.get(*path) != after.get(*path))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn validate_changes(
    scratch: &Path,
    launch: &Launch,
    before: &BTreeMap<String, Value>,
    after: &BTreeMap<String, Value>,
    changed: &[String],
) -> Result<(), String> {
    for path in changed {
        let relative = Path::new(path);
        if relative.is_absolute()
            || relative
                .components()
                .any(|component| !matches!(component, std::path::Component::Normal(_)))
        {
            return Err(format!(
                "{} returned unsafe snapshot path {path:?}",
                launch.name
            ));
        }
        let absolute = scratch.join(relative);
        if !launch
            .allowed
            .iter()
            .any(|root| absolute == *root || absolute.starts_with(root))
        {
            return Err(format!(
                "{} wrote outside selected data: {}; allowed={:?}",
                launch.name,
                absolute.display(),
                launch.allowed
            ));
        }
    }
    for directory in [&launch.settings, &launch.local] {
        let path = directory.join("runtime.json");
        let key = snapshot_key(scratch, &path)?;
        if before.get(&key) == after.get(&key) || !after.contains_key(&key) {
            return Err(format!(
                "{} did not create/change {}",
                launch.name,
                path.display()
            ));
        }
    }
    Ok(())
}

fn validate_runtime(launch: &Launch, smoke_path: &Path) -> Result<(), String> {
    let smoke: Value = serde_json::from_slice(
        &std::fs::read(smoke_path).map_err(|error| format!("cannot read smoke report: {error}"))?,
    )
    .map_err(|error| format!("invalid smoke report: {error}"))?;
    let data = &smoke["data"];
    validate_runtime_value(launch, data, &launch.executable)?;
    match (launch.fallback, data["fallback_warning"].as_str()) {
        (true, Some(warning)) if warning.contains("fell back to standard mode") => {}
        (false, None) if data["fallback_warning"].is_null() => {}
        _ => {
            return Err(format!(
                "{} has incorrect fallback_warning: {}",
                launch.name, data["fallback_warning"]
            ));
        }
    }
    for (directory, store) in [(&launch.settings, "settings"), (&launch.local, "local")] {
        let path = directory.join("runtime.json");
        let runtime: Value = serde_json::from_slice(
            &std::fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?,
        )
        .map_err(|error| format!("invalid {}: {error}", path.display()))?;
        if runtime["store"] != json!(store) {
            return Err(format!(
                "{} has wrong store in {}",
                launch.name,
                path.display()
            ));
        }
        validate_runtime_value(launch, &runtime, &launch.executable)?;
    }
    Ok(())
}

fn validate_runtime_value(launch: &Launch, value: &Value, executable: &Path) -> Result<(), String> {
    if value["requested_mode"] != json!(launch.requested)
        || value["active_mode"] != json!(launch.active)
    {
        return Err(format!("{} runtime mode mismatch: {}", launch.name, value));
    }
    for (key, expected) in [
        ("settings_dir", &launch.settings),
        ("local_dir", &launch.local),
    ] {
        let reported = value[key]
            .as_str()
            .ok_or_else(|| format!("{} runtime lacks {key}", launch.name))?;
        if !same_existing_path(Path::new(reported), expected)? {
            return Err(format!(
                "{} reports {key}={reported:?}, expected {}",
                launch.name,
                expected.display()
            ));
        }
    }
    let reported = value["executable"]
        .as_str()
        .ok_or_else(|| format!("{} runtime lacks executable", launch.name))?;
    if !same_existing_path(Path::new(reported), executable)? {
        return Err(format!("{} runtime executable mismatch", launch.name));
    }
    Ok(())
}

fn same_existing_path(reported: &Path, expected: &Path) -> Result<bool, String> {
    let reported = std::fs::canonicalize(reported).map_err(|error| {
        format!(
            "cannot canonicalize reported {}: {error}",
            reported.display()
        )
    })?;
    let expected = std::fs::canonicalize(expected).map_err(|error| {
        format!(
            "cannot canonicalize expected {}: {error}",
            expected.display()
        )
    })?;
    Ok(reported == expected)
}

fn write_snapshot(
    evidence: &Path,
    launch: &str,
    phase: &str,
    entries: &BTreeMap<String, Value>,
) -> Result<(), String> {
    let directory = evidence.join(launch);
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let path = directory.join(format!("{phase}.json"));
    let bytes = serde_json::to_vec_pretty(&json!({"entries": entries}))
        .map_err(|error| error.to_string())?;
    std::fs::write(&path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn write_changes(evidence: &Path, launch: &str, changed: &[String]) -> Result<(), String> {
    let path = evidence.join(launch).join("changes.json");
    let bytes = serde_json::to_vec_pretty(&json!({"changed": changed}))
        .map_err(|error| error.to_string())?;
    std::fs::write(&path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

struct Inputs {
    executable: Vec<u8>,
    license: Vec<u8>,
    notices: Vec<u8>,
    readme: Vec<u8>,
}

impl Inputs {
    fn read(root: &Path, options: &Options) -> Result<Self, String> {
        let read = |path: &Path| {
            std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
        };
        let inputs = Self {
            executable: read(&options.executable)?,
            license: read(&root.join("LICENSE"))?,
            notices: read(&options.notices)?,
            readme: readme().as_bytes().to_vec(),
        };
        if !inputs.executable.starts_with(b"MZ") {
            return Err(format!(
                "{} is not a Windows PE executable",
                options.executable.display()
            ));
        }
        let notices = std::str::from_utf8(&inputs.notices)
            .map_err(|error| format!("third-party notices are not UTF-8: {error}"))?;
        validate_notices(notices)?;
        Ok(inputs)
    }

    fn entries(&self) -> Vec<(&str, &[u8])> {
        vec![
            (ENTRY_NAMES[0], &self.executable),
            (ENTRY_NAMES[1], b""),
            (ENTRY_NAMES[2], &self.license),
            (ENTRY_NAMES[3], &self.notices),
            (ENTRY_NAMES[4], &self.readme),
        ]
    }
}

pub(crate) fn validate_notices(notices: &str) -> Result<(), String> {
    for required in [
        "Fluent System Icons",
        "Inter wordmark outlines",
        "MIT License",
        "SIL OPEN FONT LICENSE Version 1.1",
        "acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331",
        "353b61b9f4430d5f420d56605a6e7993e0941470",
    ] {
        if !notices.contains(required) {
            return Err(format!("third-party notices lack `{required}`"));
        }
    }
    let uppercase = notices.to_ascii_uppercase();
    for placeholder in [
        "TODO",
        "TBD",
        "PLACEHOLDER",
        "LICENSE UNKNOWN",
        "LICENSE: UNKNOWN",
    ] {
        if uppercase.contains(placeholder) {
            return Err(format!(
                "third-party notices contain placeholder `{placeholder}`"
            ));
        }
    }
    Ok(())
}

fn write_archive(path: &Path, entries: &[(&str, &[u8])]) -> Result<(), String> {
    if entries.len() != ENTRY_NAMES.len()
        || !entries
            .iter()
            .map(|(name, _)| *name)
            .eq(ENTRY_NAMES.iter().copied())
    {
        return Err(
            "portable writer requires the exact five D.7 entries in canonical order".to_string(),
        );
    }
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(9))
        .last_modified_time(DateTime::default())
        .unix_permissions(0o644)
        .large_file(false);
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        archive
            .start_file(*name, options)
            .map_err(|error| format!("cannot start ZIP entry {name}: {error}"))?;
        archive
            .write_all(bytes)
            .map_err(|error| format!("cannot write ZIP entry {name}: {error}"))?;
    }
    let bytes = archive
        .finish()
        .map_err(|error| format!("cannot finish ZIP archive: {error}"))?
        .into_inner();
    std::fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn readme() -> &'static str {
    r#"NALAR NIGHTLY / DEVELOPMENT — PORTABLE WINDOWS HALO
============================================================

INDONESIA

Jalankan Nalar.exe langsung dari folder hasil ekstraksi. Tidak ada installer,
Visual C++ Redistributable, .NET, atau DLL pendamping yang dipasang oleh paket ini.
Berkas portable.mode yang kosong di samping Nalar.exe mengaktifkan mode portabel.
Pada berkas EXE tunggal tanpa penanda, jalankan `Nalar.exe --portable` untuk mode
yang sama. Argumen lain tidak diterima oleh halo saat ini.

Seluruh data aplikasi berada di folder NalarData di samping Nalar.exe. Tanpa
penanda atau argumen tersebut, mode standar memakai %APPDATA%\Nalar untuk
pengaturan dan %LOCALAPPDATA%\Nalar untuk state lokal. Jika NalarData tidak dapat
ditulis, aplikasi menampilkan peringatan dan kembali ke mode standar; periksa
lokasi aktif pada laporan runtime.json.

Untuk menghapus mode portabel, tutup Nalar lalu hapus folder hasil ekstraksi,
termasuk NalarData. Untuk menghapus data mode standar, tutup Nalar lalu hapus
%APPDATA%\Nalar dan %LOCALAPPDATA%\Nalar hanya jika Anda memang ingin menghapus
pengaturan dan data tersebut. Paket ini tidak membuat entri registri.

Cocokkan SHA-256 unduhan dengan SHA256SUMS sebelum menjalankan. Berkas belum
ditandatangani; peringatan SmartScreen harus ditangani sesuai docs/TESTING.md.

ENGLISH

Run Nalar.exe directly from the extracted folder. This package does not install
an installer, Visual C++ Redistributable, .NET, or companion DLLs. The empty
portable.mode file beside Nalar.exe selects portable mode. For a standalone EXE
without that marker, run `Nalar.exe --portable`. Other arguments are not accepted
by the current halo.

All application data stays in NalarData beside Nalar.exe. Without the marker or
argument, standard mode uses %APPDATA%\Nalar for settings and
%LOCALAPPDATA%\Nalar for local state. If NalarData is unwritable, Nalar shows a
clear warning and falls back to standard mode; inspect runtime.json for the
active location.

To remove portable mode, close Nalar and delete the extracted folder, including
NalarData. To remove standard data, close Nalar and delete %APPDATA%\Nalar and
%LOCALAPPDATA%\Nalar only when you intend to erase those settings and data.
This package creates no registry entries.

Verify the download's SHA-256 against SHA256SUMS before running it. The binary
is unsigned; handle SmartScreen warnings according to docs/TESTING.md.

CURRENT SCOPE / CAKUPAN SAAT INI

This is the Windows hello halo, not the completed statistical application.
Settings/About pages, Help diagnostics, statistical methods, installer, winget,
stable releases and code signing remain separate tasks. The window title and
runtime JSON carry the build identity. Full third-party notices are in
THIRD_PARTY_LICENSES.txt; Nalar's Apache-2.0 license is in LICENSE.

Ini adalah halo hello Windows, bukan aplikasi statistik yang sudah lengkap.
Halaman Settings/About, diagnostik Bantuan, metode statistik, installer, winget,
rilis stabil, dan penandatanganan kode tetap menjadi tugas terpisah. Judul jendela
dan JSON runtime memuat identitas build. Notice pihak ketiga lengkap ada di
THIRD_PARTY_LICENSES.txt; lisensi Apache-2.0 Nalar ada di LICENSE.
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("xtask-portable-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch directory");
        root
    }

    fn options(root: &Path) -> Options {
        Options::parse(&["--target", TARGETS[0], "--channel", "nightly"], root)
            .expect("valid options")
    }

    #[test]
    fn parses_canonical_names_and_rejects_ambiguous_requests() {
        let root = scratch("options");
        let options = options(&root);
        assert_eq!(options.stem(), "Nalar-nightly-win-x64");
        assert_eq!(options.profile, "release");
        let debug = Options::parse(
            &[
                "--target",
                TARGETS[0],
                "--channel",
                "nightly",
                "--profile",
                "debug",
            ],
            &root,
        )
        .expect("explicit profile");
        assert_eq!(debug.profile, "debug");
        assert!(Options::parse(&["--target", "linux", "--channel", "nightly"], &root).is_err());
        assert!(Options::parse(&["--target", TARGETS[0]], &root).is_err());
        assert!(Options::parse(&["--target"], &root).is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn writer_is_deterministic_and_independent_reader_returns_exact_bytes() {
        let root = scratch("round-trip");
        let dist = root.join("target/dist").join(TARGETS[0]);
        std::fs::create_dir_all(&dist).expect("dist");
        std::fs::write(root.join("LICENSE"), b"Apache License 2.0").expect("license");
        std::fs::write(dist.join("Nalar.exe"), b"MZ\x90test executable").expect("exe");
        std::fs::write(
            dist.join("THIRD_PARTY_LICENSES.txt"),
            "Fluent System Icons\nacc9fdaa5aa29883ff9acf9b5c944c18d2eb7331\nMIT License\nInter wordmark outlines\n353b61b9f4430d5f420d56605a6e7993e0941470\nSIL OPEN FONT LICENSE Version 1.1",
        )
        .expect("notices");
        let options = options(&root);
        write_and_verify(&root, &options).expect("package round trip");
        let archive = options.output.join("Nalar-nightly-win-x64-portable.zip");
        let first = std::fs::read(&archive).expect("first archive");
        write_and_verify(&root, &options).expect("second package round trip");
        assert_eq!(std::fs::read(&archive).expect("second archive"), first);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn snapshot_rejects_writes_outside_the_selected_data_root() {
        let scratch = Path::new("scratch");
        let data = scratch.join("NalarData");
        let launch = Launch {
            name: "marker",
            executable: scratch.join("Nalar.exe"),
            arguments: Vec::new(),
            requested: "portable",
            active: "portable",
            settings: data.join("settings"),
            local: data.join("local"),
            allowed: vec![data],
            fallback: false,
        };
        let before = BTreeMap::new();
        let mut after = BTreeMap::from([
            (
                "NalarData/settings/runtime.json".to_string(),
                json!({"kind": "file"}),
            ),
            (
                "NalarData/local/runtime.json".to_string(),
                json!({"kind": "file"}),
            ),
        ]);
        let changed = changed_paths(&before, &after);
        assert!(validate_changes(scratch, &launch, &before, &after, &changed).is_ok());
        after.insert(
            "standard-roaming/Nalar/runtime.json".to_string(),
            json!({"kind": "file"}),
        );
        let changed = changed_paths(&before, &after);
        assert!(validate_changes(scratch, &launch, &before, &after, &changed).is_err());
        assert!(
            validate_changes(
                scratch,
                &launch,
                &before,
                &after,
                &["../outside".to_string()]
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_placeholder_or_incomplete_notices() {
        assert!(validate_notices("TODO").is_err());
        assert!(validate_notices("Fluent System Icons").is_err());
    }
}
