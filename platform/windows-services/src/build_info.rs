//! Compile-time identity supplied by the release lane and visible in the window/runtime report.

use serde_json::{Value, json};

/// Identity of one binary. Local builds use explicit `unknown`/`development` values rather than
/// borrowing metadata from an unrelated CI run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildInfo {
    version: String,
    commit: String,
    date: String,
    run_id: String,
    run_attempt: String,
    channel: String,
    target: String,
}

impl BuildInfo {
    /// Reads values captured by rustc. `windows-services/build.rs` makes Cargo refresh this crate
    /// when any of the variables changes.
    pub fn from_env() -> Result<Self, String> {
        Self::new(
            env!("CARGO_PKG_VERSION"),
            option_env!("NALAR_BUILD_COMMIT").unwrap_or("unknown"),
            option_env!("NALAR_BUILD_DATE").unwrap_or("unknown"),
            option_env!("NALAR_BUILD_RUN_ID").unwrap_or("local"),
            option_env!("NALAR_BUILD_RUN_ATTEMPT").unwrap_or("local"),
            option_env!("NALAR_BUILD_CHANNEL").unwrap_or("development"),
            option_env!("NALAR_BUILD_TARGET").unwrap_or(std::env::consts::ARCH),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn new(
        version: &str,
        commit: &str,
        date: &str,
        run_id: &str,
        run_attempt: &str,
        channel: &str,
        target: &str,
    ) -> Result<Self, String> {
        for (name, value) in [
            ("version", version),
            ("commit", commit),
            ("date", date),
            ("run ID", run_id),
            ("run attempt", run_attempt),
            ("channel", channel),
            ("target", target),
        ] {
            if value.is_empty() {
                return Err(format!("build {name} is empty"));
            }
            if let Some(character) = value.chars().find(|character| character.is_control()) {
                return Err(format!(
                    "build {name} contains control character {character:?}"
                ));
            }
        }
        if commit != "unknown"
            && (commit.len() != 40
                || !commit
                    .chars()
                    .all(|character| character.is_ascii_hexdigit()))
        {
            return Err("build commit must be 40 hexadecimal characters or `unknown`".to_string());
        }
        if !matches!(channel, "development" | "nightly") {
            return Err(format!("unsupported build channel `{channel}`"));
        }
        Ok(Self {
            version: version.to_string(),
            commit: commit.to_string(),
            date: date.to_string(),
            run_id: run_id.to_string(),
            run_attempt: run_attempt.to_string(),
            channel: channel.to_string(),
            target: target.to_string(),
        })
    }

    pub fn commit(&self) -> &str {
        &self.commit
    }

    pub fn is_nightly(&self) -> bool {
        self.channel == "nightly"
    }

    /// The title contains every identity field required for a Nightly build. Development builds are
    /// labelled as such instead of acquiring a fabricated commit or Nightly marker.
    pub fn title(&self) -> String {
        let channel = if self.is_nightly() {
            "NIGHTLY"
        } else {
            "DEVELOPMENT"
        };
        format!(
            "Nalar {} {} {} {} {} {} — Windows Rust hello",
            self.version, channel, self.commit, self.date, self.target, self.run_id
        )
    }

    pub fn to_json(&self) -> Value {
        json!({
            "version": self.version,
            "commit": self.commit,
            "date": self.date,
            "run_id": self.run_id,
            "run_attempt": self.run_attempt,
            "channel": self.channel,
            "target": self.target,
            "architecture": std::env::consts::ARCH,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    fn nightly() -> BuildInfo {
        BuildInfo::new(
            "0.1.0",
            COMMIT,
            "2026-12-22T01:02:03Z",
            "123456789",
            "2",
            "nightly",
            "x86_64-pc-windows-msvc",
        )
        .expect("valid build identity")
    }

    #[test]
    fn nightly_title_and_report_carry_the_full_identity() {
        let build = nightly();
        let title = build.title();
        for expected in [
            "0.1.0",
            "NIGHTLY",
            COMMIT,
            "2026-12-22T01:02:03Z",
            "x86_64-pc-windows-msvc",
            "123456789",
        ] {
            assert!(title.contains(expected), "missing {expected}: {title}");
        }
        assert_eq!(build.to_json()["commit"], json!(COMMIT));
        assert_eq!(build.to_json()["run_attempt"], json!("2"));
        assert_eq!(build.commit(), COMMIT);
        assert!(build.is_nightly());
    }

    #[test]
    fn rejects_ambiguous_or_unsafe_identity() {
        assert!(BuildInfo::new("0.1.0", "short", "date", "1", "1", "nightly", "x64").is_err());
        assert!(BuildInfo::new("0.1.0", COMMIT, "bad\ntitle", "1", "1", "nightly", "x64").is_err());
        assert!(BuildInfo::new("0.1.0", COMMIT, "date", "1", "1", "stable", "x64").is_err());
        assert!(BuildInfo::new("", COMMIT, "date", "1", "1", "nightly", "x64").is_err());
    }
}
