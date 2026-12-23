//! Read-only views of the rows that take part in an analysis.
//!
//! A view holds the rows that pass the filter, or a part of them such as one group. Missing means
//! system- or user-defined missing everywhere except `ColumnView::value`.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::Arc;

use stat_contract::{DType, Measure, MissingRule, Scalar};

use crate::dataset::{format_date, format_datetime};
use crate::{Column, Dataset, Values};

/// The rows of a dataset that an analysis uses.
#[derive(Debug, Clone)]
pub struct DatasetView<'a> {
    data: &'a Dataset,
    /// Dataset rows of the view; `None` is every row.
    rows: Option<Arc<[usize]>>,
}

/// The rows of one combination of split values.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SplitGroup<'a> {
    /// The value of each split column, in the order of `split_columns`; `None` is missing.
    pub values: Vec<Option<Level>>,
    pub data: DatasetView<'a>,
}

impl<'a> DatasetView<'a> {
    /// The rows that pass the filter.
    pub fn new(data: &'a Dataset) -> Self {
        let rows = data.filter.as_ref().map(|keep| {
            let kept = keep.iter().enumerate();
            kept.filter_map(|(row, &keep)| keep.then_some(row))
                .collect()
        });
        Self { data, rows }
    }

    pub fn n_rows(&self) -> usize {
        self.rows
            .as_ref()
            .map_or(self.data.n_rows, |rows| rows.len())
    }

    pub fn n_cols(&self) -> usize {
        self.data.columns.len()
    }

    /// The dataset row of a view row; panics when `row >= n_rows()`, like indexing.
    pub fn row_index(&self, row: usize) -> usize {
        self.rows.as_ref().map_or(row, |rows| rows[row])
    }

    pub fn column(&self, name: &str) -> Option<ColumnView<'a>> {
        let column = self.data.columns.iter().find(|c| c.name() == name)?;
        Some(self.view_of(column))
    }

    pub fn columns(&self) -> impl Iterator<Item = ColumnView<'a>> {
        self.data.columns.iter().map(|column| self.view_of(column))
    }

    /// The case weights, `NaN` where missing; `None` when cases are not weighted.
    pub fn weights(&self) -> Option<Cow<'a, [f64]>> {
        let column = &self.data.columns[self.data.weight?];
        self.view_of(column).numeric()
    }

    /// Whether a filter leaves rows of the dataset out.
    pub fn filter_active(&self) -> bool {
        self.data.filter.is_some()
    }

    /// The columns whose values form the split groups.
    pub fn split_columns(&self) -> impl Iterator<Item = ColumnView<'a>> {
        let data = self.data;
        data.split
            .iter()
            .map(|&index| self.view_of(&data.columns[index]))
    }

    /// One group for each combination of split values that occurs, in ascending order with missing
    /// values first. Without split columns, one group with every row.
    pub fn split_groups(&self) -> Vec<SplitGroup<'a>> {
        let categories: Vec<Categorical> = self
            .split_columns()
            .map(|column| column.categorical())
            .collect();
        if categories.is_empty() {
            return vec![SplitGroup {
                values: Vec::new(),
                data: self.clone(),
            }];
        }
        let mut groups: BTreeMap<Vec<Option<usize>>, Vec<usize>> = BTreeMap::new();
        for row in 0..self.n_rows() {
            let key = categories.iter().map(|c| c.codes[row]).collect();
            groups.entry(key).or_default().push(row);
        }
        groups
            .into_iter()
            .map(|(key, rows)| SplitGroup {
                values: key
                    .iter()
                    .zip(&categories)
                    .map(|(code, category)| code.map(|code| category.levels[code].clone()))
                    .collect(),
                data: self.subset(&rows),
            })
            .collect()
    }

    /// The given view rows only, for example one group.
    pub fn subset(&self, rows: &[usize]) -> Self {
        let rows = rows.iter().map(|&row| self.row_index(row)).collect();
        Self {
            data: self.data,
            rows: Some(rows),
        }
    }

    fn view_of(&self, column: &'a Column) -> ColumnView<'a> {
        ColumnView {
            column,
            rows: self.rows.clone(),
            n_rows: self.n_rows(),
        }
    }
}

/// One column restricted to the rows of a view. Row numbers are view rows.
#[derive(Debug, Clone)]
pub struct ColumnView<'a> {
    column: &'a Column,
    rows: Option<Arc<[usize]>>,
    n_rows: usize,
}

/// A distinct value of a column and its label.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Level {
    pub value: Scalar,
    pub label: Option<String>,
}

/// The categories of a column.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Categorical {
    /// The values that occur, in ascending order: numbers by value, texts by bytes.
    pub levels: Vec<Level>,
    /// For every row, the index into `levels`; `None` is missing.
    pub codes: Vec<Option<usize>>,
}

impl<'a> ColumnView<'a> {
    pub fn name(&self) -> &'a str {
        self.column.name()
    }

    pub fn label(&self) -> Option<&'a str> {
        self.column.label()
    }

    pub fn measure(&self) -> Measure {
        self.column.measure()
    }

    pub fn dtype(&self) -> DType {
        self.column.dtype()
    }

    pub fn value_labels(&self) -> &'a [(Scalar, String)] {
        self.column.value_labels()
    }

    pub fn user_missing(&self) -> &'a [MissingRule] {
        self.column.user_missing()
    }

    pub fn len(&self) -> usize {
        self.n_rows
    }

    pub fn is_empty(&self) -> bool {
        self.n_rows == 0
    }

    /// The value as a code, user-defined missing values included; `None` is system-missing.
    pub fn value(&self, row: usize) -> Option<Scalar> {
        self.column.value(self.source_row(row))
    }

    pub fn is_user_missing(&self, row: usize) -> bool {
        self.column.is_user_missing(self.source_row(row))
    }

    pub fn is_missing(&self, row: usize) -> bool {
        self.column.is_missing(self.source_row(row))
    }

    pub fn n_missing(&self) -> usize {
        (0..self.n_rows).filter(|&row| self.is_missing(row)).count()
    }

    /// The numbers of a numeric or Boolean column, `NaN` where missing; `None` for other types.
    /// Borrows the data when no row or value needs to change.
    pub fn numeric(&self) -> Option<Cow<'a, [f64]>> {
        let column: &'a Column = self.column;
        if !matches!(column.dtype(), DType::F64 | DType::I64 | DType::Bool) {
            return None;
        }
        if let Values::Float(numbers) = column.values()
            && self.rows.is_none()
            && column.user_missing().is_empty()
        {
            return Some(Cow::Borrowed(numbers.as_slice()));
        }
        let numbers = (0..self.n_rows).map(|row| {
            let row = self.source_row(row);
            match column.number_at(row) {
                Some(number) if !column.is_user_missing(row) => number,
                _ => f64::NAN,
            }
        });
        Some(Cow::Owned(numbers.collect()))
    }

    /// The text of a text column; `None` when missing or not a text column.
    pub fn text(&self, row: usize) -> Option<&'a str> {
        let column: &'a Column = self.column;
        let row = self.source_row(row);
        column.text_at(row).filter(|_| !column.is_user_missing(row))
    }

    /// Days since 1970-01-01 of a date column.
    pub fn date(&self, row: usize) -> Option<i32> {
        match self.column.values() {
            Values::Date(days) => days[self.source_row(row)],
            _ => None,
        }
    }

    /// Microseconds since 1970-01-01T00:00:00 of a date-time column.
    pub fn datetime(&self, row: usize) -> Option<i64> {
        match self.column.values() {
            Values::Datetime(times) => times[self.source_row(row)],
            _ => None,
        }
    }

    /// The label of a value, if the column has one.
    pub fn label_of(&self, value: &Scalar) -> Option<&'a str> {
        let labels = self.column.value_labels();
        let (_, label) = labels.iter().find(|(code, _)| code == value)?;
        Some(label)
    }

    /// The column as categories, for any type.
    pub fn categorical(&self) -> Categorical {
        let column: &'a Column = self.column;
        let rows = (0..self.n_rows).map(|row| {
            let row = self.source_row(row);
            (!column.is_user_missing(row)).then_some(row)
        });
        let (values, codes) = match column.values() {
            Values::Text { .. } => {
                let texts = rows.map(|row| row.and_then(|row| column.text_at(row)));
                encode(texts.collect(), Ord::cmp, |text: &str| {
                    Scalar::Text(text.to_string())
                })
            }
            Values::Date(days) => {
                let days = rows.map(|row| row.and_then(|row| days[row]));
                encode(days.collect(), Ord::cmp, |day| {
                    Scalar::Text(format_date(day).unwrap_or_default())
                })
            }
            Values::Datetime(times) => {
                let times = rows.map(|row| row.and_then(|row| times[row]));
                encode(times.collect(), Ord::cmp, |time| {
                    Scalar::Text(format_datetime(time).unwrap_or_default())
                })
            }
            _ => {
                // Adding zero turns -0.0 into 0.0, so that both are one category.
                let numbers =
                    rows.map(|row| row.and_then(|row| column.number_at(row)).map(|x| x + 0.0));
                encode(numbers.collect(), f64::total_cmp, Scalar::Number)
            }
        };
        let levels = values
            .into_iter()
            .map(|value| {
                let label = self.label_of(&value).map(str::to_string);
                Level { value, label }
            })
            .collect();
        Categorical { levels, codes }
    }

    fn source_row(&self, row: usize) -> usize {
        self.rows.as_ref().map_or(row, |rows| rows[row])
    }
}

/// The distinct values in ascending order, converted, and the index of each row's value.
fn encode<T: Copy>(
    values: Vec<Option<T>>,
    compare: impl Fn(&T, &T) -> Ordering,
    convert: impl Fn(T) -> Scalar,
) -> (Vec<Scalar>, Vec<Option<usize>>) {
    let mut distinct: Vec<T> = values.iter().flatten().copied().collect();
    distinct.sort_by(&compare);
    distinct.dedup_by(|a, b| compare(a, b) == Ordering::Equal);
    let codes = values
        .iter()
        .map(|value| {
            let value = value.as_ref()?;
            distinct.binary_search_by(|d| compare(d, value)).ok()
        })
        .collect();
    (distinct.into_iter().map(convert).collect(), codes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::DatasetBuilder;

    fn data() -> Dataset {
        DatasetBuilder::new()
            .numeric("x", &[2.0, -0.0, 9.0, 0.0, f64::NAN])
            .user_missing(MissingRule::Value(Scalar::Number(9.0)))
            .text("g", &[Some("b"), Some("a"), Some("b"), None, Some("a")])
            .text_labels(&[("a", "Alpha")])
            .integer("w", &[Some(1), Some(2), Some(3), Some(4), None])
            .weight("w")
            .build()
            .expect("consistent")
    }

    #[test]
    fn numbers_are_borrowed_unless_something_changes() {
        let data = data();
        let view = DatasetView::new(&data);
        let w = view.column("w").expect("w").numeric().expect("numeric");
        assert!(matches!(w, Cow::Owned(_)));
        let x = view.column("x").expect("x").numeric().expect("numeric");
        assert_eq!(x[0], 2.0);
        assert!(x[2].is_nan(), "user-missing");
        assert!(view.column("g").expect("g").numeric().is_none());
        let weights = view.weights().expect("weighted");
        assert_eq!(&weights[..4], [1.0, 2.0, 3.0, 4.0]);
        assert!(weights[4].is_nan());
        let plain = DatasetBuilder::new()
            .numeric("y", &[1.0])
            .build()
            .expect("consistent");
        let y = DatasetView::new(&plain).column("y").expect("y").numeric();
        assert!(matches!(y, Some(Cow::Borrowed(_))));
    }

    #[test]
    fn categories_are_sorted_and_labelled() {
        let data = data();
        let view = DatasetView::new(&data);
        let g = view.column("g").expect("g").categorical();
        assert_eq!(g.codes, [Some(1), Some(0), Some(1), None, Some(0)]);
        assert_eq!(g.levels[0].value, Scalar::Text("a".to_string()));
        assert_eq!(g.levels[0].label.as_deref(), Some("Alpha"));
        let x = view.column("x").expect("x").categorical();
        assert_eq!(x.levels.len(), 2);
        assert_eq!(x.levels[0].value, Scalar::Number(0.0));
        assert_eq!(x.codes, [Some(1), Some(0), None, Some(0), None]);
    }

    #[test]
    fn split_groups_follow_the_values_with_missing_first() {
        let data = data().with_split(&["g"]).expect("column g");
        let view = DatasetView::new(&data);
        assert_eq!(view.split_columns().count(), 1);
        let groups = view.split_groups();
        let sizes: Vec<usize> = groups.iter().map(|g| g.data.n_rows()).collect();
        assert_eq!(sizes, [1, 2, 2]);
        assert_eq!(groups[0].values, [None]);
        let first = groups[1].values[0].as_ref().expect("present");
        assert_eq!(first.value, Scalar::Text("a".to_string()));
        assert_eq!(groups[2].data.row_index(1), 2);
        let data = self::data();
        assert_eq!(DatasetView::new(&data).split_groups().len(), 1);
    }

    #[test]
    fn a_filter_and_a_subset_restrict_the_rows() {
        let data = data()
            .with_filter(vec![false, true, true, true, true])
            .expect("length");
        let view = DatasetView::new(&data);
        assert_eq!(view.n_rows(), 4);
        let group = view.subset(&[0, 3]);
        assert_eq!(group.row_index(1), 4);
        let g = group.column("g").expect("g");
        assert_eq!((g.text(0), g.text(1)), (Some("a"), Some("a")));
        assert_eq!(g.n_missing(), 0);
        assert_eq!(view.column("g").expect("g").n_missing(), 1);
    }
}
