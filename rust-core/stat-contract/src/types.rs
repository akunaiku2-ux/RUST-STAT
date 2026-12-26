//! Vocabulary shared by the catalog, the datasets and the requests.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The statistics package whose conventions a result follows.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Profile {
    #[default]
    Neutral,
    Spss,
    Stata,
    Eviews,
    Smartpls,
}

/// The level of measurement of a variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Measure {
    Nominal,
    Ordinal,
    Scale,
}

/// The storage type of a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum DType {
    F64,
    I64,
    Str,
    Bool,
    Date,
    Datetime,
}

/// A code of a variable: a number or a text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Scalar {
    Number(f64),
    Text(String),
}

/// A user-defined missing value (SPSS `MISSING VALUES`): one code or an inclusive range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum MissingRule {
    Value(Scalar),
    Range { lo: f64, hi: f64 },
}

impl MissingRule {
    /// Whether this rule declares the number `x` missing.
    pub fn matches_number(&self, x: f64) -> bool {
        match self {
            Self::Value(Scalar::Number(code)) => *code == x,
            Self::Value(Scalar::Text(_)) => false,
            Self::Range { lo, hi } => *lo <= x && x <= *hi,
        }
    }

    /// Whether this rule declares the text `value` missing.
    pub fn matches_text(&self, value: &str) -> bool {
        matches!(self, Self::Value(Scalar::Text(code)) if code == value)
    }
}
