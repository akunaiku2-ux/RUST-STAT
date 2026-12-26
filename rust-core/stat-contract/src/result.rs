//! The result of a method (A.7.3): tables, charts, text and model diagrams.
//!
//! Numbers are JSON numbers; a value that is not finite becomes `null`, and the block says why in a
//! note. `serde_json::Value::from(f64)` does that conversion.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Profile, Reference};

/// Indonesian replacements for method-generated text in one result block.
///
/// Keys are RFC 6901 JSON pointers relative to the block, and values are the Indonesian strings.
/// The original strings remain English. Producers must not add overrides for user variable names,
/// identifiers, or other data that is not method-generated text.
pub type TextId = BTreeMap<String, String>;

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Warning {
    pub code: String,
    pub message_id: String,
    pub message_en: String,
}

/// The output of a method. The engine sets `contract`, `method_id`, `profile`, `seed`,
/// `engine_version` and `options_effective` after the run.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    Left,
    Center,
    Right,
}

/// How a cell is printed: a number, a whole number, a p-value or a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ColumnFormat {
    Num,
    Int,
    P,
    Text,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub align: Align,
    pub format: ColumnFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u32>,
    /// Whether the statistic is bounded by one in absolute value.
    ///
    /// Formatters use this APA metadata to omit the leading zero where appropriate. It does not
    /// validate, clamp, or change the stored number. The default `false` preserves the old shape.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bounded: bool,
}

impl TableColumn {
    fn new(key: &str, label: &str, align: Align, format: ColumnFormat) -> Self {
        Self {
            key: key.to_string(),
            label: label.to_string(),
            align,
            format,
            decimals: None,
            bounded: false,
        }
    }

    #[must_use]
    pub fn with_bounded(mut self, bounded: bool) -> Self {
        self.bounded = bounded;
        self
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Table {
    pub id: String,
    pub title: String,
    pub columns: Vec<TableColumn>,
    /// One value per column in each row.
    pub rows: Vec<Vec<Value>>,
    #[serde(default)]
    pub notes: Vec<String>,
    /// Indonesian overrides for the title, column labels, method-generated string cells, and notes.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub text_id: TextId,
}

impl Table {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            columns: Vec::new(),
            rows: Vec::new(),
            notes: Vec::new(),
            text_id: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with_column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }
}

/// The kinds of chart; a consumer draws unknown kinds as `generic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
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

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum SeriesKind {
    Line,
    Points,
    Band,
    Bars,
    Step,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Series {
    pub name: String,
    pub kind: SeriesKind,
    /// Numbers, or texts for categories and dates.
    ///
    /// A parent chart's `text_id` may replace method-generated strings at `/series/{i}/x/{j}`.
    /// User data and numeric coordinates are not translation targets.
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Chart {
    pub id: String,
    pub chart_kind: ChartKind,
    pub title: String,
    pub x_axis: Axis,
    pub y_axis: Axis,
    pub series: Vec<Series>,
    /// Canonical objects are `{"type":"hline","y":0.0,"label":"..."}`,
    /// `{"type":"vline","x":2.0,"label":"..."}`, and `{"type":"note","text":"..."}`.
    /// Consumers ignore annotation types they do not know.
    #[serde(default)]
    pub annotations: Vec<Value>,
    /// Indonesian overrides for the title, axis labels, series names, method-generated
    /// category positions, and annotation text.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub text_id: TextId,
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
            text_id: BTreeMap::new(),
        }
    }
}

/// A paragraph of Markdown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Text {
    pub id: String,
    pub markdown: String,
    /// Indonesian overrides, normally at the pointer `/markdown`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub text_id: TextId,
}

impl Text {
    pub fn new(id: &str, markdown: impl Into<String>) -> Self {
        Self {
            id: id.to_string(),
            markdown: markdown.into(),
            text_id: BTreeMap::new(),
        }
    }
}

/// Statistics by construct or path, drawn on the model canvas.
pub type Statistics = BTreeMap<String, BTreeMap<String, Option<f64>>>;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct ModelResult {
    pub id: String,
    /// By construct ID, for example `r2` and `q2`.
    pub node_stats: Statistics,
    /// By `from->to`, for example `beta`, `se`, `t`, `p`, `ci_lo`, `ci_hi` and `f2`.
    pub edge_stats: Statistics,
    #[serde(default)]
    pub flags: Map<String, Value>,
    /// Indonesian overrides for method-generated notes, normally under `/flags/notes/`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub text_id: TextId,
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

    fn overrides(entries: &[(&str, &str)]) -> TextId {
        entries
            .iter()
            .map(|(pointer, text)| ((*pointer).to_string(), (*text).to_string()))
            .collect()
    }

    #[test]
    fn blocks_are_tagged_by_type_and_non_finite_numbers_are_null() {
        let mut result = MethodResult::new();
        let mut table = Table::new("t1", "Summary").with_column(TableColumn::p("p", "Sig."));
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
                "type": "table", "id": "t1", "title": "Summary",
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

    #[test]
    fn default_additive_fields_are_omitted() {
        let table = Table::new("t", "Table").with_column(TableColumn::num("x", "X", 2));
        let value = serde_json::to_value(&table).expect("serialises table");
        assert!(value.get("text_id").is_none());
        assert!(value["columns"][0].get("bounded").is_none());
        let read: Table = serde_json::from_value(value).expect("reads table defaults");
        assert!(read.text_id.is_empty());
        assert!(!read.columns[0].bounded);

        for value in [
            serde_json::to_value(Chart::new("c", ChartKind::Generic, "Chart"))
                .expect("serialises chart"),
            serde_json::to_value(Text::new("text", "Markdown")).expect("serialises text"),
            serde_json::to_value(ModelResult::new("model")).expect("serialises model"),
        ] {
            assert!(value.get("text_id").is_none());
        }
        let text: Text = serde_json::from_value(json!({"id": "text", "markdown": "Markdown"}))
            .expect("reads missing text_id");
        assert!(text.text_id.is_empty());
    }

    #[test]
    fn table_text_overrides_and_bounded_metadata_round_trip() {
        let mut table = Table::new("corr", "Correlation summary")
            .with_column(TableColumn::text("statistic", "Statistic"))
            .with_column(TableColumn::num("r", "Correlation", 2).with_bounded(true));
        table.rows.push(vec![json!("Total"), json!(0.5)]);
        table.notes.push("Two-sided test.".to_string());
        table.text_id = overrides(&[
            ("/title", "Ringkasan korelasi"),
            ("/columns/0/label", "Statistik"),
            ("/columns/1/label", "Korelasi"),
            ("/rows/0/0", "Total"),
            ("/notes/0", "Uji dua sisi."),
        ]);

        let value = serde_json::to_value(&table).expect("serialises table");
        assert!(value["columns"][0].get("bounded").is_none());
        assert_eq!(value["columns"][1]["bounded"], json!(true));
        assert_eq!(value["text_id"]["/title"], json!("Ringkasan korelasi"));
        assert_eq!(value["text_id"]["/rows/0/0"], json!("Total"));
        let read: Table = serde_json::from_value(value).expect("reads table overrides");
        assert_eq!(read, table);
    }

    #[test]
    fn chart_annotation_shapes_and_text_overrides_round_trip() {
        let mut chart = Chart::new("fit", ChartKind::Generic, "Fit");
        chart.x_axis = Axis::new("Time");
        chart.y_axis = Axis::new("Response");
        chart
            .series
            .push(Series::new("Observed", SeriesKind::Points));
        chart.annotations = vec![
            json!({"type": "hline", "y": 0.0, "label": "Zero"}),
            json!({"type": "vline", "x": 2.0, "label": "Start"}),
            json!({"type": "note", "text": "Two points omitted"}),
        ];
        chart.text_id = overrides(&[
            ("/title", "Kesesuaian"),
            ("/x_axis/label", "Waktu"),
            ("/y_axis/label", "Respons"),
            ("/series/0/name", "Teramati"),
            ("/annotations/0/label", "Nol"),
            ("/annotations/1/label", "Mulai"),
            ("/annotations/2/text", "Dua titik dihilangkan"),
        ]);

        let value = serde_json::to_value(&chart).expect("serialises chart");
        assert_eq!(
            value["annotations"],
            json!([
                {"type": "hline", "y": 0.0, "label": "Zero"},
                {"type": "vline", "x": 2.0, "label": "Start"},
                {"type": "note", "text": "Two points omitted"}
            ])
        );
        assert_eq!(
            value["text_id"]["/annotations/2/text"],
            json!("Dua titik dihilangkan")
        );
        let read: Chart = serde_json::from_value(value).expect("reads chart overrides");
        assert_eq!(read, chart);
    }

    #[test]
    fn chart_position_text_overrides_round_trip() {
        let mut chart = Chart::new("explore", ChartKind::Generic, "Explore");
        let mut first = Series::new("first", SeriesKind::Bars);
        first.x = vec![json!("All cases"), json!(2.0), Value::Null];
        let mut second = Series::new("second", SeriesKind::Bars);
        second.x = vec![json!("All cases"), json!(3.0)];
        chart.series = vec![first, second];
        chart.text_id = overrides(&[
            ("/series/0/x/0", "Semua kasus"),
            ("/series/1/x/0", "Semua kasus"),
        ]);

        let value = serde_json::to_value(&chart).expect("serialises chart positions");
        assert_eq!(value["series"][0]["x"][0], json!("All cases"));
        assert_eq!(value["series"][0]["x"][1], json!(2.0));
        assert!(value["series"][0]["x"][2].is_null());
        assert_eq!(value["series"][1]["x"][1], json!(3.0));
        assert_eq!(value["text_id"]["/series/0/x/0"], json!("Semua kasus"));
        assert_eq!(
            value["text_id"]["/series/1/x/0"],
            value["text_id"]["/series/0/x/0"]
        );
        for pointer in chart.text_id.keys() {
            assert!(
                value.pointer(pointer).is_some_and(Value::is_string),
                "{pointer}"
            );
        }
        let read: Chart = serde_json::from_value(value).expect("reads chart position overrides");
        assert_eq!(read, chart);
    }

    #[test]
    fn text_and_model_result_overrides_round_trip() {
        let mut text = Text::new("summary", "No difference.");
        text.text_id = overrides(&[("/markdown", "Tidak ada perbedaan.")]);
        let value = serde_json::to_value(&text).expect("serialises text");
        assert_eq!(value["text_id"]["/markdown"], json!("Tidak ada perbedaan."));
        let read: Text = serde_json::from_value(value).expect("reads text overrides");
        assert_eq!(read, text);

        let mut model = ModelResult::new("model");
        model
            .flags
            .insert("notes".to_string(), json!(["Not defined for these data."]));
        model.text_id = overrides(&[("/flags/notes/0", "Tidak terdefinisi untuk data ini.")]);
        let value = serde_json::to_value(&model).expect("serialises model");
        assert_eq!(
            value["text_id"]["/flags/notes/0"],
            json!("Tidak terdefinisi untuk data ini.")
        );
        let read: ModelResult = serde_json::from_value(value).expect("reads model overrides");
        assert_eq!(read, model);
    }
}
