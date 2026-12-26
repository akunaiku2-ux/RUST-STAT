//! Data shapes of A.7.3: the dataset description and windows of rows.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{DType, Measure, MissingRule};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ColumnInfo {
    pub index: u32,
    pub name: String,
    pub label: Option<String>,
    pub dtype: DType,
    pub measure: Measure,
    /// Labels by code, the code written as in the data.
    pub value_labels: BTreeMap<String, String>,
    pub user_missing: Vec<MissingRule>,
    /// System and user-defined missing values.
    pub n_missing: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DatasetInfo {
    pub dataset_id: String,
    pub name: String,
    pub n_rows: u64,
    pub n_cols: u32,
    /// Grows with every operation that changes the dataset.
    pub revision: u64,
    pub can_undo: bool,
    pub can_redo: bool,
    pub filter_active: bool,
    pub weight_col: Option<String>,
    pub split_cols: Vec<String>,
    pub columns: Vec<ColumnInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct WindowColumn {
    pub index: u32,
    pub name: String,
    /// `null` is a system-missing value; dates are `YYYY-MM-DD` texts.
    pub values: Vec<Value>,
    pub user_missing_flags: Vec<bool>,
}

/// The rows `offset..offset + row_count` of some columns, without regard to the filter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RowsWindow {
    pub dataset_id: String,
    pub revision: u64,
    pub offset: u64,
    pub row_count: u32,
    pub columns: Vec<WindowColumn>,
}
