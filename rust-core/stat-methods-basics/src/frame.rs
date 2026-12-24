//! What the methods of this crate share: reading variables, case weights and split groups, and
//! common options, warnings and columns.

use std::borrow::Cow;

use stat_contract::{
    DType, EngineError, ErrorCode, Issue, Measure, MethodDescriptor, MethodRequest, MethodResult,
    OptionSpec, Scalar, Slot, ValidationReport,
};
use stat_data::DatasetView;
use stat_data::method::{RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::sample::Sample;

/// The types whose values are numbers.
pub(crate) const NUMERIC: [DType; 3] = [DType::F64, DType::I64, DType::Bool];

pub(crate) fn w(id: &'static str, en: &'static str) -> Words {
    Words::new(id, en)
}

/// A slot for one or more numeric variables.
pub(crate) fn numeric_slot(key: &str, id: &str, en: &str) -> Slot {
    Slot::new(key, id, en)
        .with_count(1, None)
        .with_dtypes(&NUMERIC)
}

/// The confidence level in percent, an option with the same key in every method.
pub(crate) fn level_option() -> OptionSpec {
    let key = "confidence_level";
    OptionSpec::float(key, "Tingkat kepercayaan (%)", "Confidence level (%)", 95.0)
        .with_range(Some(1.0), Some(99.999))
}

pub(crate) fn level(request: &MethodRequest) -> f64 {
    request.option_f64("confidence_level").unwrap_or(95.0)
}

/// The probability outside a confidence interval.
pub(crate) fn alpha(level: f64) -> f64 {
    (100.0 - level) / 100.0
}

/// How missing values of several variables are handled; the key is the same in every method.
pub(crate) fn missing_option(default: &str) -> OptionSpec {
    OptionSpec::choice(
        "missing",
        "Nilai hilang",
        "Missing values",
        &["pairwise", "listwise"],
        default,
    )
}

pub(crate) fn listwise(request: &MethodRequest) -> bool {
    request.option_str("missing") == Some("listwise")
}

/// The rows of one split group, or all rows.
pub(crate) struct Group<'a> {
    pub data: DatasetView<'a>,
    /// The value of each split variable.
    pub split: Vec<Words>,
    /// Zero for cases that do not count; `None` when cases are not weighted.
    weights: Option<Vec<f64>>,
}

/// The valid values of a variable in one group.
pub(crate) struct Values {
    pub values: Vec<f64>,
    pub weights: Option<Vec<f64>>,
    /// Row numbers of the dataset, from 1.
    pub cases: Vec<usize>,
    /// Weight of the cases without a value.
    pub missing: f64,
}

impl Values {
    pub fn sample(&self) -> Sample {
        Sample::new(self.values.clone(), self.weights.clone())
    }
}

/// The split groups. Cases whose weight is missing or not positive count nowhere, and the result
/// says how many there are.
pub(crate) fn groups<'a>(cx: &RunCx<'a>, result: &mut MethodResult) -> Vec<Group<'a>> {
    let mut dropped = 0;
    let groups = cx
        .data
        .split_groups()
        .into_iter()
        .map(|group| {
            let weights = group.data.weights().map(|weights| {
                let usable = |&x: &f64| if x > 0.0 && x.is_finite() { x } else { 0.0 };
                let weights: Vec<f64> = weights.iter().map(usable).collect();
                dropped += weights.iter().filter(|&&x| x == 0.0).count();
                weights
            });
            let name = |level: &Option<_>| level.as_ref().map_or_else(absent, level_name);
            Group {
                split: group.values.iter().map(name).collect(),
                data: group.data,
                weights,
            }
        })
        .collect();
    if dropped > 0 {
        result.warn(
            "W_WEIGHT_NOT_POSITIVE",
            &format!("{dropped} kasus tidak dihitung karena bobotnya hilang atau tidak positif."),
            &format!(
                "{dropped} cases do not count because their weight is missing or not positive."
            ),
        );
    }
    groups
}

fn absent() -> Words {
    w("(hilang)", "(missing)")
}

/// The label of a value, or the value itself.
pub(crate) fn level_name(level: &stat_data::Level) -> Words {
    match &level.label {
        Some(label) => Words::same(label),
        None => Words::same(&scalar(&level.value)),
    }
}

pub(crate) fn scalar(value: &Scalar) -> String {
    match value {
        Scalar::Number(x) if *x != 0.0 && !(1e-5..1e15).contains(&x.abs()) => format!("{x:e}"),
        Scalar::Number(x) => x.to_string(),
        Scalar::Text(text) if text.trim().is_empty() => format!("\"{text}\""),
        Scalar::Text(text) => text.clone(),
    }
}

impl<'a> Group<'a> {
    pub fn weight(&self, row: usize) -> f64 {
        self.weights.as_ref().map_or(1.0, |weights| weights[row])
    }

    pub fn weighted(&self) -> bool {
        self.weights.is_some()
    }

    fn numbers(&self, name: &str) -> Result<Cow<'a, [f64]>, EngineError> {
        let column = self.data.column(name).ok_or_else(|| unknown(name))?;
        column.numeric().ok_or_else(|| {
            EngineError::new(
                ErrorCode::TypeMismatch,
                format!("Variabel \"{name}\" tidak berisi angka."),
                format!("Variable \"{name}\" does not contain numbers."),
            )
        })
    }

    /// Which rows have a value for all of these numeric variables.
    pub fn complete(&self, names: &[String]) -> Result<Vec<bool>, EngineError> {
        let mut complete = vec![true; self.data.n_rows()];
        for name in names {
            for (complete, x) in complete.iter_mut().zip(self.numbers(name)?.iter()) {
                *complete &= !x.is_nan();
            }
        }
        Ok(complete)
    }

    /// The values of a numeric variable in the rows of a section. Cases that are not `usable` count
    /// as missing.
    pub fn values(
        &self,
        name: &str,
        section: impl Fn(usize) -> bool,
        usable: impl Fn(usize) -> bool,
    ) -> Result<Values, EngineError> {
        let numbers = self.numbers(name)?;
        let mut found = Values {
            values: Vec::with_capacity(numbers.len()),
            weights: self.weighted().then(Vec::new),
            cases: Vec::with_capacity(numbers.len()),
            missing: 0.0,
        };
        for (row, &x) in numbers.iter().enumerate() {
            let weight = self.weight(row);
            if weight == 0.0 || !section(row) {
                continue;
            }
            if x.is_nan() || !usable(row) {
                found.missing += weight;
                continue;
            }
            found.values.push(x);
            found.cases.push(self.data.row_index(row) + 1);
            if let Some(weights) = &mut found.weights {
                weights.push(weight);
            }
        }
        Ok(found)
    }
}

pub(crate) fn unknown(name: &str) -> EngineError {
    EngineError::new(
        ErrorCode::InvalidRequest,
        format!("Variabel \"{name}\" tidak ada."),
        format!("There is no variable \"{name}\"."),
    )
}

/// The name of a variable, after its label if it has one.
pub(crate) fn variable(data: &DatasetView<'_>, name: &str) -> Words {
    match data.column(name).and_then(|column| column.label()) {
        Some(label) if label != name => Words::same(&format!("{label} ({name})")),
        _ => Words::same(name),
    }
}

/// One text column for each split variable.
pub(crate) fn split_columns(data: &DatasetView<'_>) -> Vec<Column> {
    data.split_columns()
        .enumerate()
        .map(|(index, column)| {
            let label = Words::same(column.label().unwrap_or(column.name()));
            Column::text(&format!("split_{}", index + 1), label)
        })
        .collect()
}

pub(crate) fn split_cells(split: &[Words]) -> Vec<Cell> {
    split.iter().cloned().map(Cell::from).collect()
}

/// `None` for a group without split variables, otherwise its values.
pub(crate) fn split_name(split: &[Words]) -> Option<Words> {
    let join = |language: fn(&Words) -> &str| {
        let names: Vec<&str> = split.iter().map(language).collect();
        names.join(" / ")
    };
    (!split.is_empty()).then(|| Words::new(join(|w| &w.id), join(|w| &w.en)))
}

/// Reports variables without any value, and nominal variables whose numbers are only codes.
///
/// It is an error when no variable has a value.
pub(crate) fn check_numeric(cx: &ValidateCx<'_>, names: &[String], slot: &str) -> ValidationReport {
    let mut report = ValidationReport::new();
    let columns: Vec<_> = names.iter().filter_map(|n| cx.data.column(n)).collect();
    let empty = |column: &stat_data::ColumnView<'_>| column.n_missing() == column.len();
    let none = columns.iter().all(empty);
    for column in &columns {
        let name = column.name();
        if empty(column) {
            let id = format!("Variabel \"{name}\" tidak memiliki nilai.");
            let en = format!("Variable \"{name}\" has no values.");
            let issue = if none {
                Issue::error(ErrorCode::NotEnoughObs, id, en)
            } else {
                Issue::warning("W_NO_VALUES", id, en)
            };
            report.push(issue.with_slot(slot).with_column(name));
        } else if column.measure() == Measure::Nominal && column.dtype() != DType::Bool {
            let issue = Issue::warning(
                "W_NOMINAL",
                format!("Variabel \"{name}\" nominal; rata-rata kodenya tidak bermakna."),
                format!("Variable \"{name}\" is nominal; the mean of its codes has no meaning."),
            );
            report.push(issue.with_slot(slot).with_column(name));
        }
    }
    report
}

/// A result with the references of the method.
pub(crate) fn result_of(descriptor: MethodDescriptor) -> MethodResult {
    let mut result = MethodResult::new();
    result.references = descriptor.references;
    result
}
