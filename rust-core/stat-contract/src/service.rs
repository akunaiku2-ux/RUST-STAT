//! Shapes of the `stat-api` surface (A.7.1, A.7.4, A.7.7).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{EngineError, MethodDescriptor, MethodResult};

/// The answer of `engine_info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EngineInfo {
    pub engine_version: String,
    pub contract_version: String,
    pub git_sha: String,
    pub methods_implemented: Vec<String>,
    pub methods_planned: Vec<String>,
}

/// The answer of `list_methods`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Catalog {
    pub contract: String,
    pub methods: Vec<MethodDescriptor>,
}

/// One entry of `list_sample_datasets`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SampleDataset {
    pub id: String,
    pub title_id: String,
    pub title_en: String,
    pub description_id: String,
    pub description_en: String,
    pub suitable_for: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

/// The answer of `Job::poll`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct JobStatus {
    pub state: JobState,
    /// Percent, 0 to 100.
    pub progress: u8,
    pub stage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<MethodResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<EngineError>,
}
