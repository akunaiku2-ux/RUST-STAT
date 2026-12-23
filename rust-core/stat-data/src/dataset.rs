//! Columnar storage of a dataset. Datasets are immutable; an operation makes a new one that shares
//! the unchanged columns.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::DateTime;
use serde_json::Value;
use stat_contract::{
    ColumnInfo, DType, DatasetInfo, EngineError, ErrorCode, Measure, MissingRule, Scalar,
    WindowColumn,
};

/// The missing code of a text column.
const NO_TEXT: u32 = u32::MAX;

/// The values of one column.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Values {
    /// `NaN` is system-missing; other values are finite (`Column::new` turns infinities into
    /// `NaN`).
    Float(Vec<f64>),
    Integer(Vec<Option<i64>>),
    /// Each distinct text once in `dictionary`; a code of `u32::MAX` is missing.
    Text {
        codes: Vec<u32>,
        dictionary: Vec<String>,
    },
    Bool(Vec<Option<bool>>),
    /// Days since 1970-01-01.
    Date(Vec<Option<i32>>),
    /// Microseconds since 1970-01-01T00:00:00, without a time zone.
    Datetime(Vec<Option<i64>>),
}

impl Values {
    /// Dictionary-encodes texts.
    pub fn text<'a>(values: impl IntoIterator<Item = Option<&'a str>>) -> Self {
        let mut index: HashMap<&str, u32> = HashMap::new();
        let mut dictionary = Vec::new();
        let codes = values
            .into_iter()
            .map(|value| match value {
                Some(text) => *index.entry(text).or_insert_with(|| {
                    dictionary.push(text.to_string());
                    (dictionary.len() - 1) as u32
                }),
                None => NO_TEXT,
            })
            .collect();
        Self::Text { codes, dictionary }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Float(values) => values.len(),
            Self::Integer(values) => values.len(),
            Self::Text { codes, .. } => codes.len(),
            Self::Bool(values) => values.len(),
            Self::Date(values) => values.len(),
            Self::Datetime(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn dtype(&self) -> DType {
        match self {
            Self::Float(_) => DType::F64,
            Self::Integer(_) => DType::I64,
            Self::Text { .. } => DType::Str,
            Self::Bool(_) => DType::Bool,
            Self::Date(_) => DType::Date,
            Self::Datetime(_) => DType::Datetime,
        }
    }
}

/// A variable: its values and their description.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    name: String,
    label: Option<String>,
    measure: Measure,
    values: Values,
    value_labels: Vec<(Scalar, String)>,
    user_missing: Vec<MissingRule>,
}

impl Column {
    /// Numbers and dates start as scale variables, texts and Booleans as nominal ones.
    pub fn new(name: impl Into<String>, mut values: Values) -> Self {
        if let Values::Float(numbers) = &mut values {
            for number in numbers.iter_mut().filter(|x| x.is_infinite()) {
                *number = f64::NAN;
            }
        }
        let measure = match values.dtype() {
            DType::F64 | DType::I64 | DType::Date | DType::Datetime => Measure::Scale,
            _ => Measure::Nominal,
        };
        Self {
            name: name.into(),
            label: None,
            measure,
            values,
            value_labels: Vec::new(),
            user_missing: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn with_measure(mut self, measure: Measure) -> Self {
        self.measure = measure;
        self
    }

    #[must_use]
    pub fn with_value_labels(mut self, labels: Vec<(Scalar, String)>) -> Self {
        self.value_labels = labels;
        self
    }

    #[must_use]
    pub fn with_user_missing(mut self, rules: Vec<MissingRule>) -> Self {
        self.user_missing = rules;
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub fn measure(&self) -> Measure {
        self.measure
    }

    pub fn values(&self) -> &Values {
        &self.values
    }

    pub fn dtype(&self) -> DType {
        self.values.dtype()
    }

    pub fn value_labels(&self) -> &[(Scalar, String)] {
        &self.value_labels
    }

    pub fn user_missing(&self) -> &[MissingRule] {
        &self.user_missing
    }

    /// The number in `row` of a numeric or Boolean column, user-defined missing values included.
    pub(crate) fn number_at(&self, row: usize) -> Option<f64> {
        match &self.values {
            Values::Float(values) => values.get(row).copied().filter(|x| !x.is_nan()),
            Values::Integer(values) => values.get(row).copied().flatten().map(|x| x as f64),
            Values::Bool(values) => {
                let value = values.get(row).copied().flatten();
                value.map(|x| f64::from(u8::from(x)))
            }
            _ => None,
        }
    }

    pub(crate) fn text_at(&self, row: usize) -> Option<&str> {
        let Values::Text { codes, dictionary } = &self.values else {
            return None;
        };
        let code = *codes.get(row)?;
        dictionary.get(code as usize).map(String::as_str)
    }

    /// The value in `row` as a code, user-defined missing values included; `None` is
    /// system-missing. Dates are `YYYY-MM-DD` texts.
    pub fn value(&self, row: usize) -> Option<Scalar> {
        match &self.values {
            Values::Text { .. } => self.text_at(row).map(|text| Scalar::Text(text.to_string())),
            Values::Date(values) => {
                let day = values.get(row).copied().flatten();
                day.and_then(format_date).map(Scalar::Text)
            }
            Values::Datetime(values) => {
                let time = values.get(row).copied().flatten();
                time.and_then(format_datetime).map(Scalar::Text)
            }
            _ => self.number_at(row).map(Scalar::Number),
        }
    }

    pub fn is_user_missing(&self, row: usize) -> bool {
        if self.user_missing.is_empty() {
            return false;
        }
        let rules = &self.user_missing;
        match &self.values {
            Values::Text { .. } => self
                .text_at(row)
                .is_some_and(|text| rules.iter().any(|rule| rule.matches_text(text))),
            _ => self
                .number_at(row)
                .is_some_and(|x| rules.iter().any(|rule| rule.matches_number(x))),
        }
    }

    /// System- or user-defined missing.
    pub fn is_missing(&self, row: usize) -> bool {
        let present = match &self.values {
            Values::Float(_) => self.number_at(row).is_some(),
            Values::Integer(values) => values.get(row).is_some_and(Option::is_some),
            Values::Text { .. } => self.text_at(row).is_some(),
            Values::Bool(values) => values.get(row).is_some_and(Option::is_some),
            Values::Date(values) => values.get(row).is_some_and(Option::is_some),
            Values::Datetime(values) => values.get(row).is_some_and(Option::is_some),
        };
        !present || self.is_user_missing(row)
    }

    fn json_at(&self, row: usize) -> Value {
        match &self.values {
            Values::Float(_) => self.number_at(row).map_or(Value::Null, Value::from),
            Values::Integer(values) => {
                let value = values.get(row).copied().flatten();
                value.map_or(Value::Null, Value::from)
            }
            Values::Bool(values) => {
                let value = values.get(row).copied().flatten();
                value.map_or(Value::Null, Value::from)
            }
            _ => match self.value(row) {
                Some(Scalar::Text(text)) => Value::from(text),
                Some(Scalar::Number(number)) => Value::from(number),
                None => Value::Null,
            },
        }
    }

    fn info(&self, index: u32) -> ColumnInfo {
        let value_labels = self
            .value_labels
            .iter()
            .map(|(code, label)| {
                let code = match code {
                    Scalar::Number(number) => number.to_string(),
                    Scalar::Text(text) => text.clone(),
                };
                (code, label.clone())
            })
            .collect();
        let n_missing = (0..self.values.len())
            .filter(|&row| self.is_missing(row))
            .count();
        ColumnInfo {
            index,
            name: self.name.clone(),
            label: self.label.clone(),
            dtype: self.dtype(),
            measure: self.measure,
            value_labels,
            user_missing: self.user_missing.clone(),
            n_missing: n_missing as u64,
        }
    }
}

pub(crate) fn format_date(days: i32) -> Option<String> {
    let date = DateTime::from_timestamp(i64::from(days) * 86_400, 0)?;
    Some(date.format("%Y-%m-%d").to_string())
}

pub(crate) fn format_datetime(micros: i64) -> Option<String> {
    let time = DateTime::from_timestamp_micros(micros)?;
    Some(time.format("%Y-%m-%dT%H:%M:%S%.f").to_string())
}

/// Columns of equal length with distinct names, and the case weight and filter of the analyses.
#[derive(Debug, Clone)]
pub struct Dataset {
    name: String,
    pub(crate) columns: Vec<Arc<Column>>,
    pub(crate) n_rows: usize,
    pub(crate) weight: Option<usize>,
    /// `false` leaves a row out of analyses.
    pub(crate) filter: Option<Arc<[bool]>>,
    /// Columns whose value combinations form separate groups of analysis.
    pub(crate) split: Vec<usize>,
}

impl Dataset {
    pub fn new(name: impl Into<String>, columns: Vec<Column>) -> Result<Self, EngineError> {
        let n_rows = columns.first().map_or(0, |column| column.values.len());
        let mut names = HashSet::new();
        for column in &columns {
            if column.values.len() != n_rows {
                let error = invalid("Panjang kolom berbeda.", "Columns differ in length.");
                return Err(error.with_detail("column", column.name.as_str()));
            }
            if !names.insert(column.name.as_str()) {
                let error = invalid("Nama kolom ganda.", "A column name occurs twice.");
                return Err(error.with_detail("column", column.name.as_str()));
            }
        }
        Ok(Self {
            name: name.into(),
            columns: columns.into_iter().map(Arc::new).collect(),
            n_rows,
            weight: None,
            filter: None,
            split: Vec::new(),
        })
    }

    /// Weights cases by a numeric column.
    pub fn with_weight(mut self, name: &str) -> Result<Self, EngineError> {
        let index = self.require_column(name)?;
        if !matches!(self.columns[index].dtype(), DType::F64 | DType::I64) {
            return Err(EngineError::new(
                ErrorCode::TypeMismatch,
                "Variabel bobot harus numerik.",
                "The weight variable must be numeric.",
            ));
        }
        self.weight = Some(index);
        Ok(self)
    }

    /// Analyses each combination of the values of these columns separately.
    pub fn with_split(mut self, names: &[&str]) -> Result<Self, EngineError> {
        self.split = names
            .iter()
            .map(|name| self.require_column(name))
            .collect::<Result<_, _>>()?;
        Ok(self)
    }

    /// Leaves the rows marked `false` out of analyses.
    pub fn with_filter(mut self, keep: Vec<bool>) -> Result<Self, EngineError> {
        if keep.len() != self.n_rows {
            return Err(invalid(
                "Panjang filter tidak sama dengan jumlah baris.",
                "The filter does not match the number of rows.",
            ));
        }
        self.filter = Some(keep.into());
        Ok(self)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// All rows, filtered ones included.
    pub fn n_rows(&self) -> usize {
        self.n_rows
    }

    pub fn n_cols(&self) -> usize {
        self.columns.len()
    }

    pub fn column(&self, index: usize) -> Option<&Column> {
        self.columns.get(index).map(Arc::as_ref)
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column.name == name)
    }

    /// The `DatasetInfo` of A.7.3; the session supplies its own state.
    pub fn info(
        &self,
        dataset_id: &str,
        revision: u64,
        can_undo: bool,
        can_redo: bool,
    ) -> DatasetInfo {
        DatasetInfo {
            dataset_id: dataset_id.to_string(),
            name: self.name.clone(),
            n_rows: self.n_rows as u64,
            n_cols: self.columns.len() as u32,
            revision,
            can_undo,
            can_redo,
            filter_active: self.filter.is_some(),
            weight_col: self.weight.map(|index| self.columns[index].name.clone()),
            split_cols: self
                .split
                .iter()
                .map(|&index| self.columns[index].name.clone())
                .collect(),
            columns: self
                .columns
                .iter()
                .zip(0..)
                .map(|(column, index)| column.info(index))
                .collect(),
        }
    }

    /// Rows `offset..offset + limit` of the columns `cols` (all columns when `cols` is empty),
    /// filtered rows included. Returns the number of rows and the values.
    pub fn window(
        &self,
        offset: u64,
        limit: u32,
        cols: &[u32],
    ) -> Result<(u32, Vec<WindowColumn>), EngineError> {
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(self.n_rows);
        let end = start.saturating_add(limit as usize).min(self.n_rows);
        let all: Vec<u32> = (0..self.columns.len() as u32).collect();
        let cols = if cols.is_empty() { &all[..] } else { cols };
        let columns = cols
            .iter()
            .map(|&index| -> Result<WindowColumn, EngineError> {
                let Some(column) = self.column(index as usize) else {
                    let error = invalid("Nomor kolom di luar rentang.", "No such column number.");
                    return Err(error.with_detail("column", index));
                };
                Ok(WindowColumn {
                    index,
                    name: column.name.clone(),
                    values: (start..end).map(|row| column.json_at(row)).collect(),
                    user_missing_flags: (start..end)
                        .map(|row| column.is_user_missing(row))
                        .collect(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(((end - start) as u32, columns))
    }

    fn require_column(&self, name: &str) -> Result<usize, EngineError> {
        self.column_index(name).ok_or_else(|| {
            invalid("Variabel tidak ditemukan.", "No such variable.").with_detail("column", name)
        })
    }
}

fn invalid(message_id: &str, message_en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, message_id, message_en)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::testing::DatasetBuilder;

    fn survey() -> Dataset {
        DatasetBuilder::new()
            .numeric("age", &[31.0, f64::NAN, -99.0, f64::INFINITY])
            .label("Age")
            .user_missing(MissingRule::Value(Scalar::Number(-99.0)))
            .text(
                "city",
                &[Some("Bireun"), Some("Medan"), None, Some("Bireun")],
            )
            .numeric("sex", &[1.0, 2.0, 1.0, 2.0])
            .measure(Measure::Nominal)
            .value_labels(&[(1.0, "Male"), (2.0, "Female")])
            .date("joined", &[Some(0), Some(20_000), None, Some(-1)])
            .build()
            .expect("consistent")
    }

    #[test]
    fn describes_the_columns() {
        let info = survey().info("ds-1", 0, false, false);
        assert_eq!((info.n_rows, info.n_cols), (4, 4));
        let age = &info.columns[0];
        assert_eq!(age.label.as_deref(), Some("Age"));
        assert_eq!(age.n_missing, 3);
        assert_eq!(info.columns[1].dtype, DType::Str);
        assert_eq!(info.columns[1].measure, Measure::Nominal);
        assert_eq!(info.columns[2].value_labels["2"], "Female");
        assert_eq!(info.columns[3].dtype, DType::Date);
    }

    #[test]
    fn a_window_keeps_user_missing_values_and_flags_them() {
        let data = survey();
        let (rows, columns) = data.window(1, 10, &[0, 3]).expect("in range");
        assert_eq!(rows, 3);
        assert_eq!(columns[0].values, [json!(null), json!(-99.0), json!(null)]);
        assert_eq!(columns[0].user_missing_flags, [false, true, false]);
        assert_eq!(
            columns[1].values,
            [json!("2024-10-04"), json!(null), json!("1969-12-31")]
        );
        let (rows, columns) = data.window(9, 5, &[]).expect("empty window");
        assert_eq!((rows, columns.len()), (0, 4));
        let error = data.window(0, 1, &[4]).expect_err("no column 4");
        assert_eq!(error.code, ErrorCode::InvalidRequest);
    }

    #[test]
    fn rejects_uneven_columns_and_repeated_names() {
        let short = DatasetBuilder::new()
            .numeric("a", &[1.0])
            .numeric("b", &[1.0, 2.0])
            .build();
        assert!(short.is_err());
        let twice = DatasetBuilder::new()
            .numeric("a", &[1.0])
            .numeric("a", &[2.0])
            .build();
        assert!(twice.is_err());
    }

    #[test]
    fn formats_times() {
        assert_eq!(
            format_datetime(1_000_000).as_deref(),
            Some("1970-01-01T00:00:01")
        );
        assert_eq!(
            format_datetime(-1).as_deref(),
            Some("1969-12-31T23:59:59.999999")
        );
        assert_eq!(format_date(i32::MAX), None);
    }
}
