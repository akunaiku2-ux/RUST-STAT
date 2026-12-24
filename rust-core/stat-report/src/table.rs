//! Tables whose empty cells are explained.

use serde_json::Value;
use stat_contract::{ColumnFormat, Table, TableColumn, TextId};

use crate::Words;

/// Row names listed in a note before the rest is only counted.
const NAMED_ROWS: usize = 5;

/// Decimals that show at least two significant digits of every spread, between 2 and 12.
///
/// `spreads` are the standard deviations or standard errors that belong to the numbers of a column.
/// Two decimals suit most scales, but would print a mean of 0.0031 with a standard deviation of
/// 0.0004 as 0.00.
pub fn decimals_for(spreads: impl IntoIterator<Item = f64>) -> u32 {
    let spreads = spreads.into_iter().map(f64::abs);
    let smallest = spreads
        .filter(|spread| spread.is_finite() && *spread > 0.0)
        .fold(f64::INFINITY, f64::min);
    let mut decimals = 2;
    let mut scaled = smallest * 100.0;
    while scaled < 10.0 && decimals < 12 {
        scaled *= 10.0;
        decimals += 1;
    }
    decimals
}

/// A column of a table.
#[derive(Debug, Clone)]
pub struct Column {
    key: String,
    label: Words,
    format: ColumnFormat,
    decimals: u32,
    bounded: bool,
}

impl Column {
    fn new(key: &str, label: Words, format: ColumnFormat, decimals: u32) -> Self {
        Self {
            key: key.to_string(),
            label,
            format,
            decimals,
            bounded: false,
        }
    }

    /// Marks a statistic that cannot exceed 1 in absolute value, such as a correlation or a
    /// proportion. APA style prints it without a zero before the point.
    #[must_use]
    pub fn bounded(mut self) -> Self {
        self.bounded = true;
        self
    }

    /// Names and other words.
    pub fn text(key: &str, label: Words) -> Self {
        Self::new(key, label, ColumnFormat::Text, 0)
    }

    /// Numbers shown with this many decimals.
    pub fn num(key: &str, label: Words, decimals: u32) -> Self {
        Self::new(key, label, ColumnFormat::Num, decimals)
    }

    /// Counts and degrees of freedom. If a value has a fraction, as weighted counts can, the whole
    /// column is shown with two decimals instead of being rounded to integers.
    pub fn int(key: &str, label: Words) -> Self {
        Self::new(key, label, ColumnFormat::Int, 2)
    }

    /// Probabilities of a test.
    pub fn p(key: &str, label: Words) -> Self {
        Self::new(key, label, ColumnFormat::P, 3)
    }
}

/// The content of a cell.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// A number at full precision. A number that is not finite gets a general reason.
    Number(f64),
    Words(Words),
    /// Nothing belongs here, for example the test statistic in the row of totals.
    Blank,
    /// A quantity that these data do not determine, and why. The reason is a clause that can follow
    /// a colon, such as "the variable is constant".
    Undefined(Words),
}

impl Cell {
    /// The number, or the reason when it is not finite.
    pub fn or(value: f64, reason: &Words) -> Self {
        if value.is_finite() {
            Self::Number(value)
        } else {
            Self::Undefined(reason.clone())
        }
    }

    /// Text that is not translated, such as the name of a variable.
    pub fn name(text: &str) -> Self {
        Self::Words(Words::same(text))
    }

    /// Why the cell has no value, unless it is blank on purpose.
    fn reason(&self) -> Option<Words> {
        match self {
            Self::Undefined(reason) => Some(reason.clone()),
            Self::Number(number) => not_finite(*number),
            Self::Words(_) | Self::Blank => None,
        }
    }
}

impl From<f64> for Cell {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<usize> for Cell {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

impl From<Words> for Cell {
    fn from(words: Words) -> Self {
        Self::Words(words)
    }
}

/// The general reason for a number that JSON cannot carry.
pub(crate) fn not_finite(number: f64) -> Option<Words> {
    if number.is_finite() {
        None
    } else if number.is_nan() {
        Some(Words::new(
            "tidak terdefinisi untuk data ini",
            "not defined for these data",
        ))
    } else {
        Some(Words::new("tidak berhingga", "infinite"))
    }
}

/// Collects columns, rows and notes, and checks that they fit together.
///
/// The notes follow the order of APA style: general, then the reasons for empty cells, then
/// probabilities.
#[derive(Debug, Clone)]
#[must_use]
pub struct TableBuilder {
    id: String,
    title: Words,
    columns: Vec<Column>,
    rows: Vec<Vec<Cell>>,
    notes: Vec<Words>,
    probability_notes: Vec<Words>,
}

impl TableBuilder {
    pub fn new(id: &str, title: Words) -> Self {
        Self {
            id: id.to_string(),
            title,
            columns: Vec::new(),
            rows: Vec::new(),
            notes: Vec::new(),
            probability_notes: Vec::new(),
        }
    }

    pub fn column(mut self, column: Column) -> Self {
        self.columns.push(column);
        self
    }

    /// Adds a row with one cell for each column.
    pub fn row(&mut self, cells: Vec<Cell>) {
        self.rows.push(cells);
    }

    /// A note about the whole table, for example the rule behind the quantiles.
    pub fn note(&mut self, note: Words) {
        self.notes.push(note);
    }

    /// A note about the probabilities, for example the adjustment for several tests.
    pub fn probability_note(&mut self, note: Words) {
        self.probability_notes.push(note);
    }

    /// The finished table.
    ///
    /// # Panics
    ///
    /// When the method that built the table is wrong: a row with another number of cells than there
    /// are columns, a repeated column key, words in a column of numbers or the reverse, a probability
    /// outside 0 to 1, or a number beyond 1 in a bounded column.
    pub fn build(self) -> Table {
        self.check();
        let mut text_id = TextId::new();
        let title = self.title.place("/title".to_string(), &mut text_id);
        let mut table = Table::new(&self.id, &title);
        for (index, column) in self.columns.iter().enumerate() {
            let pointer = format!("/columns/{index}/label");
            let label = column.label.place(pointer, &mut text_id);
            let fraction = self.rows.iter().any(
                |row| matches!(row[index], Cell::Number(x) if x.is_finite() && x.fract() != 0.0),
            );
            let shown = match column.format {
                ColumnFormat::Text => TableColumn::text(&column.key, &label),
                ColumnFormat::P => TableColumn::p(&column.key, &label),
                ColumnFormat::Int if !fraction => TableColumn::int(&column.key, &label),
                _ => TableColumn::num(&column.key, &label, column.decimals),
            };
            table.columns.push(shown.with_bounded(column.bounded));
        }
        let reasons = self.reasons();
        let notes = self.notes.iter().chain(&reasons);
        for (index, note) in notes.chain(&self.probability_notes).enumerate() {
            let note = note.place(format!("/notes/{index}"), &mut text_id);
            table.notes.push(note);
        }
        for (number, row) in self.rows.iter().enumerate() {
            let place = |(index, cell): (usize, &Cell)| match cell {
                // Adding zero turns -0.0 into 0.0, which would print as "-0.00".
                Cell::Number(number) => (number + 0.0).into(),
                Cell::Words(words) => words
                    .place(format!("/rows/{number}/{index}"), &mut text_id)
                    .into(),
                Cell::Blank | Cell::Undefined(_) => Value::Null,
            };
            table.rows.push(row.iter().enumerate().map(place).collect());
        }
        table.text_id = text_id;
        table
    }

    fn check(&self) {
        let id = &self.id;
        for (index, column) in self.columns.iter().enumerate() {
            let earlier = &self.columns[..index];
            let repeated = earlier.iter().any(|other| other.key == column.key);
            assert!(!repeated, "table `{id}` has two columns `{}`", column.key);
        }
        for (number, row) in self.rows.iter().enumerate() {
            let (cells, columns) = (row.len(), self.columns.len());
            assert_eq!(cells, columns, "cells in row {number} of table `{id}`");
            for (cell, column) in row.iter().zip(&self.columns) {
                let fits = match (cell, column.format) {
                    (Cell::Words(_), format) => format == ColumnFormat::Text,
                    (Cell::Number(_), ColumnFormat::Text) => false,
                    (Cell::Number(p), ColumnFormat::P) => !p.is_finite() || (0.0..=1.0).contains(p),
                    // A product of rounded factors can exceed 1 by a few units in the last place.
                    (Cell::Number(x), _) if column.bounded => {
                        !x.is_finite() || x.abs() < 1.0 + 1e-9
                    }
                    _ => true,
                };
                assert!(fits, "{cell:?} in column `{}` of table `{id}`", column.key);
            }
        }
    }

    /// One note for each reason and set of rows, naming the columns.
    fn reasons(&self) -> Vec<Words> {
        // The columns that a reason leaves empty in the same rows share a note.
        let mut groups: Vec<(Words, Vec<usize>, Vec<usize>)> = Vec::new();
        for column in 0..self.columns.len() {
            let mut found: Vec<(Words, Vec<usize>)> = Vec::new();
            for (index, row) in self.rows.iter().enumerate() {
                let Some(reason) = row[column].reason() else {
                    continue;
                };
                match found.iter_mut().find(|(known, _)| *known == reason) {
                    Some((_, rows)) => rows.push(index),
                    None => found.push((reason, vec![index])),
                }
            }
            for (reason, rows) in found {
                let group = groups
                    .iter_mut()
                    .find(|(known, same, _)| *known == reason && *same == rows);
                match group {
                    Some((_, _, columns)) => columns.push(column),
                    None => groups.push((reason, rows, vec![column])),
                }
            }
        }
        groups
            .iter()
            .map(|(reason, rows, columns)| self.reason(reason, rows, columns))
            .collect()
    }

    fn reason(&self, reason: &Words, rows: &[usize], columns: &[usize]) -> Words {
        let compose = |language: fn(&Words) -> &str, more: &str| {
            let labels: Vec<&str> = columns
                .iter()
                .map(|&column| language(&self.columns[column].label))
                .collect();
            let mut text = labels.join(", ");
            if rows.len() < self.rows.len() {
                let named = rows.iter().take(NAMED_ROWS);
                let names: Vec<String> = named.map(|&row| self.row_name(row, language)).collect();
                text.push_str(&format!(" ({}", names.join(", ")));
                if rows.len() > NAMED_ROWS {
                    text.push_str(&format!(", +{} {more}", rows.len() - NAMED_ROWS));
                }
                text.push(')');
            }
            text.push_str(&format!(": {}.", language(reason)));
            text
        };
        Words::new(
            compose(|words| &words.id, "baris lain"),
            compose(|words| &words.en, "more rows"),
        )
    }

    /// The words of a row, for example `height / male`, or its position.
    fn row_name(&self, row: usize, language: fn(&Words) -> &str) -> String {
        let words = self.rows[row].iter().filter_map(|cell| match cell {
            Cell::Words(words) => Some(language(words)),
            _ => None,
        });
        let name = words.collect::<Vec<_>>().join(" / ");
        if name.is_empty() {
            format!("#{}", row + 1)
        } else {
            name
        }
    }
}
