//! Data-location selection and the small amount of runtime state written by the current halo.
//!
//! The resolution rules are independent of Win32 so their security-sensitive path behaviour can be
//! tested on every CI host. Actual directory/report writes are exercised again by the Windows lane.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::build_info::BuildInfo;

const PORTABLE_ARGUMENT: &str = "--portable";
const PORTABLE_MARKER: &str = "portable.mode";
const DATA_DIRECTORY: &str = "NalarData";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataMode {
    Portable,
    Standard,
}

impl DataMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Portable => "portable",
            Self::Standard => "standard",
        }
    }
}

/// Resolved locations before any directory is created.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataLocation {
    mode: DataMode,
    settings: PathBuf,
    local: PathBuf,
}

impl DataLocation {
    pub fn mode(&self) -> DataMode {
        self.mode
    }

    pub fn settings(&self) -> &Path {
        &self.settings
    }

    pub fn local(&self) -> &Path {
        &self.local
    }

    fn portable(executable: &Path) -> Result<Self, String> {
        let parent = executable.parent().ok_or_else(|| {
            format!(
                "cannot locate the directory beside {}",
                executable.display()
            )
        })?;
        if !parent.is_absolute() {
            return Err(format!(
                "portable executable path must be absolute: {}",
                executable.display()
            ));
        }
        let root = parent.join(DATA_DIRECTORY);
        Ok(Self {
            mode: DataMode::Portable,
            settings: root.join("settings"),
            local: root.join("local"),
        })
    }

    fn standard(roaming: Option<&OsStr>, local: Option<&OsStr>) -> Result<Self, String> {
        let roaming = standard_root(roaming, "APPDATA")?;
        let local = standard_root(local, "LOCALAPPDATA")?;
        Ok(Self {
            mode: DataMode::Standard,
            settings: roaming.join("Nalar"),
            local: local.join("Nalar"),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "mode": self.mode.as_str(),
            "settings_dir": path_text(&self.settings),
            "local_dir": path_text(&self.local),
        })
    }
}

/// The requested and active modes can differ after a documented portable-write fallback.
#[derive(Clone, Debug)]
pub struct RuntimeData {
    requested: DataMode,
    location: DataLocation,
    warning: Option<String>,
    build: BuildInfo,
    executable: PathBuf,
}

impl RuntimeData {
    /// Resolves the real process executable, arguments, marker and environment, then initialises the
    /// selected stores. Unknown arguments fail explicitly instead of being mistaken for `--portable`.
    pub fn from_env(build: BuildInfo) -> Result<Self, String> {
        let executable = std::env::current_exe()
            .map_err(|error| format!("cannot locate the running Nalar.exe: {error}"))?;
        let mut portable_argument = false;
        for argument in std::env::args_os().skip(1) {
            if argument == OsStr::new(PORTABLE_ARGUMENT) {
                portable_argument = true;
            } else {
                return Err(format!(
                    "unsupported argument `{}`; only `--portable` is accepted by this halo",
                    argument.to_string_lossy()
                ));
            }
        }
        let marker = executable
            .parent()
            .ok_or_else(|| "the running executable has no parent directory".to_string())?
            .join(PORTABLE_MARKER);
        let marker_present = match std::fs::metadata(&marker) {
            Ok(metadata) if metadata.is_file() => true,
            Ok(_) => {
                return Err(format!(
                    "portable marker {} is not a file",
                    marker.display()
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => {
                return Err(format!(
                    "cannot inspect portable marker {}: {error}",
                    marker.display()
                ));
            }
        };
        let roaming = std::env::var_os("APPDATA");
        let local = std::env::var_os("LOCALAPPDATA");
        Self::initialize(
            &executable,
            portable_argument,
            marker_present,
            roaming.as_deref(),
            local.as_deref(),
            build,
        )
    }

    /// Dependency-injected form used by host-independent tests and the real entry point.
    fn initialize(
        executable: &Path,
        portable_argument: bool,
        marker_present: bool,
        roaming: Option<&OsStr>,
        local: Option<&OsStr>,
        build: BuildInfo,
    ) -> Result<Self, String> {
        let requested = resolve(
            executable,
            portable_argument,
            marker_present,
            roaming,
            local,
        )?;
        let requested_mode = requested.mode;
        match write_runtime_state(executable, &requested, requested_mode, &build) {
            Ok(()) => Ok(Self {
                requested: requested_mode,
                location: requested,
                warning: None,
                build,
                executable: executable.to_path_buf(),
            }),
            Err(portable_error) if requested_mode == DataMode::Portable => {
                let fallback = DataLocation::standard(roaming, local).map_err(|standard_error| {
                    format!(
                        "portable data failed: {portable_error}; standard fallback is unavailable: {standard_error}"
                    )
                })?;
                write_runtime_state(executable, &fallback, requested_mode, &build).map_err(|standard_error| {
                    format!(
                        "portable data failed: {portable_error}; standard fallback also failed: {standard_error}"
                    )
                })?;
                let warning = format!(
                    "Portable data at {} could not be written: {portable_error}. \
                     Nalar fell back to standard mode. Settings: {}; local data: {}. \
                     Move Nalar.exe to a writable folder or choose a writable standard data location.",
                    fallback_portable_root(executable).display(),
                    fallback.settings.display(),
                    fallback.local.display()
                );
                Ok(Self {
                    requested: requested_mode,
                    location: fallback,
                    warning: Some(warning),
                    build,
                    executable: executable.to_path_buf(),
                })
            }
            Err(error) => Err(format!("cannot initialise standard Nalar data: {error}")),
        }
    }

    pub fn location(&self) -> &DataLocation {
        &self.location
    }

    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    pub fn build(&self) -> &BuildInfo {
        &self.build
    }

    pub fn to_json(&self) -> Value {
        let mut value = self.location.to_json();
        value["requested_mode"] = json!(self.requested.as_str());
        value["active_mode"] = json!(self.location.mode.as_str());
        value["fallback_warning"] = json!(self.warning);
        value["executable"] = json!(path_text(&self.executable));
        value["build"] = self.build.to_json();
        value
    }
}

fn resolve(
    executable: &Path,
    portable_argument: bool,
    marker_present: bool,
    roaming: Option<&OsStr>,
    local: Option<&OsStr>,
) -> Result<DataLocation, String> {
    if portable_argument || marker_present {
        DataLocation::portable(executable)
    } else {
        DataLocation::standard(roaming, local)
    }
}

fn standard_root(value: Option<&OsStr>, name: &str) -> Result<PathBuf, String> {
    let value = value.ok_or_else(|| format!("{name} is not set; cannot select standard data"))?;
    if value.is_empty() {
        return Err(format!("{name} is empty; cannot select standard data"));
    }
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err(format!(
            "{name} must be an absolute path, got `{}`",
            path.display()
        ));
    }
    Ok(path)
}

fn fallback_portable_root(executable: &Path) -> PathBuf {
    executable
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(DATA_DIRECTORY)
}

/// Writes one truthful report in each store. These are runtime diagnostics, not fabricated user
/// settings or statistical data; future application features can add their own files beside them.
fn write_runtime_state(
    executable: &Path,
    location: &DataLocation,
    requested: DataMode,
    build: &BuildInfo,
) -> Result<(), String> {
    for (name, directory) in [("settings", &location.settings), ("local", &location.local)] {
        std::fs::create_dir_all(directory).map_err(|error| {
            format!("cannot create {} data directory {}: {error}", name, directory.display())
        })?;
        let report = json!({
            "schema": 1,
            "store": name,
            "requested_mode": requested.as_str(),
            "active_mode": location.mode.as_str(),
            "executable": path_text(executable),
            "settings_dir": path_text(&location.settings),
            "local_dir": path_text(&location.local),
            "build": build.to_json(),
        });
        let path = directory.join("runtime.json");
        let bytes = serde_json::to_vec_pretty(&report)
            .map_err(|error| format!("cannot encode runtime report: {error}"))?;
        std::fs::write(&path, bytes)
            .map_err(|error| format!("cannot write runtime report {}: {error}", path.display()))?;
    }
    Ok(())
}

fn path_text(path: &Path) -> String {
    path.as_os_str().to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> BuildInfo {
        BuildInfo::from_env().expect("local build identity")
    }

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "nalar-data-{name}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("scratch directory");
        root
    }

    fn absolute(root: &Path, name: &str) -> OsString {
        root.join(name).into_os_string()
    }

    #[test]
    fn marker_or_exact_flag_selects_only_the_adjacent_portable_root() {
        let root = scratch("resolve-portable");
        let executable = root.join("package").join("Nalar.exe");
        let roaming = absolute(&root, "roaming");
        let local = absolute(&root, "local");
        for (flag, marker) in [(true, false), (false, true), (true, true)] {
            let found = resolve(
                &executable,
                flag,
                marker,
                Some(&roaming),
                Some(&local),
            )
            .expect("portable resolution");
            assert_eq!(found.mode(), DataMode::Portable);
            assert_eq!(
                found.settings(),
                executable.parent().unwrap().join("NalarData/settings")
            );
            assert_eq!(
                found.local(),
                executable.parent().unwrap().join("NalarData/local")
            );
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn standard_mode_uses_both_absolute_windows_roots_and_rejects_ambiguous_values() {
        let root = scratch("resolve-standard");
        let executable = root.join("Nalar.exe");
        let roaming = absolute(&root, "roaming");
        let local = absolute(&root, "local");
        let found = resolve(&executable, false, false, Some(&roaming), Some(&local))
            .expect("standard resolution");
        assert_eq!(found.mode(), DataMode::Standard);
        assert_eq!(found.settings(), root.join("roaming/Nalar"));
        assert_eq!(found.local(), root.join("local/Nalar"));
        for (roaming, local) in [
            (None, Some(local.as_os_str())),
            (Some(roaming.as_os_str()), None),
            (Some(OsStr::new("")), Some(local.as_os_str())),
            (Some(OsStr::new("relative")), Some(local.as_os_str())),
        ] {
            assert!(resolve(&executable, false, false, roaming, local).is_err());
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn portable_initialisation_writes_reports_only_below_nalar_data() {
        let root = scratch("write-portable");
        let package = root.join("package");
        std::fs::create_dir_all(&package).expect("package");
        let executable = package.join("Nalar.exe");
        std::fs::write(&executable, b"MZ test fixture").expect("executable fixture");
        let runtime = RuntimeData::initialize(
            &executable,
            false,
            true,
            None,
            None,
            build(),
        )
        .expect("portable initialisation");
        assert_eq!(runtime.location().mode(), DataMode::Portable);
        assert!(runtime.warning().is_none());
        for path in [
            package.join("NalarData/settings/runtime.json"),
            package.join("NalarData/local/runtime.json"),
        ] {
            let report: Value = serde_json::from_slice(&std::fs::read(&path).expect("report"))
                .expect("runtime JSON");
            assert_eq!(report["active_mode"], json!("portable"));
            assert_eq!(report["build"]["version"], json!(env!("CARGO_PKG_VERSION")));
        }
        assert!(!root.join("roaming").exists());
        assert!(!root.join("local").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn portable_write_failure_falls_back_with_an_observable_warning() {
        let root = scratch("fallback");
        let package = root.join("package");
        std::fs::create_dir_all(&package).expect("package");
        let executable = package.join("Nalar.exe");
        std::fs::write(&executable, b"MZ test fixture").expect("executable fixture");
        // A file at the directory path deterministically obstructs creation on every host. This
        // tests the fallback branch; it is not represented as a Windows ACL/read-only test.
        std::fs::write(package.join(DATA_DIRECTORY), b"obstruction").expect("obstruction");
        let roaming = absolute(&root, "roaming");
        let local = absolute(&root, "local");
        let runtime = RuntimeData::initialize(
            &executable,
            false,
            true,
            Some(&roaming),
            Some(&local),
            build(),
        )
        .expect("standard fallback");
        assert_eq!(runtime.requested, DataMode::Portable);
        assert_eq!(runtime.location().mode(), DataMode::Standard);
        let warning = runtime.warning().expect("fallback warning");
        assert!(warning.contains("fell back to standard mode"), "{warning}");
        assert_eq!(runtime.to_json()["requested_mode"], json!("portable"));
        assert_eq!(runtime.to_json()["active_mode"], json!("standard"));
        assert!(root.join("roaming/Nalar/runtime.json").is_file());
        assert!(root.join("local/Nalar/runtime.json").is_file());
        assert_eq!(
            std::fs::read(package.join(DATA_DIRECTORY)).expect("unchanged obstruction"),
            b"obstruction"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn standard_failure_is_not_silently_relabelled_as_portable() {
        let root = scratch("standard-error");
        let executable = root.join("Nalar.exe");
        let error = RuntimeData::initialize(&executable, false, false, None, None, build())
            .expect_err("missing standard roots");
        assert!(error.contains("APPDATA"), "{error}");
        let _ = std::fs::remove_dir_all(root);
    }

}
