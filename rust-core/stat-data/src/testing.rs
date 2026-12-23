//! Builds small datasets in memory for tests (feature `testing`).

use stat_contract::{EngineError, Measure, MissingRule, Scalar};

use crate::{Column, Dataset, Values};

/// Builds a dataset column by column. `label`, `measure`, `value_labels`, `text_labels` and
/// `user_missing` describe the column added last; they panic when there is none yet.
#[derive(Debug, Default)]
pub struct DatasetBuilder {
    columns: Vec<Column>,
    weight: Option<String>,
    split: Vec<String>,
    filter: Option<Vec<bool>>,
}

impl DatasetBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    /// `NaN` is system-missing.
    pub fn numeric(self, name: &str, values: &[f64]) -> Self {
        self.column(Column::new(name, Values::Float(values.to_vec())))
    }

    pub fn integer(self, name: &str, values: &[Option<i64>]) -> Self {
        self.column(Column::new(name, Values::Integer(values.to_vec())))
    }

    pub fn boolean(self, name: &str, values: &[Option<bool>]) -> Self {
        self.column(Column::new(name, Values::Bool(values.to_vec())))
    }

    pub fn text(self, name: &str, values: &[Option<&str>]) -> Self {
        let values = Values::text(values.iter().copied());
        self.column(Column::new(name, values))
    }

    /// Days since 1970-01-01.
    pub fn date(self, name: &str, values: &[Option<i32>]) -> Self {
        self.column(Column::new(name, Values::Date(values.to_vec())))
    }

    /// Microseconds since 1970-01-01T00:00:00.
    pub fn datetime(self, name: &str, values: &[Option<i64>]) -> Self {
        self.column(Column::new(name, Values::Datetime(values.to_vec())))
    }

    pub fn label(self, label: &str) -> Self {
        self.last(|column| column.with_label(label))
    }

    pub fn measure(self, measure: Measure) -> Self {
        self.last(|column| column.with_measure(measure))
    }

    /// Labels of numeric codes.
    pub fn value_labels(self, labels: &[(f64, &str)]) -> Self {
        let labels = labels
            .iter()
            .map(|&(code, label)| (Scalar::Number(code), label.to_string()))
            .collect();
        self.last(|column| column.with_value_labels(labels))
    }

    /// Labels of text codes.
    pub fn text_labels(self, labels: &[(&str, &str)]) -> Self {
        let labels = labels
            .iter()
            .map(|&(code, label)| (Scalar::Text(code.to_string()), label.to_string()))
            .collect();
        self.last(|column| column.with_value_labels(labels))
    }

    /// Adds a user-defined missing rule.
    pub fn user_missing(self, rule: MissingRule) -> Self {
        self.last(|column| {
            let mut rules = column.user_missing().to_vec();
            rules.push(rule);
            column.with_user_missing(rules)
        })
    }

    pub fn weight(mut self, name: &str) -> Self {
        self.weight = Some(name.to_string());
        self
    }

    pub fn split(mut self, names: &[&str]) -> Self {
        self.split = names.iter().map(|name| name.to_string()).collect();
        self
    }

    /// `false` leaves a row out of analyses.
    pub fn filter(mut self, keep: &[bool]) -> Self {
        self.filter = Some(keep.to_vec());
        self
    }

    /// The dataset, named `test`.
    pub fn build(self) -> Result<Dataset, EngineError> {
        let mut data = Dataset::new("test", self.columns)?;
        if let Some(weight) = &self.weight {
            data = data.with_weight(weight)?;
        }
        let split: Vec<&str> = self.split.iter().map(String::as_str).collect();
        data = data.with_split(&split)?;
        if let Some(keep) = self.filter {
            data = data.with_filter(keep)?;
        }
        Ok(data)
    }

    fn last(mut self, change: impl FnOnce(Column) -> Column) -> Self {
        let column = self.columns.pop().expect("add a column first");
        self.columns.push(change(column));
        self
    }
}
