//! Verified, dry-run-by-default Nightly assembly and publication.
//!
//! Workflow YAML supplies identity through the environment. Every command checks the checked-out
//! SHA and the triggering CI/guard runs; publication checks them again immediately before mutation.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::git::Repo;
use crate::{ci, exe, github, notices, portable, purity, startup};

const TARGETS: [&str; 2] = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"];
const ARCHITECTURE_ASSETS: [&str; 4] = [
    "Nalar-nightly-win-x64.exe",
    "Nalar-nightly-win-x64-portable.zip",
    "Nalar-nightly-win-arm64.exe",
    "Nalar-nightly-win-arm64-portable.zip",
];
const RELEASE_ASSETS: [&str; 6] = [
    "Nalar-nightly-win-x64.exe",
    "Nalar-nightly-win-x64-portable.zip",
    "Nalar-nightly-win-arm64.exe",
    "Nalar-nightly-win-arm64-portable.zip",
    "SHA256SUMS",
    "BUILD-INFO.txt",
];
const USAGE: &str = "usage: cargo xtask nightly verify | build --target <triple> | assemble | publish | verify-download --target <triple> --expected-dir <target/...> --output-dir <target/nightly-public/...>";

#[derive(Clone, Debug)]
struct Context {
    repository: String,
    server: String,
    sha: String,
    ci_run_id: String,
    ci_run_attempt: String,
    guard_run_id: Option<String>,
    publish: bool,
    build_date: String,
    nightly_run_id: String,
    nightly_run_attempt: String,
    event: String,
}

#[derive(Clone, Debug)]
struct Verification {
    ci_run_url: String,
    guard_run_id: String,
    guard_run_url: String,
}

impl Context {
    fn load() -> Result<Self, String> {
        let repository = required("GITHUB_REPOSITORY")?;
        validate_repository(&repository)?;
        let server = required("GITHUB_SERVER_URL")?;
        if !server.starts_with("https://")
            || server.chars().any(char::is_control)
            || server.chars().any(char::is_whitespace)
        {
            return Err("GITHUB_SERVER_URL must be one HTTPS origin without whitespace".into());
        }
        let sha = required("NALAR_SHA")?;
        validate_sha(&sha)?;
        let build_date = match std::env::var("NALAR_BUILD_DATE") {
            Ok(value) if !value.is_empty() => {
                validate_timestamp(&value)?;
                value
            }
            Ok(_) => utc_now()?,
            Err(std::env::VarError::NotPresent) => utc_now()?,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err("NALAR_BUILD_DATE is not Unicode".into());
            }
        };
        let guard_run_id = match std::env::var("NALAR_GUARD_RUN_ID") {
            Ok(value) if value.is_empty() => None,
            Ok(value) => Some(numeric("NALAR_GUARD_RUN_ID", &value)?),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err("NALAR_GUARD_RUN_ID is not Unicode".into());
            }
        };
        let publish = match std::env::var("NALAR_PUBLISH") {
            Ok(value) if value == "true" => true,
            Ok(value) if value.is_empty() || value == "false" => false,
            Ok(value) => {
                return Err(format!(
                    "NALAR_PUBLISH must be true or false, not {value:?}"
                ));
            }
            Err(std::env::VarError::NotPresent) => false,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err("NALAR_PUBLISH is not Unicode".into());
            }
        };
        let context = Self {
            repository,
            server: server.trim_end_matches('/').to_string(),
            sha,
            ci_run_id: numeric("NALAR_CI_RUN_ID", &required("NALAR_CI_RUN_ID")?)?,
            ci_run_attempt: numeric("NALAR_CI_RUN_ATTEMPT", &required("NALAR_CI_RUN_ATTEMPT")?)?,
            guard_run_id,
            publish,
            build_date,
            nightly_run_id: numeric("GITHUB_RUN_ID", &required("GITHUB_RUN_ID")?)?,
            nightly_run_attempt: numeric("GITHUB_RUN_ATTEMPT", &required("GITHUB_RUN_ATTEMPT")?)?,
            event: required("GITHUB_EVENT_NAME")?,
        };
        // The first verify job exports these values so every architecture uses identical identity.
        github::set_output("build-date", &context.build_date)?;
        Ok(context)
    }

    fn verify(&self, root: &Path) -> Result<Verification, String> {
        self.verify_checkout(root)?;
        let ci_path = format!(
            "repos/{}/actions/runs/{}/attempts/{}",
            self.repository, self.ci_run_id, self.ci_run_attempt
        );
        let ci_run = api_json(&ci_path)?;
        if let Some(problem) = run_problem(&ci_run, self, "ci", &self.ci_run_id) {
            return Err(format!("triggering CI is not eligible: {problem}"));
        }
        let attempt = ci_run["run_attempt"]
            .as_u64()
            .map(|value| value.to_string());
        if attempt.as_deref() != Some(self.ci_run_attempt.as_str()) {
            return Err(format!(
                "triggering CI attempt {} does not match {}",
                attempt.as_deref().unwrap_or("missing"),
                self.ci_run_attempt
            ));
        }
        let guard_run = match &self.guard_run_id {
            Some(id) => {
                let path = format!("repos/{}/actions/runs/{id}", self.repository);
                api_json(&path)?
            }
            None => self.discover_guard()?,
        };
        let guard_id = json_id(&guard_run, "id")?;
        if let Some(problem) = run_problem(&guard_run, self, "ci-guard", &guard_id) {
            return Err(format!("same-SHA guard is not eligible: {problem}"));
        }
        if let Some(expected) = &self.guard_run_id
            && guard_id != *expected
        {
            return Err("guard run ID changed while it was being verified".into());
        }
        Ok(Verification {
            ci_run_url: self.run_url(&self.ci_run_id),
            guard_run_url: self.run_url(&guard_id),
            guard_run_id: guard_id,
        })
    }

    fn verify_checkout(&self, root: &Path) -> Result<(), String> {
        let repo = Repo { root };
        let head = repo.run(&["rev-parse", "HEAD"])?;
        if head.trim() != self.sha {
            return Err(format!(
                "checked-out HEAD {} does not match requested {}",
                head.trim(),
                self.sha
            ));
        }
        let status = repo.run(&["status", "--porcelain"])?;
        if !status.trim().is_empty() {
            return Err(format!(
                "checked-out worktree is not exactly {}: {status}",
                self.sha
            ));
        }
        Ok(())
    }

    fn discover_guard(&self) -> Result<Value, String> {
        let path = format!(
            "repos/{}/actions/workflows/ci-guard.yml/runs?per_page=100",
            self.repository
        );
        let response = api_json(&path)?;
        let runs = response["workflow_runs"]
            .as_array()
            .ok_or_else(|| "guard run list lacks workflow_runs".to_string())?;
        runs.iter()
            .find(|run| {
                let id = run["id"].as_u64().map(|value| value.to_string());
                id.as_deref()
                    .is_some_and(|id| run_problem(run, self, "ci-guard", id).is_none())
            })
            .cloned()
            .ok_or_else(|| {
                format!(
                    "no successful same-SHA ci-guard run found for {}{}",
                    self.sha,
                    if self.publish { " on main push" } else { "" }
                )
            })
    }

    fn write_outputs(&self, verified: &Verification) -> Result<(), String> {
        github::set_output("build-date", &self.build_date)?;
        github::set_output("guard-run-id", &verified.guard_run_id)
    }

    fn run_url(&self, id: &str) -> String {
        format!("{}/{}/actions/runs/{id}", self.server, self.repository)
    }

    fn nightly_run_url(&self) -> String {
        self.run_url(&self.nightly_run_id)
    }

    fn build_environment(&self, target: &str) -> Vec<(String, String)> {
        [
            ("NALAR_BUILD_COMMIT", self.sha.clone()),
            ("NALAR_BUILD_DATE", self.build_date.clone()),
            ("NALAR_BUILD_RUN_ID", self.nightly_run_id.clone()),
            ("NALAR_BUILD_RUN_ATTEMPT", self.nightly_run_attempt.clone()),
            ("NALAR_BUILD_CHANNEL", "nightly".to_string()),
            ("NALAR_BUILD_TARGET", target.to_string()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_string(), value))
        .collect()
    }

    fn identity_json(&self, verified: &Verification) -> Value {
        json!({
            "repository": self.repository,
            "commit": self.sha,
            "build_date": self.build_date,
            "publish": self.publish,
            "event": self.event,
            "ci_run_id": self.ci_run_id,
            "ci_run_attempt": self.ci_run_attempt,
            "ci_run_url": verified.ci_run_url,
            "guard_run_id": verified.guard_run_id,
            "guard_run_url": verified.guard_run_url,
            "nightly_run_id": self.nightly_run_id,
            "nightly_run_attempt": self.nightly_run_attempt,
            "nightly_run_url": self.nightly_run_url(),
        })
    }
}

pub fn run(args: &[&str]) -> Result<ExitCode, String> {
    let root = ci::workspace_root();
    match args {
        ["verify"] => {
            let context = Context::load()?;
            let verified = context.verify(&root)?;
            context.write_outputs(&verified)?;
            print_verification(&context, &verified);
            Ok(ExitCode::SUCCESS)
        }
        ["build", "--target", target] => build(&root, target),
        ["assemble"] => assemble(&root),
        ["publish"] => publish(&root),
        [
            "verify-download",
            "--target",
            target,
            "--expected-dir",
            expected,
            "--output-dir",
            output,
        ] => verify_download(&root, target, Path::new(expected), Path::new(output)),
        _ => Err(USAGE.to_string()),
    }
}

fn print_verification(context: &Context, verified: &Verification) {
    let mode = if context.publish {
        "publish"
    } else {
        "dry-run"
    };
    let lines = [
        format!("Nightly mode: {mode}; event: {}", context.event),
        format!("exact commit: {}", context.sha),
        format!("build date: {}", context.build_date),
        format!("CI: {}", verified.ci_run_url),
        format!("guard: {}", verified.guard_run_url),
        format!("Nightly run: {}", context.nightly_run_url()),
    ];
    for line in &lines {
        println!("{line}");
    }
    github::append_summary(&format!("{}\n", lines.join("\n")));
}

fn build(root: &Path, target: &str) -> Result<ExitCode, String> {
    portable::nightly_stem(target)?;
    let context = Context::load()?;
    let verified = context.verify(root)?;
    context.write_outputs(&verified)?;
    print_verification(&context, &verified);
    if exe::nightly(target, &context.build_environment(target))? != ExitCode::SUCCESS {
        return Ok(ExitCode::FAILURE);
    }
    if notices::run(&["--target", target])? != ExitCode::SUCCESS {
        return Ok(ExitCode::FAILURE);
    }
    let packaged = portable::run(&[
        "--target",
        target,
        "--channel",
        "nightly",
        "--profile",
        "release",
    ])?;
    if packaged != ExitCode::SUCCESS {
        return Ok(packaged);
    }
    collect_build(root, &context, &verified, target)?;
    Ok(ExitCode::SUCCESS)
}

#[derive(Debug)]
struct Asset {
    kind: String,
    name: String,
    bytes: u64,
    sha256: String,
    source: PathBuf,
}

#[derive(Debug)]
struct BuildRecord {
    target: String,
    metadata: Value,
    assets: Vec<Asset>,
}

fn collect_build(
    root: &Path,
    context: &Context,
    verified: &Verification,
    target: &str,
) -> Result<(), String> {
    let architecture = portable::nightly_architecture(target)?;
    let stem = portable::nightly_stem(target)?;
    let dist = root.join("target/dist").join(target);
    let executable = dist.join(format!("{stem}.exe"));
    let archive = dist.join(format!("{stem}-portable.zip"));
    let exe_bytes = read_regular(&executable)?;
    let zip_bytes = read_regular(&archive)?;
    let exe_sha = exe::sha256_hex(&exe_bytes);
    let zip_sha = exe::sha256_hex(&zip_bytes);
    let startup_path = dist.join("startup.json");
    let evidence = startup::Evidence::read(&startup_path)?.ok_or_else(|| {
        format!(
            "missing release startup evidence {}",
            startup_path.display()
        )
    })?;
    evidence.matches(target, "release", exe_bytes.len(), &exe_sha)?;
    let smoke_path = dist.join("smoke.json");
    let smoke: Value = serde_json::from_slice(&read_regular(&smoke_path)?)
        .map_err(|error| format!("invalid smoke report {}: {error}", smoke_path.display()))?;
    validate_smoke_identity(&smoke, context, target)?;

    let metadata = json!({
        "schema": 1,
        "target": target,
        "architecture": architecture,
        "profile": "release",
        "channel": "nightly",
        "commit": context.sha,
        "build_date": context.build_date,
        "ci_run_id": context.ci_run_id,
        "ci_run_attempt": context.ci_run_attempt,
        "ci_run_url": verified.ci_run_url,
        "guard_run_id": verified.guard_run_id,
        "guard_run_url": verified.guard_run_url,
        "nightly_run_id": context.nightly_run_id,
        "nightly_run_attempt": context.nightly_run_attempt,
        "nightly_run_url": context.nightly_run_url(),
        "startup_us": evidence.startup_us,
        "assets": [
            {"kind": "exe", "name": format!("{stem}.exe"), "bytes": exe_bytes.len(), "sha256": exe_sha},
            {"kind": "zip", "name": format!("{stem}-portable.zip"), "bytes": zip_bytes.len(), "sha256": zip_sha},
        ],
    });
    validate_build_metadata(&metadata, context, verified, target)?;
    let output = root.join("target/nightly-build").join(architecture);
    if output.exists() {
        std::fs::remove_dir_all(&output)
            .map_err(|error| format!("cannot clean {}: {error}", output.display()))?;
    }
    std::fs::create_dir_all(&output)
        .map_err(|error| format!("cannot create {}: {error}", output.display()))?;
    for source in [
        executable,
        archive,
        startup_path,
        smoke_path,
        dist.join("smoke.png"),
        dist.join("resources.json"),
        dist.join("THIRD_PARTY_LICENSES.txt"),
        root.join("target/PURITY-REPORT.md"),
    ] {
        let name = source
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| format!("invalid build evidence path {}", source.display()))?;
        copy_regular(&source, &output.join(name))?;
    }
    write_bytes(&output.join("build.json"), &pretty_json(&metadata)?)?;
    println!(
        "collected verified {} Nightly build at {} (EXE {}, ZIP {})",
        target,
        output.display(),
        exe_sha,
        zip_sha
    );
    Ok(())
}

fn assemble(root: &Path) -> Result<ExitCode, String> {
    let context = Context::load()?;
    let verified = context.verify(root)?;
    context.write_outputs(&verified)?;
    print_verification(&context, &verified);
    let mut records = Vec::new();
    for target in TARGETS {
        records.push(read_build_record(root, &context, &verified, target)?);
    }
    let output = root.join("target/nightly-out");
    if output.exists() {
        std::fs::remove_dir_all(&output)
            .map_err(|error| format!("cannot clean {}: {error}", output.display()))?;
    }
    let assets = output.join("assets");
    std::fs::create_dir_all(&assets)
        .map_err(|error| format!("cannot create {}: {error}", assets.display()))?;
    for record in &records {
        for asset in &record.assets {
            copy_regular(&asset.source, &assets.join(&asset.name))?;
        }
    }
    let sums = checksum_lines(&assets, &ARCHITECTURE_ASSETS)?;
    write_bytes(&assets.join("SHA256SUMS"), sums.as_bytes())?;
    let build_info = render_build_info(&context, &verified, &records);
    write_bytes(&assets.join("BUILD-INFO.txt"), build_info.as_bytes())?;
    let notes = render_release_notes(&context, &verified);
    write_bytes(&output.join("RELEASE-NOTES.md"), notes.as_bytes())?;
    write_manifest(&assets, &context, &verified, &records)?;
    let assembled = validate_assembled(&assets, &context, &verified)?;
    println!(
        "assembled {} release assets at {}; publication={}",
        assembled.release_names.len(),
        assets.display(),
        context.publish
    );
    Ok(ExitCode::SUCCESS)
}

fn read_build_record(
    root: &Path,
    context: &Context,
    verified: &Verification,
    target: &str,
) -> Result<BuildRecord, String> {
    let architecture = portable::nightly_architecture(target)?;
    let directory = root.join("target/nightly-build").join(architecture);
    let path = directory.join("build.json");
    let metadata: Value = serde_json::from_slice(&read_regular(&path)?)
        .map_err(|error| format!("invalid build metadata {}: {error}", path.display()))?;
    validate_build_metadata(&metadata, context, verified, target)?;
    let entries = metadata["assets"]
        .as_array()
        .ok_or_else(|| format!("{} lacks an assets array", path.display()))?;
    if entries.len() != 2 {
        return Err(format!(
            "{} must describe exactly EXE and ZIP",
            path.display()
        ));
    }
    let stem = portable::nightly_stem(target)?;
    let mut assets = Vec::new();
    for (entry, kind) in entries.iter().zip(["exe", "zip"]) {
        expect_string(entry, "kind", kind)?;
        let expected_name = if kind == "exe" {
            format!("{stem}.exe")
        } else {
            format!("{stem}-portable.zip")
        };
        expect_string(entry, "name", &expected_name)?;
        let source = directory.join(&expected_name);
        let bytes = read_regular(&source)?;
        let sha256 = exe::sha256_hex(&bytes);
        expect_u64(entry, "bytes", bytes.len() as u64)?;
        expect_string(entry, "sha256", &sha256)?;
        assets.push(Asset {
            kind: kind.to_string(),
            name: expected_name,
            bytes: bytes.len() as u64,
            sha256,
            source,
        });
    }
    let executable = assets
        .iter()
        .find(|asset| asset.kind == "exe")
        .ok_or_else(|| "build record has no EXE".to_string())?;
    let evidence = startup::Evidence::read(&directory.join("startup.json"))?
        .ok_or_else(|| format!("{} has no startup evidence", directory.display()))?;
    evidence.matches(
        target,
        "release",
        executable.bytes as usize,
        &executable.sha256,
    )?;
    let smoke: Value = serde_json::from_slice(&read_regular(&directory.join("smoke.json"))?)
        .map_err(|error| format!("invalid collected smoke report for {target}: {error}"))?;
    validate_smoke_identity(&smoke, context, target)?;
    Ok(BuildRecord {
        target: target.to_string(),
        metadata,
        assets,
    })
}

fn validate_build_metadata(
    metadata: &Value,
    context: &Context,
    verified: &Verification,
    target: &str,
) -> Result<(), String> {
    if metadata["schema"].as_u64() != Some(1) {
        return Err("unsupported Nightly build metadata schema".into());
    }
    for (key, expected) in [
        ("target", target),
        ("architecture", portable::nightly_architecture(target)?),
        ("profile", "release"),
        ("channel", "nightly"),
        ("commit", context.sha.as_str()),
        ("build_date", context.build_date.as_str()),
        ("ci_run_id", context.ci_run_id.as_str()),
        ("ci_run_attempt", context.ci_run_attempt.as_str()),
        ("ci_run_url", verified.ci_run_url.as_str()),
        ("guard_run_id", verified.guard_run_id.as_str()),
        ("guard_run_url", verified.guard_run_url.as_str()),
        ("nightly_run_id", context.nightly_run_id.as_str()),
        ("nightly_run_attempt", context.nightly_run_attempt.as_str()),
    ] {
        expect_string(metadata, key, expected)?;
    }
    expect_string(metadata, "nightly_run_url", &context.nightly_run_url())?;
    if !metadata["startup_us"]
        .as_u64()
        .is_some_and(|value| value > 0)
    {
        return Err(format!("{target} has no positive startup measurement"));
    }
    Ok(())
}

fn validate_smoke_identity(smoke: &Value, context: &Context, target: &str) -> Result<(), String> {
    let build = smoke
        .get("data")
        .and_then(|data| data.get("build"))
        .ok_or_else(|| format!("{target} smoke report lacks data.build identity"))?;
    for (key, expected) in [
        ("commit", context.sha.as_str()),
        ("date", context.build_date.as_str()),
        ("run_id", context.nightly_run_id.as_str()),
        ("run_attempt", context.nightly_run_attempt.as_str()),
        ("channel", "nightly"),
        ("target", target),
    ] {
        expect_string(build, key, expected)?;
    }
    if !smoke["agreement"]
        .as_f64()
        .is_some_and(|value| value >= 0.90)
        || !smoke["colors"].as_u64().is_some_and(|value| value >= 8)
    {
        return Err(format!(
            "{target} smoke evidence does not meet the real-pixel gate"
        ));
    }
    Ok(())
}

#[derive(Debug)]
struct Assembled {
    assets_dir: PathBuf,
    release_names: Vec<String>,
    files: BTreeMap<String, Asset>,
}

fn write_manifest(
    assets_dir: &Path,
    context: &Context,
    verified: &Verification,
    records: &[BuildRecord],
) -> Result<(), String> {
    let mut files = Vec::new();
    for name in RELEASE_ASSETS {
        let path = assets_dir.join(name);
        let bytes = read_regular(&path)?;
        let role = if name == "SHA256SUMS" {
            "checksums"
        } else if name == "BUILD-INFO.txt" {
            "build-info"
        } else {
            "architecture"
        };
        files.push(json!({
            "name": name,
            "role": role,
            "bytes": bytes.len(),
            "sha256": exe::sha256_hex(&bytes),
        }));
    }
    let builds = records
        .iter()
        .map(|record| record.metadata.clone())
        .collect::<Vec<_>>();
    let manifest = json!({
        "schema": 1,
        "identity": context.identity_json(verified),
        "release_assets": RELEASE_ASSETS,
        "builds": builds,
        "files": files,
    });
    write_bytes(&assets_dir.join("manifest.json"), &pretty_json(&manifest)?)
}

fn validate_assembled(
    assets_dir: &Path,
    context: &Context,
    verified: &Verification,
) -> Result<Assembled, String> {
    let manifest_path = assets_dir.join("manifest.json");
    let manifest: Value = serde_json::from_slice(&read_regular(&manifest_path)?)
        .map_err(|error| format!("invalid assembly manifest: {error}"))?;
    if manifest["schema"].as_u64() != Some(1) {
        return Err("unsupported assembly manifest schema".into());
    }
    let identity = context.identity_json(verified);
    if manifest["identity"] != identity {
        return Err("assembly identity differs from the verified triggering runs".into());
    }
    let builds = manifest["builds"]
        .as_array()
        .ok_or_else(|| "assembly manifest lacks builds".to_string())?;
    if builds.len() != TARGETS.len() {
        return Err("assembly manifest must contain both architecture builds".into());
    }
    for (build, target) in builds.iter().zip(TARGETS) {
        validate_build_metadata(build, context, verified, target)?;
    }
    let names = manifest["release_assets"]
        .as_array()
        .ok_or_else(|| "assembly manifest lacks release_assets".to_string())?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| "non-string release asset name".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if names != RELEASE_ASSETS {
        return Err(format!("wrong release asset list: {names:?}"));
    }
    let entries = manifest["files"]
        .as_array()
        .ok_or_else(|| "assembly manifest lacks files".to_string())?;
    if entries.len() != RELEASE_ASSETS.len() {
        return Err("assembly manifest has the wrong file count".into());
    }
    let mut files = BTreeMap::new();
    for entry in entries {
        let name = entry["name"]
            .as_str()
            .ok_or_else(|| "assembly file lacks a name".to_string())?;
        if !RELEASE_ASSETS.contains(&name) || files.contains_key(name) {
            return Err(format!("unexpected or duplicate assembly file {name}"));
        }
        let bytes = read_regular(&assets_dir.join(name))?;
        expect_u64(entry, "bytes", bytes.len() as u64)?;
        let sha256 = exe::sha256_hex(&bytes);
        expect_string(entry, "sha256", &sha256)?;
        files.insert(
            name.to_string(),
            Asset {
                kind: entry["role"]
                    .as_str()
                    .ok_or_else(|| format!("assembly file {name} lacks a role"))?
                    .to_string(),
                name: name.to_string(),
                bytes: bytes.len() as u64,
                sha256,
                source: assets_dir.join(name),
            },
        );
    }
    let expected_sums = checksum_lines(assets_dir, &ARCHITECTURE_ASSETS)?;
    if read_regular(&assets_dir.join("SHA256SUMS"))? != expected_sums.as_bytes() {
        return Err("SHA256SUMS does not match the four architecture assets".into());
    }
    let build_info = String::from_utf8(read_regular(&assets_dir.join("BUILD-INFO.txt"))?)
        .map_err(|error| format!("BUILD-INFO.txt is not UTF-8: {error}"))?;
    let nightly_run_url = context.nightly_run_url();
    for required in [
        context.sha.as_str(),
        context.build_date.as_str(),
        context.ci_run_id.as_str(),
        context.ci_run_attempt.as_str(),
        verified.ci_run_url.as_str(),
        verified.guard_run_id.as_str(),
        context.nightly_run_id.as_str(),
        context.nightly_run_attempt.as_str(),
        nightly_run_url.as_str(),
        TARGETS[0],
        TARGETS[1],
    ] {
        if !build_info.contains(required) {
            return Err(format!("BUILD-INFO.txt lacks {required}"));
        }
    }
    let mut local_names = std::fs::read_dir(assets_dir)
        .map_err(|error| format!("cannot list {}: {error}", assets_dir.display()))?
        .map(|entry| {
            entry.map_err(|error| error.to_string()).and_then(|entry| {
                entry
                    .file_name()
                    .into_string()
                    .map_err(|_| "non-Unicode assembly filename".to_string())
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    local_names.sort();
    let mut expected_local = RELEASE_ASSETS.map(str::to_string).to_vec();
    expected_local.push("manifest.json".to_string());
    expected_local.sort();
    if local_names != expected_local {
        return Err(format!("unexpected local assembly files: {local_names:?}"));
    }
    Ok(Assembled {
        assets_dir: assets_dir.to_path_buf(),
        release_names: names,
        files,
    })
}

fn publish(root: &Path) -> Result<ExitCode, String> {
    let context = Context::load()?;
    if !context.publish {
        return Err(
            "refusing publication: NALAR_PUBLISH is not true (dispatch defaults to dry-run)".into(),
        );
    }
    let preliminary_verified = context.verify(root)?;
    let assets_dir = root.join("target/nightly-out/assets");
    let preliminary = validate_assembled(&assets_dir, &context, &preliminary_verified)?;
    let existing = find_release(&context)?;
    if let Some(release) = &existing {
        validate_release(release)?;
        let release_id = json_id(release, "id")?;
        let _ = release_assets(&context, &release_id)?;
    }
    let _ = tag_reference(&context)?;

    // This is deliberately the last verification before the first tag/release/asset mutation.
    let verified = context.verify(root)?;
    context.write_outputs(&verified)?;
    let assembled = validate_assembled(&assets_dir, &context, &verified)?;
    if assembled.release_names != preliminary.release_names {
        return Err("assembly changed during publication preflight".into());
    }
    if let Some(release) = find_release(&context)? {
        validate_release(&release)?;
    }
    ensure_tag(&context)?;
    let notes = root.join("target/nightly-out/RELEASE-NOTES.md");
    let notes_text = notes
        .to_str()
        .ok_or_else(|| "release notes path is not Unicode".to_string())?;
    let release = match find_release(&context)? {
        Some(release) => {
            validate_release(&release)?;
            let id = json_id(&release, "id")?;
            let path = format!("repos/{}/releases/{id}", context.repository);
            let body = format!(
                "body={}",
                std::fs::read_to_string(&notes)
                    .map_err(|error| format!("cannot read release notes: {error}"))?
            );
            // target_commitish is creation-time input and is ignored for an existing tag. The
            // explicitly moved tag ref and the exact-SHA build manifest are the rolling identity.
            github::gh(&[
                "api",
                "--method",
                "PATCH",
                &path,
                "-f",
                "name=Nalar Nightly",
                "-f",
                &body,
                "-F",
                "prerelease=true",
            ])?;
            release
        }
        None => {
            github::gh(&[
                "release",
                "create",
                "nightly",
                "--repo",
                &context.repository,
                "--target",
                &context.sha,
                "--prerelease",
                "--title",
                "Nalar Nightly",
                "--notes-file",
                notes_text,
            ])?;
            find_release(&context)?.ok_or_else(|| {
                "release creation returned without a readable nightly release".to_string()
            })?
        }
    };
    validate_release(&release)?;
    upload_assets(&context, &assembled)?;
    let release_id = json_id(&release, "id")?;
    remove_unexpected_assets(&context, &release_id)?;
    let notes = validate_published(&context, &assembled)?;
    for note in notes {
        println!("{note}");
    }
    Ok(ExitCode::SUCCESS)
}

fn ensure_tag(context: &Context) -> Result<(), String> {
    let reference = tag_reference(context)?;
    let path = format!("repos/{}/git/refs", context.repository);
    let sha = format!("sha={}", context.sha);
    match reference {
        None => {
            github::gh(&[
                "api",
                "--method",
                "POST",
                &path,
                "-f",
                "ref=refs/tags/nightly",
                "-f",
                &sha,
            ])?;
            println!("created refs/tags/nightly at {}", context.sha);
        }
        Some(reference)
            if reference["object"]["type"].as_str() == Some("commit")
                && reference["object"]["sha"].as_str() == Some(context.sha.as_str()) =>
        {
            println!("refs/tags/nightly already points to {}", context.sha);
        }
        Some(_) => {
            let path = format!("repos/{}/git/refs/tags/nightly", context.repository);
            github::gh(&[
                "api",
                "--method",
                "PATCH",
                &path,
                "-f",
                &sha,
                "-F",
                "force=true",
            ])?;
            println!("moved refs/tags/nightly to {}", context.sha);
        }
    }
    Ok(())
}

fn upload_assets(context: &Context, assembled: &Assembled) -> Result<(), String> {
    let paths = assembled
        .release_names
        .iter()
        .map(|name| assembled.assets_dir.join(name))
        .collect::<Vec<_>>();
    let path_strings = paths
        .iter()
        .map(|path| {
            path.to_str()
                .map(str::to_string)
                .ok_or_else(|| format!("asset path is not Unicode: {}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut args = vec![
        "release",
        "upload",
        "nightly",
        "--repo",
        context.repository.as_str(),
    ];
    args.extend(path_strings.iter().map(String::as_str));
    args.push("--clobber");
    github::gh(&args)?;
    println!("uploaded six canonical assets with --clobber");
    Ok(())
}

fn remove_unexpected_assets(context: &Context, release_id: &str) -> Result<(), String> {
    for asset in release_assets(context, release_id)? {
        let name = asset["name"]
            .as_str()
            .ok_or_else(|| "release asset lacks a name".to_string())?;
        if RELEASE_ASSETS.contains(&name) {
            continue;
        }
        let id = json_id(&asset, "id")?;
        let path = format!("repos/{}/releases/assets/{id}", context.repository);
        github::gh(&["api", "--method", "DELETE", &path])?;
        println!("removed unexpected old release asset {name}");
    }
    Ok(())
}

fn validate_published(context: &Context, assembled: &Assembled) -> Result<Vec<String>, String> {
    let tag = tag_reference(context)?
        .ok_or_else(|| "nightly tag is missing after publication".to_string())?;
    if tag["object"]["type"].as_str() != Some("commit")
        || tag["object"]["sha"].as_str() != Some(context.sha.as_str())
    {
        return Err("nightly tag does not point directly to the verified commit".into());
    }
    let release = find_release(context)?
        .ok_or_else(|| "nightly release is missing after publication".to_string())?;
    validate_release(&release)?;
    expect_string(&release, "tag_name", "nightly")?;
    // Do not require or rewrite target_commitish here: GitHub ignores it when the tag already
    // exists. The direct tag-to-commit check above is the authoritative rolling-release identity.
    let release_id = json_id(&release, "id")?;
    let assets = release_assets(context, &release_id)?;
    let mut names = assets
        .iter()
        .map(|asset| {
            asset["name"]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| "release asset lacks a name".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    names.sort();
    let mut expected = RELEASE_ASSETS.map(str::to_string).to_vec();
    expected.sort();
    if names != expected {
        return Err(format!("published asset set differs: {names:?}"));
    }
    for asset in &assets {
        let name = asset["name"].as_str().unwrap_or_default();
        let local = assembled
            .files
            .get(name)
            .ok_or_else(|| format!("no local evidence for published asset {name}"))?;
        if asset["size"].as_u64() != Some(local.bytes) {
            return Err(format!("published size differs for {name}"));
        }
    }
    Ok(vec![
        format!("verified tag nightly -> {}", context.sha),
        format!("verified prerelease asset set: {}", names.join(", ")),
        "public download and real launch verification still required".to_string(),
    ])
}

fn verify_download(
    root: &Path,
    target: &str,
    expected: &Path,
    output: &Path,
) -> Result<ExitCode, String> {
    portable::nightly_stem(target)?;
    let context = Context::load()?;
    if !context.publish {
        return Err("verify-download requires the verified publish mode".into());
    }
    let verified = context.verify(root)?;
    let expected = safe_target_path(root, expected)?;
    let output = safe_target_path(root, output)?;
    let public_root = root.join("target/nightly-public");
    if !output.starts_with(&public_root) || output == public_root {
        return Err(
            "verify-download output must be one architecture below target/nightly-public".into(),
        );
    }
    let assembled = validate_assembled(&expected, &context, &verified)?;
    let _ = validate_published(&context, &assembled)?;
    if output.exists() {
        std::fs::remove_dir_all(&output)
            .map_err(|error| format!("cannot clean {}: {error}", output.display()))?;
    }
    std::fs::create_dir_all(&output)
        .map_err(|error| format!("cannot create {}: {error}", output.display()))?;
    let base = format!(
        "{}/{}/releases/download/nightly",
        context.server, context.repository
    );
    for name in ["SHA256SUMS", "BUILD-INFO.txt"] {
        let destination = output.join(name);
        download_public(&format!("{base}/{name}"), &destination)?;
        if read_regular(&destination)? != read_regular(&assembled.assets_dir.join(name))? {
            return Err(format!(
                "public {name} differs from the pre-publication bytes"
            ));
        }
    }
    let sums = parse_sums(
        &String::from_utf8(read_regular(&output.join("SHA256SUMS"))?)
            .map_err(|error| format!("public SHA256SUMS is not UTF-8: {error}"))?,
    )?;
    let stem = portable::nightly_stem(target)?;
    for name in [format!("{stem}.exe"), format!("{stem}-portable.zip")] {
        let destination = output.join(&name);
        download_public(&format!("{base}/{name}"), &destination)?;
        let bytes = read_regular(&destination)?;
        let actual = exe::sha256_hex(&bytes);
        let expected_hash = sums
            .get(&name)
            .ok_or_else(|| format!("SHA256SUMS lacks {name}"))?;
        if actual != *expected_hash {
            return Err(format!("public hash mismatch for {name}: {actual}"));
        }
        let local = assembled
            .files
            .get(&name)
            .ok_or_else(|| format!("pre-publication manifest lacks {name}"))?;
        if local.sha256 != actual || local.bytes != bytes.len() as u64 {
            return Err(format!("public {name} differs from the assembled artifact"));
        }
        println!("public {name}: {} bytes, SHA-256 {actual}", bytes.len());
    }
    let executable = output.join(format!("{stem}.exe"));
    let archive = output.join(format!("{stem}-portable.zip"));
    let exe_text = executable
        .to_str()
        .ok_or_else(|| "public EXE path is not Unicode".to_string())?;
    let zip_text = archive
        .to_str()
        .ok_or_else(|| "public ZIP path is not Unicode".to_string())?;
    if purity::run(root, &["pkg", zip_text])? != ExitCode::SUCCESS {
        return Ok(ExitCode::FAILURE);
    }
    launch_public(&context, target, &output, &executable)?;
    if purity::run(root, &["exe", exe_text, "--profile", "release"])? != ExitCode::SUCCESS {
        return Ok(ExitCode::FAILURE);
    }
    let notes = portable::verify_downloaded(root, target, &output)?;
    for note in notes {
        println!("{note}");
    }
    github::append_summary(&format!(
        "Public Nightly {target} downloaded from {base}; hash, purity, startup and four portable launches passed.\n"
    ));
    Ok(ExitCode::SUCCESS)
}

fn launch_public(
    context: &Context,
    target: &str,
    output: &Path,
    executable: &Path,
) -> Result<(), String> {
    let evidence = output.join("launch-evidence");
    let roaming = output.join("launch-roaming");
    let local = output.join("launch-local");
    let temporary = output.join("launch-temp");
    let working = output.join("launch-cwd");
    for directory in [&evidence, &roaming, &local, &temporary, &working] {
        std::fs::create_dir_all(directory)
            .map_err(|error| format!("cannot create {}: {error}", directory.display()))?;
    }
    let report = evidence.join("smoke.json");
    let request = exe::SmokeRequest {
        executable: executable.to_path_buf(),
        working_directory: working,
        report: report.clone(),
        screenshot: evidence.join("smoke.png"),
        startup: output.join("startup.json"),
        target: target.to_string(),
        profile: "release".to_string(),
        arguments: vec![OsString::from("--portable")],
        environment: vec![
            (OsString::from("APPDATA"), roaming.into_os_string()),
            (OsString::from("LOCALAPPDATA"), local.into_os_string()),
            (OsString::from("TEMP"), temporary.clone().into_os_string()),
            (OsString::from("TMP"), temporary.into_os_string()),
        ],
        verify_warning_dialog: false,
    };
    for note in exe::launch_smoke_request(&request)? {
        println!("{note}");
    }
    let smoke: Value = serde_json::from_slice(&read_regular(&report)?)
        .map_err(|error| format!("invalid public smoke report: {error}"))?;
    validate_smoke_identity(&smoke, context, target)?;
    Ok(())
}

fn download_public(url: &str, destination: &Path) -> Result<(), String> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    if destination.exists() {
        std::fs::remove_file(destination)
            .map_err(|error| format!("cannot remove stale {}: {error}", destination.display()))?;
    }
    let output = Command::new("curl")
        .args([
            "--fail",
            "--location",
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "20",
            "--max-time",
            "120",
            "--retry",
            "3",
            "--retry-delay",
            "2",
            "--retry-all-errors",
            "--output",
        ])
        .arg(destination)
        .arg(url)
        .env_remove("GH_TOKEN")
        .env_remove("GITHUB_TOKEN")
        .output()
        .map_err(|error| format!("cannot run public curl download: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "public download failed for {url}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    println!("downloaded public {url} to {}", destination.display());
    Ok(())
}

fn render_build_info(
    context: &Context,
    verified: &Verification,
    records: &[BuildRecord],
) -> String {
    let mut output = String::new();
    writeln!(output, "Nalar Nightly BUILD-INFO").expect("String write cannot fail");
    writeln!(output, "commit={}", context.sha).expect("String write cannot fail");
    writeln!(output, "build_date_utc={}", context.build_date).expect("String write cannot fail");
    writeln!(output, "channel=nightly").expect("String write cannot fail");
    writeln!(output, "ci_run_id={}", context.ci_run_id).expect("String write cannot fail");
    writeln!(output, "ci_run_attempt={}", context.ci_run_attempt)
        .expect("String write cannot fail");
    writeln!(output, "ci_run_url={}", verified.ci_run_url).expect("String write cannot fail");
    writeln!(output, "guard_run_id={}", verified.guard_run_id).expect("String write cannot fail");
    writeln!(output, "guard_run_url={}", verified.guard_run_url).expect("String write cannot fail");
    writeln!(output, "nightly_run_id={}", context.nightly_run_id)
        .expect("String write cannot fail");
    writeln!(
        output,
        "nightly_run_attempt={}",
        context.nightly_run_attempt
    )
    .expect("String write cannot fail");
    writeln!(output, "nightly_run_url={}", context.nightly_run_url())
        .expect("String write cannot fail");
    for record in records {
        writeln!(output, "target={}", record.target).expect("String write cannot fail");
        let startup = record.metadata["startup_us"].as_u64().unwrap_or(0);
        writeln!(output, "startup_us_reference={startup}").expect("String write cannot fail");
        for asset in &record.assets {
            writeln!(
                output,
                "asset={} bytes={} sha256={}",
                asset.name, asset.bytes, asset.sha256
            )
            .expect("String write cannot fail");
        }
    }
    writeln!(
        output,
        "scope=current Windows halo; not the complete statistical application"
    )
    .expect("String write cannot fail");
    writeln!(
        output,
        "startup_metric=WaitForInputIdle reference only; not a performance threshold"
    )
    .expect("String write cannot fail");
    output
}

fn render_release_notes(context: &Context, verified: &Verification) -> String {
    format!(
        "# Nalar Nightly\n\nRolling prerelease of the **current Windows halo**, not the completed statistical application.\n\n- Commit: `{}`\n- Built UTC: `{}`\n- Triggering CI: {}\n- Same-SHA guard: {}\n- Nightly run: {}\n\n## Assets\n\n{}\n\n`SHA256SUMS` covers the four EXE/ZIP assets. Extract a portable ZIP and run `Nalar.exe`; the empty `portable.mode` selects adjacent `NalarData`. The standalone EXE accepts exactly `--portable`. Standard mode uses `%APPDATA%\\Nalar` and `%LOCALAPPDATA%\\Nalar`. A portable write failure displays a warning and falls back to standard mode.\n\n## Scope and limits\n\nThis is a hello-window halo with real resources, release purity checks and portable data evidence. Full About/Settings/Help, host services and the statistical checklist remain in their own tasks. No installer, winget package, stable release, signing claim, cold-start benchmark or hardware/UI-responsiveness claim is made. Startup values are `WaitForInputIdle` reference measurements only.\n\nPublic bytes are checked again after publication; tag/asset replacement is not an atomic transaction.\n",
        context.sha,
        context.build_date,
        verified.ci_run_url,
        verified.guard_run_url,
        context.nightly_run_url(),
        RELEASE_ASSETS.map(|name| format!("- `{name}`")).join("\n"),
    )
}

fn checksum_lines(assets_dir: &Path, names: &[&str]) -> Result<String, String> {
    let mut output = String::new();
    for name in names {
        let bytes = read_regular(&assets_dir.join(name))?;
        writeln!(output, "{}  {name}", exe::sha256_hex(&bytes)).expect("String write cannot fail");
    }
    Ok(output)
}

fn parse_sums(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let (hash, name) = line
            .split_once("  ")
            .ok_or_else(|| format!("invalid SHA256SUMS line {line:?}"))?;
        if hash.len() != 64
            || !hash.chars().all(|character| character.is_ascii_hexdigit())
            || hash.chars().any(|character| character.is_ascii_uppercase())
            || name.is_empty()
            || name.contains(['/', '\\'])
            || values.insert(name.to_string(), hash.to_string()).is_some()
        {
            return Err(format!("invalid or duplicate SHA256SUMS line {line:?}"));
        }
    }
    let names = values.keys().map(String::as_str).collect::<Vec<_>>();
    let mut expected = ARCHITECTURE_ASSETS.to_vec();
    expected.sort();
    let mut actual = names;
    actual.sort();
    if actual != expected {
        return Err(format!(
            "SHA256SUMS must cover exactly four architecture assets: {actual:?}"
        ));
    }
    Ok(values)
}

fn find_release(context: &Context) -> Result<Option<Value>, String> {
    let path = format!("repos/{}/releases", context.repository);
    Ok(api_pages(&path)?
        .into_iter()
        .find(|release| release["tag_name"].as_str() == Some("nightly")))
}

fn release_assets(context: &Context, release_id: &str) -> Result<Vec<Value>, String> {
    let path = format!("repos/{}/releases/{release_id}/assets", context.repository);
    api_pages(&path)
}

fn tag_reference(context: &Context) -> Result<Option<Value>, String> {
    let path = format!(
        "repos/{}/git/matching-refs/tags/nightly",
        context.repository
    );
    let response = api_json(&path)?;
    let references = response
        .as_array()
        .ok_or_else(|| "tag query did not return an array".to_string())?;
    let mut matching = references
        .iter()
        .filter(|reference| reference["ref"].as_str() == Some("refs/tags/nightly"));
    let first = matching.next().cloned();
    if matching.next().is_some() {
        return Err("multiple refs/tags/nightly records returned".into());
    }
    Ok(first)
}

fn validate_release(release: &Value) -> Result<(), String> {
    match release.get("immutable") {
        None | Some(Value::Bool(false)) => {}
        Some(Value::Bool(true)) => {
            return Err("nightly release is immutable; refusing tag or asset mutation".into());
        }
        Some(_) => return Err("nightly release has an invalid immutable field".into()),
    }
    if release["draft"].as_bool() != Some(false) {
        return Err("nightly release must not be a draft".into());
    }
    if release["prerelease"].as_bool() != Some(true) {
        return Err("nightly release must remain a prerelease".into());
    }
    Ok(())
}

fn api_pages(base: &str) -> Result<Vec<Value>, String> {
    let mut page = 1_u64;
    let mut values = Vec::new();
    loop {
        let separator = if base.contains('?') { '&' } else { '?' };
        let path = format!("{base}{separator}per_page=100&page={page}");
        let response = api_json(&path)?;
        let items = response
            .as_array()
            .ok_or_else(|| format!("GitHub list {base} did not return an array"))?;
        let count = items.len();
        values.extend(items.iter().cloned());
        if count < 100 {
            return Ok(values);
        }
        page += 1;
    }
}

fn api_json(path: &str) -> Result<Value, String> {
    let output = github::gh(&["api", path])?;
    serde_json::from_str(&output)
        .map_err(|error| format!("invalid GitHub JSON from {path}: {error}"))
}

fn run_problem(
    run: &Value,
    context: &Context,
    expected_name: &str,
    expected_id: &str,
) -> Option<String> {
    if run["name"].as_str() != Some(expected_name) {
        return Some(format!("workflow name is not {expected_name}"));
    }
    match json_id(run, "id") {
        Ok(id) if id == expected_id => {}
        Ok(_) => return Some("run ID differs".to_string()),
        Err(error) => return Some(error),
    }
    if run["head_sha"].as_str() != Some(context.sha.as_str()) {
        return Some(format!("head SHA is not {}", context.sha));
    }
    if run["status"].as_str() != Some("completed") || run["conclusion"].as_str() != Some("success")
    {
        return Some(format!(
            "status/conclusion is {:?}/{:?}",
            run["status"].as_str(),
            run["conclusion"].as_str()
        ));
    }
    if context.publish
        && (run["event"].as_str() != Some("push") || run["head_branch"].as_str() != Some("main"))
    {
        return Some("publication requires a successful main push run".to_string());
    }
    if context.publish
        && run["head_repository"]["full_name"].as_str() != Some(context.repository.as_str())
    {
        return Some("publication requires a run from this repository".to_string());
    }
    None
}

fn json_id(value: &Value, key: &str) -> Result<String, String> {
    value[key]
        .as_u64()
        .map(|id| id.to_string())
        .ok_or_else(|| format!("GitHub object lacks numeric {key}"))
}

fn expect_string(value: &Value, key: &str, expected: &str) -> Result<(), String> {
    let actual = value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {key}"))?;
    if actual != expected {
        return Err(format!("field {key} is {actual:?}, expected {expected:?}"));
    }
    Ok(())
}

fn expect_u64(value: &Value, key: &str, expected: u64) -> Result<(), String> {
    let actual = value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing unsigned field {key}"))?;
    if actual != expected {
        return Err(format!("field {key} is {actual}, expected {expected}"));
    }
    Ok(())
}

fn required(name: &str) -> Result<String, String> {
    match std::env::var(name) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) => Err(format!("{name} is empty")),
        Err(std::env::VarError::NotPresent) => Err(format!("{name} is not set")),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!("{name} is not Unicode")),
    }
}

fn numeric(name: &str, value: &str) -> Result<String, String> {
    if value.is_empty()
        || !value.chars().all(|character| character.is_ascii_digit())
        || value.parse::<u64>().ok().is_none_or(|number| number == 0)
    {
        return Err(format!("{name} must be a positive decimal integer"));
    }
    Ok(value.to_string())
}

fn validate_sha(value: &str) -> Result<(), String> {
    if value.len() == 40
        && value
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
    {
        Ok(())
    } else {
        Err("NALAR_SHA must be 40 lowercase hexadecimal characters".into())
    }
}

fn validate_repository(value: &str) -> Result<(), String> {
    let mut parts = value.split('/');
    let valid = parts.next().is_some_and(valid_repository_part)
        && parts.next().is_some_and(valid_repository_part)
        && parts.next().is_none();
    if valid {
        Ok(())
    } else {
        Err("GITHUB_REPOSITORY must have the form owner/repository".into())
    }
}

fn valid_repository_part(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

fn validate_timestamp(value: &str) -> Result<(), String> {
    let bytes = value.as_bytes();
    let digits = [0..4, 5..7, 8..10, 11..13, 14..16, 17..19];
    if bytes.len() == 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'Z'
        && digits
            .iter()
            .all(|range| bytes[range.clone()].iter().all(u8::is_ascii_digit))
    {
        Ok(())
    } else {
        Err("build date must have the form YYYY-MM-DDTHH:MM:SSZ".into())
    }
}

fn utc_now() -> Result<String, String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("system clock is before the Unix epoch: {error}"))?
        .as_secs();
    format_unix(seconds)
}

fn format_unix(seconds: u64) -> Result<String, String> {
    let days =
        i64::try_from(seconds / 86_400).map_err(|_| "system timestamp is too large".to_string())?;
    let second_of_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    Ok(format!(
        "{year:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        month,
        day,
        second_of_day / 3_600,
        (second_of_day / 60) % 60,
        second_of_day % 60
    ))
}

/// Howard Hinnant's civil-from-days algorithm, with day zero at 1970-01-01.
fn civil_from_days(days: i64) -> (i64, u64, u64) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    (year, month as u64, day as u64)
}

fn safe_target_path(root: &Path, path: &Path) -> Result<PathBuf, String> {
    let text = path
        .to_str()
        .ok_or_else(|| "output path is not Unicode".to_string())?;
    let normalized = !text.contains('\\')
        && text
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..");
    let mut components = path.components();
    let valid = normalized
        && matches!(components.next(), Some(Component::Normal(first)) if first == "target")
        && components.all(|component| matches!(component, Component::Normal(_)));
    if !valid {
        return Err(format!(
            "path {} must be a normalized relative path below target/",
            path.display()
        ));
    }
    Ok(root.join(path))
}

fn read_regular(path: &Path) -> Result<Vec<u8>, String> {
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!("{} is not a regular file", path.display()));
    }
    std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn copy_regular(source: &Path, destination: &Path) -> Result<(), String> {
    read_regular(source)?;
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    std::fs::copy(source, destination).map_err(|error| {
        format!(
            "cannot copy {} to {}: {error}",
            source.display(),
            destination.display()
        )
    })?;
    if read_regular(source)? != read_regular(destination)? {
        return Err(format!("copy changed {}", destination.display()));
    }
    Ok(())
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    std::fs::write(path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    if read_regular(path)? != bytes {
        return Err(format!("write verification failed for {}", path.display()));
    }
    Ok(())
}

fn pretty_json(value: &Value) -> Result<Vec<u8>, String> {
    let mut bytes =
        serde_json::to_vec_pretty(value).map_err(|error| format!("cannot encode JSON: {error}"))?;
    bytes.push(b'\n');
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_utc_dates_including_leap_days() {
        for (seconds, expected) in [
            (0, "1970-01-01T00:00:00Z"),
            (86_400, "1970-01-02T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (951_868_800, "2000-03-01T00:00:00Z"),
            (1_767_225_600, "2026-01-01T00:00:00Z"),
        ] {
            assert_eq!(format_unix(seconds).expect("valid timestamp"), expected);
        }
        assert!(validate_timestamp("2000-02-29T23:59:59Z").is_ok());
        assert!(validate_timestamp("2000-02-29 23:59:59Z").is_err());
    }

    #[test]
    fn validates_exact_identity_and_repository() {
        assert!(validate_sha("0123456789abcdef0123456789abcdef01234567").is_ok());
        assert!(validate_sha("0123456789ABCDEF0123456789ABCDEF01234567").is_err());
        assert!(validate_sha("short").is_err());
        assert!(numeric("run", "123").is_ok());
        assert!(numeric("run", "0").is_err());
        assert!(numeric("run", "-1").is_err());
        assert!(validate_repository("akunaiku2-ux/RUST-STAT").is_ok());
        assert!(validate_repository("owner/repo/extra").is_err());
        assert!(validate_repository("owner/?query").is_err());
    }

    #[test]
    fn checksum_parser_requires_exactly_four_flat_assets() {
        let text = ARCHITECTURE_ASSETS
            .iter()
            .map(|name| format!("{}  {name}\n", "a".repeat(64)))
            .collect::<String>();
        assert_eq!(parse_sums(&text).expect("valid sums").len(), 4);
        assert!(parse_sums(&text.replace("  Nalar", " Nalar")).is_err());
        assert!(parse_sums(&format!("{}  ../escape\n", "a".repeat(64))).is_err());
        assert!(parse_sums(&(text.clone() + &text)).is_err());
    }

    fn context(publish: bool) -> Context {
        Context {
            repository: "akunaiku2-ux/RUST-STAT".to_string(),
            server: "https://github.com".to_string(),
            sha: "0123456789abcdef0123456789abcdef01234567".to_string(),
            ci_run_id: "10".to_string(),
            ci_run_attempt: "1".to_string(),
            guard_run_id: Some("11".to_string()),
            publish,
            build_date: "2026-01-01T00:00:00Z".to_string(),
            nightly_run_id: "12".to_string(),
            nightly_run_attempt: "1".to_string(),
            event: "workflow_dispatch".to_string(),
        }
    }

    #[test]
    fn run_validation_fails_closed_and_publication_requires_main_push() {
        let dry_run = context(false);
        let run = json!({
            "id": 10,
            "name": "ci",
            "head_sha": dry_run.sha.clone(),
            "status": "completed",
            "conclusion": "success",
            "event": "workflow_dispatch",
            "head_branch": "arena/068c7001-rust-stat",
            "head_repository": {"full_name": dry_run.repository.clone()},
        });
        assert_eq!(run_problem(&run, &dry_run, "ci", "10"), None);
        let mut missing_id = run.clone();
        missing_id.as_object_mut().expect("object").remove("id");
        assert!(run_problem(&missing_id, &dry_run, "ci", "10").is_some());

        let publish = context(true);
        let mut main_push = run.clone();
        main_push["event"] = json!("push");
        main_push["head_branch"] = json!("main");
        assert_eq!(run_problem(&main_push, &publish, "ci", "10"), None);
        main_push["event"] = json!("workflow_dispatch");
        assert!(run_problem(&main_push, &publish, "ci", "10").is_some());
        main_push["event"] = json!("push");
        main_push["head_repository"]["full_name"] = json!("fork/RUST-STAT");
        assert!(run_problem(&main_push, &publish, "ci", "10").is_some());
    }

    #[test]
    fn workflow_is_dry_run_by_default_and_only_publish_can_write() {
        use yaml_rust2::YamlLoader;

        let documents =
            YamlLoader::load_from_str(include_str!("../../../.github/workflows/nightly.yml"))
                .expect("valid nightly workflow");
        let document = &documents[0];
        assert_eq!(
            document["on"]["workflow_dispatch"]["inputs"]["publish"]["default"].as_bool(),
            Some(false)
        );
        assert_eq!(
            document["on"]["workflow_run"]["branches"][0].as_str(),
            Some("main")
        );
        assert_eq!(
            document["concurrency"]["cancel-in-progress"].as_bool(),
            Some(false)
        );
        assert_eq!(
            document["jobs"]["publish"]["permissions"]["contents"].as_str(),
            Some("write")
        );
        for (id, job) in document["jobs"].as_hash().expect("jobs") {
            if id.as_str() != Some("publish") {
                assert_ne!(job["permissions"]["contents"].as_str(), Some("write"));
            }
        }
    }

    #[test]
    fn output_paths_cannot_escape_target() {
        let root = Path::new("/workspace");
        assert_eq!(
            safe_target_path(root, Path::new("target/nightly-public/x64")).expect("valid path"),
            root.join("target/nightly-public/x64")
        );
        for path in [
            "/tmp/escape",
            "target/../escape",
            "other/file",
            "target//x64",
        ] {
            assert!(safe_target_path(root, Path::new(path)).is_err(), "{path}");
        }
    }
}
