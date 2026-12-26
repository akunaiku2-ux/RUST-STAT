//! The answer of `validate_request`, the variable type guard (A.7.5).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{ErrorCode, SuggestedAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A problem with a request. An error stops the run; `code` is then an `E_*` code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Issue {
    pub severity: Severity,
    pub slot: Option<String>,
    pub column: Option<String>,
    pub code: String,
    pub message_id: String,
    pub message_en: String,
    pub fix: Option<SuggestedAction>,
}

impl Issue {
    fn new(severity: Severity, code: &str, message_id: String, message_en: String) -> Self {
        Self {
            severity,
            slot: None,
            column: None,
            code: code.to_string(),
            message_id,
            message_en,
            fix: None,
        }
    }

    pub fn error(
        code: ErrorCode,
        message_id: impl Into<String>,
        message_en: impl Into<String>,
    ) -> Self {
        let message_id = message_id.into();
        Self::new(
            Severity::Error,
            code.as_str(),
            message_id,
            message_en.into(),
        )
    }

    pub fn warning(
        code: &str,
        message_id: impl Into<String>,
        message_en: impl Into<String>,
    ) -> Self {
        let message_id = message_id.into();
        Self::new(Severity::Warning, code, message_id, message_en.into())
    }

    pub fn info(code: &str, message_id: impl Into<String>, message_en: impl Into<String>) -> Self {
        let message_id = message_id.into();
        Self::new(Severity::Info, code, message_id, message_en.into())
    }

    #[must_use]
    pub fn with_slot(mut self, slot: &str) -> Self {
        self.slot = Some(slot.to_string());
        self
    }

    #[must_use]
    pub fn with_column(mut self, column: &str) -> Self {
        self.column = Some(column.to_string());
        self
    }

    #[must_use]
    pub fn with_fix(mut self, fix: SuggestedAction) -> Self {
        self.fix = Some(fix);
        self
    }
}

/// `ok` is true when no issue is an error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct ValidationReport {
    pub ok: bool,
    pub issues: Vec<Issue>,
}

impl Default for ValidationReport {
    fn default() -> Self {
        Self {
            ok: true,
            issues: Vec::new(),
        }
    }
}

impl ValidationReport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, issue: Issue) {
        self.ok &= issue.severity != Severity::Error;
        self.issues.push(issue);
    }

    /// Appends the issues of another report.
    pub fn merge(&mut self, other: Self) {
        for issue in other.issues {
            self.push(issue);
        }
    }

    pub fn first_error(&self) -> Option<&Issue> {
        self.issues
            .iter()
            .find(|issue| issue.severity == Severity::Error)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn only_errors_make_a_report_fail() {
        let mut report = ValidationReport::new();
        report.push(Issue::warning(
            "W_TIES",
            "Ada nilai sama.",
            "There are ties.",
        ));
        assert!(report.ok);
        let mut other = ValidationReport::new();
        other.push(
            Issue::error(ErrorCode::ZeroVariance, "Variasi nol.", "Zero variance.")
                .with_column("x"),
        );
        report.merge(other);
        assert!(!report.ok);
        assert_eq!(
            report.first_error().map(|issue| &*issue.code),
            Some("E_ZERO_VARIANCE")
        );
        let value = serde_json::to_value(&report).expect("serialises");
        assert_eq!(
            value["issues"][1],
            json!({
                "severity": "error", "slot": null, "column": "x", "code": "E_ZERO_VARIANCE",
                "message_id": "Variasi nol.", "message_en": "Zero variance.", "fix": null
            })
        );
    }
}
