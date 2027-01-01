//! `general.crosstabs`. Specification: `docs/literature/crosstabs.md`.

mod association;
mod cochran_q;
mod cohens_kappa;
pub mod effects;
pub mod exact;
mod mantel_haenszel;
mod mcnemar;
mod risk;

use stat_contract::{EngineError, ErrorCode, Issue, Profile, Scalar, Slot, ValidationReport};
use stat_data::DatasetView;
use stat_data::method::{MethodRegistry, RunCx};
use stat_math::summation::sum;
use stat_report::{Column, TableBuilder, Words};

use crate::frame::{Group, level_name, split_columns, unknown, w};

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(association::Association);
    registry.register(cochran_q::CochranQ);
    registry.register(cohens_kappa::CohensKappa);
    registry.register(mantel_haenszel::MantelHaenszel);
    registry.register(mcnemar::McNemar);
    registry.register(risk::RiskOddsRatio);
}

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// The categories of a variable in the whole dataset, so that all split groups share them.
pub(crate) struct Categories {
    pub names: Vec<Words>,
    values: Vec<Scalar>,
}

impl Categories {
    pub fn new(data: &DatasetView<'_>, name: &str) -> Result<Self, EngineError> {
        let column = data.column(name).ok_or_else(|| unknown(name))?;
        let levels = column.categorical().levels;
        Ok(Self {
            names: levels.iter().map(level_name).collect(),
            values: levels.into_iter().map(|level| level.value).collect(),
        })
    }

    /// The category of each row of a group.
    pub fn codes(&self, group: &Group<'_>, name: &str) -> Result<Vec<Option<usize>>, EngineError> {
        let column = group.data.column(name).ok_or_else(|| unknown(name))?;
        let part = column.categorical();
        let places: Vec<Option<usize>> = part
            .levels
            .iter()
            .map(|level| self.values.iter().position(|value| *value == level.value))
            .collect();
        let codes = part.codes.iter();
        Ok(codes.map(|code| code.and_then(|i| places[i])).collect())
    }
}

/// The weights of the cases in each combination of two variables.
struct Counts {
    /// One vector for each row of the table.
    cells: Vec<Vec<f64>>,
    row_totals: Vec<f64>,
    column_totals: Vec<f64>,
    n: f64,
    /// Weight of the cases without a value for one of the variables.
    missing: f64,
}

impl Counts {
    fn new(
        group: &Group<'_>,
        (row, rows): (&str, &Categories),
        (column, columns): (&str, &Categories),
    ) -> Result<Self, EngineError> {
        let row_codes = rows.codes(group, row)?;
        let column_codes = columns.codes(group, column)?;
        let mut weights = vec![vec![Vec::new(); columns.names.len()]; rows.names.len()];
        let mut missing = Vec::new();
        for (case, codes) in row_codes.iter().zip(&column_codes).enumerate() {
            let weight = group.weight(case);
            match codes {
                _ if weight == 0.0 => {}
                (Some(i), Some(j)) => weights[*i][*j].push(weight),
                _ => missing.push(weight),
            }
        }
        let cells: Vec<Vec<f64>> = weights
            .iter()
            .map(|row| row.iter().map(|weights| sum(weights)).collect())
            .collect();
        let row_totals: Vec<f64> = cells.iter().map(|row| sum(row)).collect();
        let column = |j: usize| sum(&cells.iter().map(|row| row[j]).collect::<Vec<_>>());
        Ok(Self {
            n: sum(&row_totals),
            column_totals: (0..columns.names.len()).map(column).collect(),
            row_totals,
            cells,
            missing: sum(&missing),
        })
    }

    fn whole(&self) -> bool {
        self.cells.iter().flatten().all(|cell| cell.fract() == 0.0)
    }
}

pub(crate) fn slot(key: &str, id: &str, en: &str) -> Slot {
    Slot::new(key, id, en).with_count(1, Some(1))
}

/// Adds an error unless the variable has between two and `most` categories.
pub(crate) fn check_categories(
    data: &DatasetView<'_>,
    slot: &str,
    name: &str,
    most: usize,
    report: &mut ValidationReport,
) {
    let Some(column) = data.column(name) else {
        return;
    };
    let found = column.categorical().levels.len();
    let issue = if found < 2 {
        Issue::error(
            ErrorCode::NotEnoughObs,
            format!("Variabel \"{name}\" memiliki {found} kategori; diperlukan sedikitnya dua."),
            format!("Variable \"{name}\" has {found} categories; at least two are needed."),
        )
    } else if found > most {
        Issue::error(
            ErrorCode::InvalidRequest,
            format!(
                "Variabel \"{name}\" memiliki {found} kategori; paling banyak {most}. Gabungkan \
                 kategorinya atau saring datanya."
            ),
            format!(
                "Variable \"{name}\" has {found} categories; at most {most} are possible. Combine \
                 categories or filter the data."
            ),
        )
    } else {
        return;
    };
    report.push(issue.with_slot(slot).with_column(name));
}

/// Adds an error if both roles hold the same variable.
pub(crate) fn check_different(
    slot: &str,
    first: &[String],
    second: &[String],
    report: &mut ValidationReport,
) {
    if let (Some(first), Some(second)) = (first.first(), second.first())
        && first == second
    {
        let issue = Issue::error(
            ErrorCode::InvalidRequest,
            "Pilih dua variabel yang berbeda.",
            "Choose two different variables.",
        );
        report.push(issue.with_slot(slot).with_column(second));
    }
}

/// A table that starts with the split variables.
fn table(cx: &RunCx<'_>, id: &str, title: Words, lead: Vec<Column>) -> TableBuilder {
    split_columns(&cx.data)
        .into_iter()
        .chain(lead)
        .fold(TableBuilder::new(id, title), TableBuilder::column)
}

fn whole_numbers() -> Words {
    w(
        "perhitungan eksak memerlukan frekuensi bulat",
        "exact calculations need whole counts",
    )
}
