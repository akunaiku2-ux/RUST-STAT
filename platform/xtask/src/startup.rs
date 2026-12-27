//! Host-observed startup evidence for the Windows smoke lane.
//!
//! The metric is deliberately named after the Win32 API that produces it. It is not a cold-cache,
//! first-pixel, hardware, or UI-responsiveness benchmark.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

pub const METRIC: &str = "WaitForInputIdle";
pub const DEFINITION: &str =
    "host monotonic time from immediately before Command::spawn until WaitForInputIdle returns 0";
pub const LIMITATIONS: &str =
    "not a cold-cache, first-pixel, hardware, or UI-responsiveness benchmark";
pub const HOSTED_RUNNER: &str = "github-actions-hosted";
pub const LOCAL_RUNNER: &str = "local-windows";

/// The self-describing JSON artifact written next to `Nalar.exe`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Evidence {
    pub target: String,
    pub profile: String,
    pub runner: String,
    pub startup_us: u64,
    pub process_wall_us: u64,
    pub binary_bytes: u64,
    pub sha256: String,
}

impl Evidence {
    /// Reads an artifact if present. A missing artifact is not evidence and returns `Ok(None)`.
    pub fn read(path: &Path) -> Result<Option<Self>, String> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
        };
        let value: Value = serde_json::from_slice(&bytes)
            .map_err(|error| format!("invalid startup report {}: {error}", path.display()))?;
        if required_string(&value, "metric")? != METRIC {
            return Err(format!("{} has the wrong startup metric", path.display()));
        }
        if required_string(&value, "definition")? != DEFINITION {
            return Err(format!(
                "{} has the wrong startup definition",
                path.display()
            ));
        }
        if required_string(&value, "limitations")? != LIMITATIONS {
            return Err(format!(
                "{} has the wrong startup limitations",
                path.display()
            ));
        }
        let evidence = Self {
            target: required_string(&value, "target")?,
            profile: required_string(&value, "profile")?,
            runner: required_string(&value, "runner")?,
            startup_us: required_u64(&value, "startup_us")?,
            process_wall_us: required_u64(&value, "process_wall_us")?,
            binary_bytes: required_u64(&value, "binary_bytes")?,
            sha256: required_string(&value, "sha256")?,
        };
        if evidence.target.is_empty()
            || evidence.profile.is_empty()
            || evidence.runner.is_empty()
            || evidence.sha256.len() != 64
            || evidence.startup_us == 0
            || evidence.process_wall_us < evidence.startup_us
        {
            return Err(format!(
                "{} has inconsistent startup fields",
                path.display()
            ));
        }
        Ok(Some(evidence))
    }

    /// Prevents an artifact from an older binary or architecture being presented as current evidence.
    pub fn matches(
        &self,
        target: &str,
        profile: &str,
        binary_bytes: usize,
        sha256: &str,
    ) -> Result<(), String> {
        if self.target != target {
            return Err(format!(
                "startup target {} does not match {target}",
                self.target
            ));
        }
        if self.profile != profile {
            return Err(format!(
                "startup profile {} does not match {profile}",
                self.profile
            ));
        }
        if self.binary_bytes != binary_bytes as u64 || self.sha256 != sha256 {
            return Err("startup artifact does not match the current binary size/hash".to_string());
        }
        Ok(())
    }

    fn to_json(&self) -> Value {
        json!({
            "metric": METRIC,
            "definition": DEFINITION,
            "limitations": LIMITATIONS,
            "target": self.target,
            "profile": self.profile,
            "runner": self.runner,
            "startup_us": self.startup_us,
            "startup_ms": self.startup_us as f64 / 1_000.0,
            "process_wall_us": self.process_wall_us,
            "process_wall_ms": self.process_wall_us as f64 / 1_000.0,
            "binary_bytes": self.binary_bytes,
            "sha256": self.sha256,
        })
    }
}

/// Measures the child from the host's pre-spawn instant through Win32 input-idle initialization.
pub fn measure(process_id: u32, started: Instant, timeout: Duration) -> Result<Duration, String> {
    #[cfg(windows)]
    {
        imp::measure(process_id, started, timeout)
    }
    #[cfg(not(windows))]
    {
        let _ = (process_id, started, timeout);
        Err("WaitForInputIdle startup measurement requires Windows".to_string())
    }
}

/// Inputs captured by the host around one real child process.
pub struct Measurement<'a> {
    pub target: &'a str,
    pub profile: &'a str,
    pub runner: &'a str,
    pub startup: Duration,
    pub process_wall: Duration,
    pub binary_bytes: usize,
    pub sha256: &'a str,
}

/// Writes the artifact only after the real smoke capture and clean close have passed.
pub fn write(path: &Path, measurement: Measurement<'_>) -> Result<Evidence, String> {
    let evidence = Evidence {
        target: measurement.target.to_string(),
        profile: measurement.profile.to_string(),
        runner: measurement.runner.to_string(),
        startup_us: micros(measurement.startup),
        process_wall_us: micros(measurement.process_wall),
        binary_bytes: measurement.binary_bytes as u64,
        sha256: measurement.sha256.to_string(),
    };
    if evidence.startup_us == 0 || evidence.process_wall_us < evidence.startup_us {
        return Err("the measured startup durations are inconsistent".to_string());
    }
    let bytes = serde_json::to_vec_pretty(&evidence.to_json())
        .map_err(|error| format!("cannot encode startup report: {error}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    std::fs::write(path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(evidence)
}

pub fn micros(duration: Duration) -> u64 {
    u64::try_from(duration.as_micros()).unwrap_or(u64::MAX)
}

pub fn milliseconds(micros: u64) -> String {
    format!("{:.3}", micros as f64 / 1_000.0)
}

fn required_string(value: &Value, key: &str) -> Result<String, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("startup report lacks string `{key}`"))
}

fn required_u64(value: &Value, key: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("startup report lacks unsigned integer `{key}`"))
}

#[cfg(windows)]
mod imp {
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, WAIT_FAILED, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, WaitForInputIdle,
    };

    fn last_error() -> u32 {
        // SAFETY: GetLastError has no preconditions and is read on the calling thread.
        #[allow(unsafe_code)]
        let error = unsafe { GetLastError() };
        error
    }

    pub fn measure(
        process_id: u32,
        started: Instant,
        timeout: Duration,
    ) -> Result<Duration, String> {
        // SAFETY: OpenProcess has plain integer arguments. The returned handle is owned by this
        // function and is closed on every path below; no pointer is borrowed from the child.
        #[allow(unsafe_code)]
        let handle = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION, 0, process_id) };
        if handle.is_null() {
            let error = last_error();
            return Err(format!(
                "OpenProcess for startup measurement pid={process_id} failed: Win32 error {error}"
            ));
        }
        let milliseconds = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: handle is a live process handle opened above; the timeout is a plain DWORD.
        #[allow(unsafe_code)]
        let result = unsafe { WaitForInputIdle(handle, milliseconds) };
        // Preserve the wait error before CloseHandle can overwrite the thread's last-error value.
        let wait_error = if result == WAIT_FAILED {
            last_error()
        } else {
            0
        };
        let elapsed = started.elapsed();
        // SAFETY: this function owns handle and closes it exactly once, including error paths.
        #[allow(unsafe_code)]
        let closed = unsafe { CloseHandle(handle) };
        if closed == 0 {
            let error = last_error();
            return Err(format!(
                "CloseHandle after startup measurement pid={process_id} failed: Win32 error {error}"
            ));
        }
        match result {
            0 => Ok(elapsed),
            WAIT_TIMEOUT => Err(format!(
                "WaitForInputIdle pid={process_id} exceeded {} ms",
                timeout.as_millis()
            )),
            WAIT_FAILED => Err(format!(
                "WaitForInputIdle pid={process_id} failed: Win32 error {wait_error}"
            )),
            other => Err(format!(
                "WaitForInputIdle pid={process_id} returned unexpected status {other}"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value() -> Value {
        json!({
            "metric": METRIC,
            "definition": DEFINITION,
            "limitations": LIMITATIONS,
            "target": "x86_64-pc-windows-msvc",
            "profile": "debug",
            "runner": HOSTED_RUNNER,
            "startup_us": 1_250,
            "process_wall_us": 2_000,
            "binary_bytes": 1_732_096,
            "sha256": "3c85dd21cc3fa8b60d4909e41f72acae34594ad5f8c49ed499fb22531a0e3f63"
        })
    }

    #[test]
    fn evidence_is_self_describing_and_bound_to_the_binary() {
        let path = std::env::temp_dir().join(format!("nalar-startup-{}.json", std::process::id()));
        let evidence = Evidence {
            target: "x86_64-pc-windows-msvc".to_string(),
            profile: "debug".to_string(),
            runner: HOSTED_RUNNER.to_string(),
            startup_us: 1_250,
            process_wall_us: 2_000,
            binary_bytes: 1_732_096,
            sha256: "3c85dd21cc3fa8b60d4909e41f72acae34594ad5f8c49ed499fb22531a0e3f63".to_string(),
        };
        let bytes = serde_json::to_vec_pretty(&evidence.to_json()).expect("JSON");
        std::fs::write(&path, bytes).expect("startup fixture");
        let read = Evidence::read(&path)
            .expect("read startup")
            .expect("present");
        assert_eq!(read, evidence);
        assert!(
            read.matches(
                "x86_64-pc-windows-msvc",
                "debug",
                1_732_096,
                "3c85dd21cc3fa8b60d4909e41f72acae34594ad5f8c49ed499fb22531a0e3f63"
            )
            .is_ok()
        );
        assert!(
            read.matches("aarch64-pc-windows-msvc", "debug", 1_732_096, &read.sha256)
                .is_err()
        );
        assert!(
            read.matches("x86_64-pc-windows-msvc", "release", 1_732_096, &read.sha256)
                .is_err()
        );
        let _ = std::fs::remove_file(&path);
        assert!(Evidence::read(&path).expect("missing").is_none());
        assert_eq!(value()["metric"], json!(METRIC));
    }

    #[test]
    fn durations_are_not_silently_truncated() {
        assert_eq!(micros(Duration::from_micros(1_250)), 1_250);
        assert_eq!(milliseconds(1_250), "1.250");
        assert_eq!(micros(Duration::MAX), u64::MAX);
    }
}
