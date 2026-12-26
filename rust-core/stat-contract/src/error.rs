//! Errors for people, with the standard codes of A.7.6.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The standard error codes. Codes may be added; none is renamed or removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub enum ErrorCode {
    #[serde(rename = "E_INVALID_REQUEST")]
    InvalidRequest,
    #[serde(rename = "E_UNKNOWN_METHOD")]
    UnknownMethod,
    #[serde(rename = "E_METHOD_NOT_IMPLEMENTED")]
    MethodNotImplemented,
    #[serde(rename = "E_DATASET_NOT_FOUND")]
    DatasetNotFound,
    #[serde(rename = "E_FILE_FORMAT_UNSUPPORTED")]
    FileFormatUnsupported,
    #[serde(rename = "E_FILE_IO")]
    FileIo,
    #[serde(rename = "E_TYPE_MISMATCH")]
    TypeMismatch,
    #[serde(rename = "E_ZERO_VARIANCE")]
    ZeroVariance,
    #[serde(rename = "E_SINGULAR_MATRIX")]
    SingularMatrix,
    #[serde(rename = "E_NOT_ENOUGH_OBS")]
    NotEnoughObs,
    #[serde(rename = "E_NO_CONVERGENCE")]
    NoConvergence,
    #[serde(rename = "E_CANCELLED")]
    Cancelled,
    #[serde(rename = "E_INTERNAL")]
    Internal,
}

impl ErrorCode {
    const ALL: [Self; 13] = [
        Self::InvalidRequest,
        Self::UnknownMethod,
        Self::MethodNotImplemented,
        Self::DatasetNotFound,
        Self::FileFormatUnsupported,
        Self::FileIo,
        Self::TypeMismatch,
        Self::ZeroVariance,
        Self::SingularMatrix,
        Self::NotEnoughObs,
        Self::NoConvergence,
        Self::Cancelled,
        Self::Internal,
    ];

    /// The spelling in JSON, for example `E_TYPE_MISMATCH`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "E_INVALID_REQUEST",
            Self::UnknownMethod => "E_UNKNOWN_METHOD",
            Self::MethodNotImplemented => "E_METHOD_NOT_IMPLEMENTED",
            Self::DatasetNotFound => "E_DATASET_NOT_FOUND",
            Self::FileFormatUnsupported => "E_FILE_FORMAT_UNSUPPORTED",
            Self::FileIo => "E_FILE_IO",
            Self::TypeMismatch => "E_TYPE_MISMATCH",
            Self::ZeroVariance => "E_ZERO_VARIANCE",
            Self::SingularMatrix => "E_SINGULAR_MATRIX",
            Self::NotEnoughObs => "E_NOT_ENOUGH_OBS",
            Self::NoConvergence => "E_NO_CONVERGENCE",
            Self::Cancelled => "E_CANCELLED",
            Self::Internal => "E_INTERNAL",
        }
    }

    /// The code with this spelling.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|code| code.as_str() == text)
    }
}

/// Something the user can do about a problem; the user interface shows it as a button.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct SuggestedAction {
    pub action_id: String,
    pub label_id: String,
    pub label_en: String,
    #[serde(default)]
    pub payload: Value,
}

impl SuggestedAction {
    pub fn new(
        action_id: impl Into<String>,
        label_id: impl Into<String>,
        label_en: impl Into<String>,
    ) -> Self {
        Self {
            action_id: action_id.into(),
            label_id: label_id.into(),
            label_en: label_en.into(),
            payload: Value::Null,
        }
    }

    #[must_use]
    pub fn with_payload(mut self, payload: impl Into<Value>) -> Self {
        self.payload = payload.into();
        self
    }
}

/// A failed operation, described in Indonesian and English. `Display` leaves out `technical`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct EngineError {
    pub code: ErrorCode,
    pub message_id: Box<str>,
    pub message_en: Box<str>,
    #[serde(default)]
    pub suggested_actions: Vec<SuggestedAction>,
    #[serde(default)]
    pub details: Map<String, Value>,
    /// For logs and diagnostics only; the user interface does not show it.
    #[serde(default)]
    pub technical: Box<str>,
}

impl EngineError {
    pub fn new(
        code: ErrorCode,
        message_id: impl Into<Box<str>>,
        message_en: impl Into<Box<str>>,
    ) -> Self {
        Self {
            code,
            message_id: message_id.into(),
            message_en: message_en.into(),
            suggested_actions: Vec::new(),
            details: Map::new(),
            technical: Box::default(),
        }
    }

    /// The error of a run that the user stopped.
    pub fn cancelled() -> Self {
        Self::new(
            ErrorCode::Cancelled,
            "Proses dibatalkan.",
            "The run was cancelled.",
        )
    }

    /// A defect of the engine; `technical` says what happened.
    pub fn internal(technical: impl Into<Box<str>>) -> Self {
        Self::new(
            ErrorCode::Internal,
            "Terjadi kesalahan di dalam mesin statistik.",
            "The statistics engine failed.",
        )
        .with_technical(technical)
    }

    #[must_use]
    pub fn with_action(mut self, action: SuggestedAction) -> Self {
        self.suggested_actions.push(action);
        self
    }

    #[must_use]
    pub fn with_detail(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.details.insert(key.to_string(), value.into());
        self
    }

    #[must_use]
    pub fn with_technical(mut self, technical: impl Into<Box<str>>) -> Self {
        self.technical = technical.into();
        self
    }

    /// The `error_json` of A.7.6.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self)
            .unwrap_or_else(|_| format!(r#"{{"code":"{}"}}"#, self.code.as_str()))
    }
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message_en)
    }
}

impl std::error::Error for EngineError {}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn codes_are_spelled_the_same_in_json_and_code() {
        for code in ErrorCode::ALL {
            assert_eq!(
                serde_json::to_value(code).expect("serialises"),
                code.as_str()
            );
            assert_eq!(ErrorCode::parse(code.as_str()), Some(code));
        }
        assert_eq!(ErrorCode::parse("E_NEW"), None);
    }

    #[test]
    fn display_does_not_reveal_technical_text() {
        let error = EngineError::internal("secret detail");
        assert_eq!(
            error.to_string(),
            "E_INTERNAL: The statistics engine failed."
        );
        assert!(error.to_json().contains("secret detail"));
    }

    #[test]
    fn error_json_has_the_fields_of_the_contract() {
        let error = EngineError::cancelled()
            .with_detail("step", 3)
            .with_action(SuggestedAction::new("retry", "Ulangi", "Retry"));
        let value: Value = serde_json::from_str(&error.to_json()).expect("valid JSON");
        assert_eq!(
            value,
            json!({
                "code": "E_CANCELLED",
                "message_id": "Proses dibatalkan.",
                "message_en": "The run was cancelled.",
                "suggested_actions": [
                    {"action_id": "retry", "label_id": "Ulangi", "label_en": "Retry", "payload": null}
                ],
                "details": {"step": 3},
                "technical": ""
            })
        );
    }
}
