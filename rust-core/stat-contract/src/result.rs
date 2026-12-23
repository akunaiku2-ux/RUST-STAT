//! The result of a method (A.7.3): tables, charts, text and model diagrams.
//!
//! Numbers are JSON numbers; a value that is not finite becomes `null`, and the block says why in a
//! note. `serde_json::Value::from(f64)` does that conversion.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Profile, Reference};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Warning {
    pub code: String,
    pub message_id: String,
    pub message_en: String,
}

/// The output of a method. The engine sets `contract`, `method_id`, `profile`, `seed`,
/// `engine_version` and `options_effective` after the run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MethodResult {
    pub contract: String,
    pub method_id: String,
    pub profile: Profile,
    pub seed: u64,
    pub engine_version: String,
    pub options_effective: Map<String, Value>,
    pub warnings: Vec<Warning>,
    pub blocks: Vec<Block>,
    pub references: Vec<Reference>,
}

impl MethodResult {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, block: impl Into<Block>) {
        self.blocks.push(block.into());
    }

    pub fn warn(&mut self, code: &str, message_id: &str, message_en: &str) {
        self.warnings.push(Warning {
            code: code.to_string(),
            message_id: message_id.to_string(),
            message_en: message_en.to_string(),
        });
    }
}

/// One part of a result, shown in order. Consumers skip kinds they do not know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Block {
    Table(Table),
    Chart(Chart),
    Text(Text),
    ModelResult(ModelResult),
}

impl From<Table> for Block {
    fn from(table: Table) -> Self {
        Self::Table(table)
    }
}

impl From<Chart> for Block {
    fn from(chart: Chart) -> Self {
        Self::Chart(chart)
    }
}

impl From<Text> for Block {
    fn from(text: Text) -> Self {
        Self::Text(text)
    }
}

impl From<ModelResult> for Block {
    fn from(model: ModelResult) -> Self {
        Self::ModelResult(model)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
    Right,
}

/// How a cell is printed: a number, a whole number, a p-value or a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ColumnFormat {
    Num,
    Int,
    P,
    Text,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub align: Align,
    pub format: ColumnFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u32>,
}

impl TableColumn {
    fn new(key: &str, label: &str, align: Align, format: ColumnFormat) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            align,
            format,
            decimals: None,
        }
    }

    pub fn text(key: &str, label: &str) -> Self {
        Self::new(key, label, Align::Left, ColumnFormat::Text)
    }

    pub fn num(key: &str, label: &str, decimals: u32) -> Self {
        let mut column = Self::new(key, label, Align::Right, ColumnFormat::Num);
        column.decimals = Some(decimals);
        column
    }

    pub fn int(key: &str, label: &str) -> Self {
        Self::new(key, label, Align::Right, ColumnFormat::Int)
    }

    pub fn p(key: &str, label: &str) -> Self {
        let mut column = Self::new(key, label, Align::Right, ColumnFormat::P);
        column.decimals = Some(3);
        column
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Table {
    pub id: String,
    pub title: String,
    pub columns: Vec<TableColumn>,
    /// One value per column in each row.
    pub rows: Vec<Vec<Value>>,
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Table {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            columns: Vec::new(),
            rows: Vec::new(),
            notes: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }
}

/// The kinds of chart; a consumer draws unknown kinds as `generic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ChartKind {
    EventStudy,
    Qq,
    Scree,
    Roc,
    Km,
    Irf,
    Fevd,
    Volatility,
    Cusum,
    Cusumsq,
    Ipma,
    Residuals,
    Margins,
    Rdd,
    Forecast,
    Dendrogram,
    Forest,
    Funnel,
    Map,
    Generic,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Axis {
    pub label: String,
    /// Further settings, such as categories or bounds.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Axis {
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_string(),
            extra: Map::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum SeriesKind {
    Line,
    Points,
    Band,
    Bars,
    Step,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Series {
    pub name: String,
    pub kind: SeriesKind,
    /// Numbers, or texts for categories and dates.
    #[serde(default)]
    pub x: Vec<Value>,
    #[serde(default)]
    pub y: Vec<Option<f64>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lo: Vec<Option<f64>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hi: Vec<Option<f64>>,
}

impl Series {
    pub fn new(name: &str, kind: SeriesKind) -> Self {
        Self {
            name: name.to_string(),
            kind,
            x: Vec::new(),
            y: Vec::new(),
            lo: Vec::new(),
            hi: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Chart {
    pub id: String,
    pub chart_kind: ChartKind,
    pub title: String,
    pub x_axis: Axis,
    pub y_axis: Axis,
    pub series: Vec<Series>,
    #[serde(default)]
    pub annotations: Vec<Value>,
}

impl Chart {
    pub fn new(id: &str, chart_kind: ChartKind, title: &str) -> Self {
        Self {
            id: id.to_string(),
            chart_kind,
            title: title.to_string(),
            x_axis: Axis::default(),
            y_axis: Axis::default(),
            series: Vec::new(),
            annotations: Vec::new(),
        }
    }
}

/// A paragraph of Markdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Text {
    pub id: String,
    pub markdown: String,
}

impl Text {
    pub fn new(id: &str, markdown: impl Into<String>) -> Self {
        Self {
            id: id.to_string(),
            markdown: markdown.into(),
        }
    }
}

/// Statistics by construct or path, drawn on the model canvas.
pub type Statistics = BTreeMap<String, BTreeMap<String, Option<f64>>>;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModelResult {
    pub id: String,
    /// By construct ID, for example `r2` and `q2`.
    pub node_stats: Statistics,
    /// By `from->to`, for example `beta`, `se`, `t`, `p`, `ci_lo`, `ci_hi` and `f2`.
    pub edge_stats: Statistics,
    #[serde(default)]
    pub flags: Map<String, Value>,
}

impl ModelResult {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn blocks_are_tagged_by_type_and_non_finite_numbers_are_null() {
        let mut result = MethodResult::new();
        let mut table = Table::new("t1", "Ringkasan").with_column(TableColumn::p("p", "Sig."));
        table.rows.push(vec![Value::from(f64::NAN)]);
        result.push(table);
        let mut series = Series::new("fit", SeriesKind::Line);
        series.y = vec![Some(f64::INFINITY)];
        let mut chart = Chart::new("c1", ChartKind::EventStudy, "Event");
        chart.series.push(series);
        result.push(chart);
        result.push(ModelResult::new("m1"));
        result.warn("W_SMALL", "Sampel kecil.", "Small sample.");
        let value = serde_json::to_value(&result).expect("serialises");
        assert_eq!(
            value["blocks"][0],
            json!({
                "type": "table", "id": "t1", "title": "Ringkasan",
                "columns": [{"key": "p", "label": "Sig.", "align": "right", "format": "p", "decimals": 3}],
                "rows": [[null]], "notes": []
            })
        );
        assert_eq!(value["blocks"][1]["chart_kind"], "event_study");
        assert_eq!(value["blocks"][2]["type"], "model_result");
        let text = serde_json::to_string(&result).expect("serialises");
        let read: MethodResult = serde_json::from_str(&text).expect("reads back");
        assert_eq!(read.warnings, result.warnings);
        assert_eq!(read.blocks.len(), 3);
    }
}
