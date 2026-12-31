//! `purity exe`: a built Windows program is 64-bit, imports system DLLs only, runs no .NET code,
//! embeds no other program and has the required mitigations and manifest settings (A.14.5).

use std::collections::BTreeSet;
use std::path::Path;

use object::LittleEndian as LE;
use object::pe;
use object::read::pe::{
    ImageNtHeaders, ImageOptionalHeader, PeFile64, ResourceDirectoryEntryData, ResourceNameOrId,
};
use sha2::{Digest, Sha256};

use super::Check;
use crate::startup;

/// Normalized imports observed in both real P-009 binaries (merged-main CI 52139973134,
/// jobs 161229415066 and 161229415077). This is a reviewed system-DLL list, not a provisional
/// allowance for arbitrary runtime libraries.
pub const SYSTEM_DLLS: &[&str] = &[
    "api-ms-win-core-synch-l1-2-0.dll",
    "bcryptprimitives.dll",
    "gdi32.dll",
    "kernel32.dll",
    "ntdll.dll",
    "user32.dll",
];

/// A recorded target/profile baseline. Debug rows are exact size/hash gates. Release rows are
/// reference measurements: dynamic Nightly identity may change the bytes, while the row, its ADR
/// annotation, and startup evidence bound to the actual binary remain mandatory. Startup is filled
/// only from a real hosted measurement; `None` means that no startup number is being claimed yet.
#[derive(Clone, Copy, Debug)]
pub struct BinaryBaseline {
    pub target: &'static str,
    pub profile: &'static str,
    pub machine: u16,
    pub bytes: usize,
    pub sha256: &'static str,
    pub startup_us: Option<u64>,
    pub evidence: &'static str,
    /// A unique review marker that must also occur in the ADR beside the changed values.
    pub annotation: &'static str,
}

pub const BINARY_BASELINES: &[BinaryBaseline] = &[
    BinaryBaseline {
        target: "x86_64-pc-windows-msvc",
        profile: "debug",
        machine: 0x8664,
        bytes: 1_800_704,
        sha256: "278dd4daf75f408480354257deac910c7ed613fb0c55fde5511ed41571897bce",
        startup_us: Some(61_982),
        evidence: "P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264704; intentional portable product change; supersedes P-010-DEBUG-X64-BASELINE-003",
        annotation: "P-041-DEBUG-X64-BASELINE-001",
    },
    BinaryBaseline {
        target: "aarch64-pc-windows-msvc",
        profile: "debug",
        machine: 0xaa64,
        bytes: 1_446_400,
        sha256: "b79ee0b52ce6bac5f1147ac9e1eefe76375c3424557734b5777f40a674e9679a",
        startup_us: Some(215_573),
        evidence: "P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264712; intentional portable product change; supersedes P-010-DEBUG-ARM64-BASELINE-003",
        annotation: "P-041-DEBUG-ARM64-BASELINE-001",
    },
    BinaryBaseline {
        target: "x86_64-pc-windows-msvc",
        profile: "release",
        machine: 0x8664,
        bytes: 833_536,
        sha256: "ab78537d0a32e0f573f7fd739acfdd91a87844cf6ea5b0c24bd478058c993014",
        startup_us: Some(52_206),
        evidence: "P-041 hosted release e4da6cb: dev 52977830620/job/164029363868; development identity; reference only; supersedes P-041-RELEASE-X64-REFERENCE-001",
        annotation: "P-041-RELEASE-X64-REFERENCE-002",
    },
    BinaryBaseline {
        target: "aarch64-pc-windows-msvc",
        profile: "release",
        machine: 0xaa64,
        bytes: 699_392,
        sha256: "8482408c99e31a78ffc50c29e66557dcf406974fca5b59ae07917e7326ed2f02",
        startup_us: Some(302_383),
        evidence: "P-041 hosted release e4da6cb: dev 52977129023/job/164027048537; development identity; reference only; supersedes P-041-RELEASE-ARM64-REFERENCE-001",
        annotation: "P-041-RELEASE-ARM64-REFERENCE-002",
    },
];

const BASELINE_ADR: &str = "docs/adr/PLATFORM-0006-purity-guard.md";
/// The Windows 10 and 11 compatibility identifier of the application manifest (lower case).
const WINDOWS_10_ID: &str = "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}";
/// Resource trees have three levels; anything far larger is broken or hostile.
const MAX_RESOURCE_NODES: usize = 10_000;

fn baseline_for(machine: pe::Machine, profile: &str) -> Option<&'static BinaryBaseline> {
    BINARY_BASELINES
        .iter()
        .find(|baseline| baseline.machine == machine.0 && baseline.profile == profile)
}

fn target_for_machine(machine: pe::Machine) -> Option<&'static str> {
    if machine == pe::IMAGE_FILE_MACHINE_AMD64 {
        Some("x86_64-pc-windows-msvc")
    } else if machine == pe::IMAGE_FILE_MACHINE_ARM64 {
        Some("aarch64-pc-windows-msvc")
    } else {
        None
    }
}

/// The standalone command defaults to debug; callers can select another recorded profile explicitly.
pub fn check_at(root: &Path, path: &Path, allowed: &[&str]) -> Result<Check, String> {
    check_at_profile(root, path, allowed, "debug")
}

pub fn check_at_profile(
    root: &Path,
    path: &Path,
    allowed: &[&str],
    profile: &str,
) -> Result<Check, String> {
    check_impl(root, path, allowed, profile, true, profile == "release")
}

/// Structural checks only, used before launching an executable. Baseline and startup evidence are
/// checked after the smoke run so an intentional baseline change cannot prevent its own measurement.
pub fn check_structure_at(path: &Path, allowed: &[&str]) -> Result<Check, String> {
    check_impl(Path::new("."), path, allowed, "debug", false, false)
}

pub fn check_all_at(
    root: &Path,
    path: &Path,
    allowed: &[&str],
    profile: &str,
    startup_required: bool,
) -> Result<Check, String> {
    check_impl(root, path, allowed, profile, true, startup_required)
}

fn check_impl(
    root: &Path,
    path: &Path,
    allowed: &[&str],
    profile: &str,
    enforce_baseline: bool,
    startup_required: bool,
) -> Result<Check, String> {
    // Every complete release check needs fresh startup evidence bound to the exact binary. Debug
    // retains its existing optional-standalone/startup-required-after-smoke behavior.
    let startup_required = startup_required || profile == "release";
    let name = path.display().to_string();
    let data = std::fs::read(path).map_err(|error| format!("cannot read {name}: {error}"))?;
    let image = inspect(&data, allowed).map_err(|error| format!("{name}: {error}"))?;
    let hash = sha256_hex(&data);
    let Image {
        problems,
        imports,
        machine,
    } = image;
    let baseline = if enforce_baseline {
        baseline_for(machine, profile)
    } else {
        None
    };
    let mut check = Check::default();
    for problem in problems {
        check.problem(Some(&name), format!("{name}: {problem}"));
    }
    if enforce_baseline {
        if baseline.is_none()
            && let Some(target) = target_for_machine(machine)
        {
            check.problem(
                Some(&name),
                format!(
                    "{name}: no recorded {profile} baseline for {target}; measure a fresh link and add its typed values, ADR annotation, and evidence"
                ),
            );
        }
        for problem in baseline_problems(root, &data, machine, profile, &hash) {
            check.problem(Some(&name), format!("{name}: {problem}"));
        }
    }
    check.notes.push(format!(
        "purity exe: {name}, {} bytes, imports {}",
        data.len(),
        imports.join(", ")
    ));
    check.notes.push(format!("purity exe SHA-256: {hash}"));
    check
        .details
        .push("| Imported DLL (normalized) | Result |".to_string());
    check.details.push("|---|---|".to_string());
    let normalized: BTreeSet<String> = imports.iter().map(|dll| dll.to_ascii_lowercase()).collect();
    for dll in normalized {
        let listed = allowed.contains(&dll.as_str());
        let result = if listed { "system DLL" } else { "NOT ALLOWED" };
        check.details.push(format!("| {dll} | {result} |"));
    }
    if let Some(baseline) = baseline {
        check.details.push(String::new());
        check
            .details
            .push("| Baseline field | Recorded | Actual |".to_string());
        check.details.push("|---|---|---|".to_string());
        check.details.push(format!(
            "| target/profile | {} ({}) | {} ({profile}) |",
            baseline.target,
            baseline.profile,
            target_for_machine(machine).unwrap_or("unknown")
        ));
        check
            .details
            .push(format!("| bytes | {} | {} |", baseline.bytes, data.len()));
        check
            .details
            .push(format!("| SHA-256 | {} | {hash} |", baseline.sha256));
        check
            .details
            .push(format!("| evidence | {} | |", baseline.evidence));
        check
            .details
            .push(format!("| annotation | {} | |", baseline.annotation));
        check.details.push(format!(
            "| policy | {} | {} |",
            if baseline.profile == "debug" {
                "exact size/hash gate"
            } else {
                "reference only; dynamic identity allowed"
            },
            if baseline.profile == "debug" {
                "exact size/hash gate"
            } else {
                "startup artifact must match actual bytes"
            }
        ));
    }

    if enforce_baseline || startup_required {
        let startup_path = path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("startup.json");
        let expected_target = baseline
            .map(|baseline| baseline.target)
            .or_else(|| target_for_machine(machine));
        match (startup::Evidence::read(&startup_path), expected_target) {
            (Ok(Some(evidence)), Some(target)) => {
                if let Err(error) = evidence.matches(target, profile, data.len(), &hash) {
                    check.problem(Some(&name), format!("{name}: {error}"));
                } else if startup_required && evidence.runner != startup::HOSTED_RUNNER {
                    check.problem(
                        Some(&name),
                        format!(
                            "{name}: startup baseline evidence must come from a hosted Windows runner, not {}",
                            evidence.runner
                        ),
                    );
                } else {
                    let recorded = baseline.map_or_else(
                        || "no recorded baseline".to_string(),
                        |baseline| {
                            baseline.startup_us.map_or_else(
                                || "not yet recorded".to_string(),
                                |micros| format!("{} ms", startup::milliseconds(micros)),
                            )
                        },
                    );
                    check.notes.push(format!(
                        "startup {} ms ({} us; {}); profile={}, runner={}, recorded baseline={}",
                        startup::milliseconds(evidence.startup_us),
                        evidence.startup_us,
                        startup::METRIC,
                        evidence.profile,
                        evidence.runner,
                        recorded
                    ));
                    check.details.push(String::new());
                    check.details.push("| Startup field | Value |".to_string());
                    check.details.push("|---|---|".to_string());
                    check
                        .details
                        .push(format!("| metric | {} |", startup::METRIC));
                    check
                        .details
                        .push(format!("| definition | {} |", startup::DEFINITION));
                    check
                        .details
                        .push(format!("| limitations | {} |", startup::LIMITATIONS));
                    check
                        .details
                        .push(format!("| target | {} |", evidence.target));
                    check
                        .details
                        .push(format!("| profile | {} |", evidence.profile));
                    check
                        .details
                        .push(format!("| runner | {} |", evidence.runner));
                    check.details.push(format!(
                        "| startup | {} ms ({} us) |",
                        startup::milliseconds(evidence.startup_us),
                        evidence.startup_us
                    ));
                    check.details.push(format!(
                        "| process wall | {} ms |",
                        startup::milliseconds(evidence.process_wall_us)
                    ));
                }
            }
            (Ok(Some(_)), None) => {
                check.problem(
                    Some(&name),
                    format!("{name}: cannot determine the target for startup evidence"),
                );
            }
            (Ok(None), _) if startup_required => {
                check.problem(
                    Some(&name),
                    format!(
                        "{name}: missing {} startup evidence after the real smoke run",
                        startup_path.display()
                    ),
                );
            }
            (Ok(None), _) => {}
            (Err(error), _) => check.problem(Some(&name), format!("{name}: {error}")),
        }
    }
    Ok(check)
}

fn identity_problems(
    baseline: &BinaryBaseline,
    actual_bytes: usize,
    actual_hash: &str,
) -> Vec<String> {
    let mut problems = Vec::new();
    // Nightly release identity is intentionally dynamic. Its typed row is a reference measurement,
    // not a cross-commit hash allowlist; debug retains the original exact gate.
    if baseline.profile != "debug" {
        return problems;
    }
    if actual_bytes != baseline.bytes {
        problems.push(format!(
            "binary size {} differs from recorded {} baseline {} for {} ({}); update the typed baseline and ADR together with an intentional change note",
            actual_bytes,
            baseline.profile,
            baseline.bytes,
            baseline.target,
            baseline.profile
        ));
    }
    if actual_hash != baseline.sha256 {
        problems.push(format!(
            "binary SHA-256 {} differs from recorded {} baseline {} for {} ({}); update the typed baseline and ADR together with an intentional change note",
            actual_hash,
            baseline.profile,
            baseline.sha256,
            baseline.target,
            baseline.profile
        ));
    }
    problems
}

fn baseline_problems(
    root: &Path,
    data: &[u8],
    machine: pe::Machine,
    profile: &str,
    hash: &str,
) -> Vec<String> {
    let Some(baseline) = baseline_for(machine, profile) else {
        return Vec::new();
    };
    let mut problems = identity_problems(baseline, data.len(), hash);
    let adr_path = root.join(BASELINE_ADR);
    let adr = match std::fs::read_to_string(&adr_path) {
        Ok(adr) => adr,
        Err(error) => {
            problems.push(format!("cannot read {}: {error}", adr_path.display()));
            return problems;
        }
    };
    let mut required = vec![
        baseline.target.to_string(),
        baseline.profile.to_string(),
        baseline.bytes.to_string(),
        baseline.sha256.to_string(),
        baseline.evidence.to_string(),
    ];
    if let Some(startup_us) = baseline.startup_us {
        required.push(startup_us.to_string());
    }
    // All values and the review marker must occur together. A hash pasted elsewhere in the ADR is
    // not an annotation for this baseline row.
    let documented = adr.lines().any(|line| {
        line.contains(baseline.annotation)
            && required.iter().all(|value| line.contains(value.as_str()))
    });
    if !documented {
        problems.push(format!(
            "{} lacks one ADR row containing the target/profile, size, hash, evidence, startup (when recorded), and annotation {} for this baseline",
            adr_path.display(),
            baseline.annotation
        ));
    }
    problems
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A leaf of the resource tree, including its ordinal type, name, and language when present.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Resource<'data> {
    pub kind: Option<u16>,
    pub name: Option<u16>,
    pub language: Option<u16>,
    pub content: &'data [u8],
}

struct Image {
    problems: Vec<String>,
    /// Names of the imported and delay-loaded DLLs.
    imports: Vec<String>,
    machine: pe::Machine,
}

fn inspect(data: &[u8], allowed: &[&str]) -> Result<Image, String> {
    let file = PeFile64::parse(data).map_err(|error| format!("not a 64-bit PE image: {error}"))?;
    let mut problems = Vec::new();
    let headers = file.nt_headers();
    let machine = headers.file_header().machine.get(LE);
    if machine != pe::IMAGE_FILE_MACHINE_AMD64 && machine != pe::IMAGE_FILE_MACHINE_ARM64 {
        let code = machine.0;
        problems.push(format!("machine 0x{code:04x} is neither x64 nor ARM64"));
    }
    let characteristics = headers.file_header().characteristics.get(LE);
    if characteristics.0 & pe::IMAGE_FILE_RELOCS_STRIPPED.0 != 0 {
        problems.push("relocations are stripped, so ASLR cannot work".to_string());
    }
    let optional = headers.optional_header();
    if optional.subsystem() != pe::IMAGE_SUBSYSTEM_WINDOWS_GUI {
        problems.push("the subsystem is not WINDOWS (GUI)".to_string());
    }
    let mitigations = [
        (
            pe::IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA,
            "high-entropy ASLR",
        ),
        (
            pe::IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE,
            "ASLR (/DYNAMICBASE)",
        ),
        (pe::IMAGE_DLLCHARACTERISTICS_NX_COMPAT, "DEP (/NXCOMPAT)"),
        (pe::IMAGE_DLLCHARACTERISTICS_GUARD_CF, "Control Flow Guard"),
    ];
    for (flag, mitigation) in mitigations {
        if optional.dll_characteristics().0 & flag.0 == 0 {
            problems.push(format!("{mitigation} is not enabled"));
        }
    }
    let com = pe::IMAGE_DIRECTORY_ENTRY_COM_DESCRIPTOR;
    if file.data_directory(com).is_some() {
        problems.push("has a COM descriptor directory (.NET code)".to_string());
    }
    let imports = imports(&file)?;
    for dll in &imports {
        let lower = dll.to_ascii_lowercase();
        if lower.starts_with("vcruntime") || lower.starts_with("msvcp") {
            problems.push(format!(
                "imports {dll}: the C runtime is not linked statically"
            ));
        } else if !allowed.contains(&lower.as_str()) {
            problems.push(format!(
                "imports {dll}, which is not on the system DLL list"
            ));
        }
    }
    let mut manifests = 0;
    for resource in resources(&file)? {
        if resource.content.starts_with(b"MZ") || resource.content.starts_with(b"#!") {
            problems.push("a resource embeds a program or script".to_string());
        }
        if resource.kind == Some(pe::RT_MANIFEST) {
            manifests += 1;
            problems.extend(manifest_problems(resource.content));
        }
    }
    if manifests == 0 {
        problems.push("has no application manifest".to_string());
    }
    Ok(Image {
        problems,
        imports,
        machine,
    })
}

fn imports(file: &PeFile64) -> Result<Vec<String>, String> {
    let broken = |error: object::Error| format!("broken import table: {error}");
    let text = |name: &[u8]| String::from_utf8_lossy(name).into_owned();
    let mut names = Vec::new();
    if let Some(table) = file.import_table().map_err(broken)? {
        for descriptor in table.descriptors().map_err(broken)? {
            let descriptor = descriptor.map_err(broken)?;
            names.push(text(table.name(descriptor.name.get(LE)).map_err(broken)?));
        }
    }
    if let Some(table) = file.delay_load_import_table().map_err(broken)? {
        for descriptor in table.descriptors().map_err(broken)? {
            let descriptor = descriptor.map_err(broken)?;
            let name = table.name(descriptor.dll_name_rva.get(LE));
            names.push(text(name.map_err(broken)?));
        }
    }
    Ok(names)
}

/// Every leaf of the resource tree.
pub(crate) fn resources<'data>(file: &PeFile64<'data>) -> Result<Vec<Resource<'data>>, String> {
    let broken = |error: object::Error| format!("broken resources: {error}");
    let data = file.data();
    let sections = file.section_table();
    let directory = file
        .data_directories()
        .resource_directory(data, &sections)
        .map_err(broken)?;
    let Some(directory) = directory else {
        return Ok(Vec::new());
    };
    let mut leaves = Vec::new();
    let mut visited = 0;
    for entry in directory.root().map_err(broken)?.entries {
        let kind = match entry.name_or_id() {
            ResourceNameOrId::Id(id) => Some(id),
            ResourceNameOrId::Name(_) => None,
        };
        // Depth, resource name, language, and the node at that depth.
        let mut pending = vec![(0_usize, None, None, entry.data(directory).map_err(broken)?)];
        while let Some((depth, name, language, node)) = pending.pop() {
            visited += 1;
            if visited > MAX_RESOURCE_NODES {
                return Err("broken resources: the tree is too large".to_string());
            }
            match node {
                ResourceDirectoryEntryData::Table(table) => {
                    for child in table.entries {
                        let id = match child.name_or_id() {
                            ResourceNameOrId::Id(id) => Some(id),
                            ResourceNameOrId::Name(_) => None,
                        };
                        let (child_name, child_language) = match depth {
                            0 => (id, language),
                            1 => (name, id),
                            _ => (name, language),
                        };
                        pending.push((
                            depth + 1,
                            child_name,
                            child_language,
                            child.data(directory).map_err(broken)?,
                        ));
                    }
                }
                ResourceDirectoryEntryData::Data(leaf) => {
                    let size = leaf.size.get(LE) as usize;
                    let content = sections
                        .pe_data_at(data, leaf.offset_to_data.get(LE))
                        .and_then(|content| content.get(..size))
                        .ok_or("broken resources: data outside the image")?;
                    leaves.push(Resource {
                        kind,
                        name,
                        language,
                        content,
                    });
                }
            }
        }
    }
    Ok(leaves)
}

/// Settings that the application manifest must contain.
fn manifest_problems(manifest: &[u8]) -> Vec<String> {
    let xml = String::from_utf8_lossy(manifest).to_ascii_lowercase();
    let has = |name: &str, test: &dyn Fn(&str, &str) -> bool| {
        elements(&xml).any(|(local, attributes, text)| local == name && test(attributes, text))
    };
    let required = [
        (
            "PerMonitorV2 DPI awareness",
            has("dpiawareness", &|_, text| text.contains("permonitorv2")),
        ),
        (
            "longPathAware",
            has("longpathaware", &|_, text| text == "true"),
        ),
        (
            "the UTF-8 activeCodePage",
            has("activecodepage", &|_, text| text == "utf-8"),
        ),
        (
            "supportedOS for Windows 10 and 11",
            has("supportedos", &|attributes, _| {
                attributes.contains(WINDOWS_10_ID)
            }),
        ),
        (
            "requestedExecutionLevel asInvoker",
            has("requestedexecutionlevel", &|attributes, _| {
                attributes.contains("asinvoker")
            }),
        ),
    ];
    required
        .iter()
        .filter(|(_, found)| !found)
        .map(|(what, _)| format!("the manifest lacks {what}"))
        .collect()
}

/// Start tags of a lower-case XML text as (local name, attributes, following text).
fn elements(xml: &str) -> impl Iterator<Item = (&str, &str, &str)> {
    xml.split('<').filter_map(|part| {
        let (tag, text) = part.split_once('>')?;
        if tag.starts_with(['/', '!', '?']) {
            return None;
        }
        let (name, attributes) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let local = name.trim_end_matches('/').rsplit(':').next()?;
        Some((local, attributes, text.trim()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Address of the only section of the test image.
    const BASE: u32 = 0x1000;
    const MITIGATED: u16 = 0x0020 | 0x0040 | 0x0100 | 0x4000;
    const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application>
  </compatibility>
  <asmv3:application xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
    <asmv3:windowsSettings>
      <dpiAwareness>PerMonitorV2</dpiAwareness>
      <ws2:longPathAware>true</ws2:longPathAware>
      <activeCodePage>UTF-8</activeCodePage>
    </asmv3:windowsSettings>
  </asmv3:application>
  <trustInfo><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
</assembly>"#;

    /// A minimal PE32+ program with one section.
    struct Program {
        subsystem: u16,
        flags: u16,
        imports: Vec<&'static str>,
        delay_imports: Vec<&'static str>,
        /// (resource type, content)
        resources: Vec<(u16, Vec<u8>)>,
        dotnet: bool,
    }

    fn good() -> Program {
        Program {
            subsystem: 2,
            flags: MITIGATED,
            imports: vec!["KERNEL32.dll", "USER32.dll"],
            delay_imports: vec!["gdi32.dll"],
            resources: vec![(24, MANIFEST.as_bytes().to_vec())],
            dotnet: false,
        }
    }

    fn put16(buffer: &mut [u8], at: usize, value: u16) {
        buffer[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn put32(buffer: &mut [u8], at: usize, value: u32) {
        buffer[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    /// Appends aligned bytes to the section and returns their address.
    fn append(section: &mut Vec<u8>, bytes: &[u8]) -> u32 {
        section.resize(section.len().next_multiple_of(8), 0);
        let address = BASE + section.len() as u32;
        section.extend_from_slice(bytes);
        address
    }

    /// Import descriptors of `size` bytes each, with the DLL name address at `name_at`.
    fn descriptors(section: &mut Vec<u8>, dlls: &[&str], size: usize, name_at: usize) -> u32 {
        let mut table = vec![0; size * (dlls.len() + 1)];
        for (index, dll) in dlls.iter().enumerate() {
            let name = append(section, format!("{dll}\0").as_bytes());
            put32(&mut table, index * size + name_at, name);
            // Mark the descriptor as used: `FirstThunk` or the delay-load `Attributes`.
            let marker = if size == 20 { 16 } else { 0 };
            put32(&mut table, index * size + marker, 1);
        }
        append(section, &table)
    }

    /// A resource directory with one name and one language for every type.
    fn resource_tree(section: &mut Vec<u8>, resources: &[(u16, Vec<u8>)]) -> (u32, u32) {
        const TABLE: u32 = 0x8000_0000;
        let count = resources.len();
        let root = 16 + 8 * count;
        let mut tree = vec![0; root + 64 * count];
        put16(&mut tree, 14, count as u16);
        for (index, (kind, content)) in resources.iter().enumerate() {
            let data = append(section, content);
            let name = root + 64 * index;
            let (language, leaf) = (name + 24, name + 48);
            put32(&mut tree, 16 + 8 * index, u32::from(*kind));
            put32(&mut tree, 20 + 8 * index, TABLE | name as u32);
            put16(&mut tree, name + 14, 1);
            put32(&mut tree, name + 16, 1);
            put32(&mut tree, name + 20, TABLE | language as u32);
            put16(&mut tree, language + 14, 1);
            put32(&mut tree, language + 16, 0x409);
            put32(&mut tree, language + 20, leaf as u32);
            put32(&mut tree, leaf, data);
            put32(&mut tree, leaf + 4, content.len() as u32);
        }
        (append(section, &tree), tree.len() as u32)
    }

    fn build(program: &Program) -> Vec<u8> {
        let mut section = Vec::new();
        let mut directories = [(0u32, 0u32); 16];
        let imports = descriptors(&mut section, &program.imports, 20, 12);
        directories[1] = (imports, 20 * (program.imports.len() as u32 + 1));
        if !program.delay_imports.is_empty() {
            let delayed = descriptors(&mut section, &program.delay_imports, 32, 4);
            directories[13] = (delayed, 32 * (program.delay_imports.len() as u32 + 1));
        }
        if !program.resources.is_empty() {
            directories[2] = resource_tree(&mut section, &program.resources);
        }
        if program.dotnet {
            directories[14] = (append(&mut section, &[0; 72]), 72);
        }
        let virtual_size = section.len() as u32;
        section.resize(section.len().next_multiple_of(0x200), 0);

        let mut headers = vec![0; 0x200];
        headers[..2].copy_from_slice(b"MZ");
        put32(&mut headers, 0x3c, 64);
        headers[64..68].copy_from_slice(b"PE\0\0");
        // File header.
        put16(&mut headers, 68, 0x8664);
        put16(&mut headers, 70, 1);
        put16(&mut headers, 84, 240);
        put16(&mut headers, 86, 0x22);
        // Optional header.
        let optional = 88;
        put16(&mut headers, optional, 0x20b);
        put32(&mut headers, optional + 32, 0x1000);
        put32(&mut headers, optional + 36, 0x200);
        put32(
            &mut headers,
            optional + 56,
            BASE + virtual_size.next_multiple_of(0x1000),
        );
        put32(&mut headers, optional + 60, 0x200);
        put16(&mut headers, optional + 68, program.subsystem);
        put16(&mut headers, optional + 70, program.flags);
        put32(&mut headers, optional + 108, 16);
        for (index, (address, size)) in directories.iter().enumerate() {
            put32(&mut headers, optional + 112 + 8 * index, *address);
            put32(&mut headers, optional + 116 + 8 * index, *size);
        }
        // Section header.
        let header = optional + 240;
        headers[header..header + 6].copy_from_slice(b".rdata");
        put32(&mut headers, header + 8, virtual_size);
        put32(&mut headers, header + 12, BASE);
        put32(&mut headers, header + 16, section.len() as u32);
        put32(&mut headers, header + 20, 0x200);
        put32(&mut headers, header + 36, 0x4000_0040);
        headers.extend(section);
        headers
    }

    fn inspected(program: &Program) -> Image {
        inspect(&build(program), SYSTEM_DLLS).expect("image")
    }

    #[test]
    fn accepts_a_conforming_program() {
        let image = inspected(&good());
        assert_eq!(image.problems, Vec::<String>::new());
        assert_eq!(image.imports, ["KERNEL32.dll", "USER32.dll", "gdi32.dll"]);
    }

    #[test]
    fn resource_reader_preserves_type_name_language_and_content() {
        let data = build(&good());
        let file = PeFile64::parse(data.as_slice()).expect("PE image");
        let leaves = resources(&file).expect("resource leaves");
        assert_eq!(leaves.len(), 1);
        let leaf = &leaves[0];
        assert_eq!(leaf.kind, Some(pe::RT_MANIFEST));
        assert_eq!(leaf.name, Some(1));
        assert_eq!(leaf.language, Some(0x0409));
        assert_eq!(leaf.content, MANIFEST.as_bytes());
    }

    #[test]
    fn rejects_every_violation() {
        let image = inspected(&Program {
            subsystem: 3,
            flags: 0,
            imports: vec!["kernel32.dll", "VCRUNTIME140.dll"],
            delay_imports: vec!["evil.dll"],
            resources: vec![(10, b"MZ embedded".to_vec())],
            dotnet: true,
        });
        let problems = image.problems.join("\n");
        for expected in [
            "not WINDOWS",
            "high-entropy ASLR",
            "/DYNAMICBASE",
            "/NXCOMPAT",
            "Control Flow Guard",
            "COM descriptor",
            "VCRUNTIME140.dll: the C runtime",
            "evil.dll, which is not on",
            "embeds a program",
            "no application manifest",
        ] {
            assert!(problems.contains(expected), "{expected}: {problems}");
        }
    }

    #[test]
    fn requires_the_manifest_settings() {
        assert_eq!(manifest_problems(MANIFEST.as_bytes()), Vec::<String>::new());
        let manifest = br#"<assembly><longPathAware>false</longPathAware></assembly>"#;
        assert_eq!(manifest_problems(manifest).len(), 5);
        let mut program = good();
        program.resources = vec![(24, manifest.to_vec())];
        assert_eq!(inspected(&program).problems.len(), 5);
    }

    #[test]
    fn rejects_files_that_are_not_64_bit_programs() {
        assert!(inspect(b"#!/bin/sh\n", SYSTEM_DLLS).is_err());
    }

    #[test]
    fn baseline_values_require_their_adr_annotation_and_startup() {
        let baseline = &BINARY_BASELINES[0];
        let root = std::env::temp_dir().join(format!("nalar-baseline-{}", std::process::id()));
        let adr = root.join(BASELINE_ADR);
        std::fs::create_dir_all(adr.parent().expect("ADR parent")).expect("ADR directory");
        let data = vec![0; baseline.bytes];
        let machine = pe::Machine(baseline.machine);
        let without_startup = format!(
            "{} {} {} {} {}",
            baseline.target, baseline.profile, baseline.bytes, baseline.sha256, baseline.evidence
        );
        let documented = format!(
            "{without_startup} {}",
            baseline.startup_us.expect("recorded startup")
        );
        std::fs::write(&adr, format!("{documented} {}", baseline.annotation)).expect("ADR");
        assert!(
            baseline_problems(&root, &data, machine, baseline.profile, baseline.sha256).is_empty(),
            "documented baseline should pass"
        );
        std::fs::write(&adr, format!("{without_startup} {}", baseline.annotation))
            .expect("ADR without startup");
        let problems = baseline_problems(&root, &data, machine, baseline.profile, baseline.sha256);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("lacks one ADR row")),
            "ADR without startup should fail: {problems:?}"
        );
        std::fs::write(&adr, documented).expect("ADR without annotation");
        let problems = baseline_problems(&root, &data, machine, baseline.profile, baseline.sha256);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("lacks one ADR row")),
            "{problems:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn release_reference_allows_dynamic_identity_but_debug_does_not() {
        let debug = BINARY_BASELINES[0];
        let release = BinaryBaseline {
            profile: "release",
            ..debug
        };
        assert!(
            !identity_problems(&debug, debug.bytes + 1, "different").is_empty(),
            "debug size/hash drift must remain a finding"
        );
        assert!(
            identity_problems(&release, release.bytes + 1, "different").is_empty(),
            "release reference rows must not become a cross-commit hash gate"
        );
    }

    #[test]
    fn prelaunch_structure_does_not_confuse_baseline_drift_with_pe_damage() {
        let root = std::env::temp_dir().join(format!("nalar-structure-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("directory");
        let path = root.join("Nalar.exe");
        std::fs::write(&path, build(&good())).expect("PE fixture");
        let structural = check_structure_at(&path, SYSTEM_DLLS).expect("structural check");
        assert!(structural.findings.is_empty(), "{:?}", structural.findings);
        let complete = check_at(&root, &path, SYSTEM_DLLS).expect("complete check");
        assert!(
            complete
                .findings
                .iter()
                .any(|finding| finding.message.contains("differs from recorded")),
            "{:?}",
            complete.findings
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
