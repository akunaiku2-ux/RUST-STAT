//! `general.nonpar.chi_square_goodness_of_fit`: specification in
//! `docs/literature/nonpar.md`.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words, decimals_for};

use crate::crosstabs::{check_categories, slot};
use crate::descriptives::table;
use crate::frame::{groups, level_name, result_of, split_cells, split_columns, w};

use super::reference;

const VARIABLE: &str = "variables";

/// The most categories.
const MAX_CATEGORIES: usize = 1000;

/// Tolerance for the sum of the entered probabilities.
const SUM_TOLERANCE: f64 = 1e-8;

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(GoodnessOfFit);
}

struct GoodnessOfFit;

/// Parses the `probabilities` option into `k` probabilities: empty means equal, values are
/// rescaled when asked; `None` when the text is not usable.
fn parse_probabilities(text: &str, k: usize, rescale: bool) -> Option<Vec<f64>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Some(vec![1.0 / k as f64; k]);
    }
    let mut probs = Vec::with_capacity(k);
    for part in trimmed.split(',') {
        let value: f64 = part.trim().parse().ok()?;
        if !value.is_finite() || value < 0.0 {
            return None;
        }
        probs.push(value);
    }
    if probs.len() != k {
        return None;
    }
    let total = sum(&probs);
    if total <= 0.0 {
        return None;
    }
    if (total - 1.0).abs() > SUM_TOLERANCE {
        if !rescale {
            return None;
        }
        for p in &mut probs {
            *p /= total;
        }
    }
    Some(probs)
}

fn reason_zero_expected() -> Words {
    w(
        "peluang nol dengan pengamatan positif",
        "zero probability with a positive observed count",
    )
}

fn reason_no_cases() -> Words {
    w(
        "tidak ada kasus dalam kelompok ini",
        "no cases in this group",
    )
}

fn reason_probability_count() -> Words {
    w(
        "jumlah peluang tidak sama dengan jumlah kategori dalam kelompok ini",
        "the number of probabilities differs from the number of categories in this group",
    )
}

fn reason_df() -> Words {
    w(
        "derajat bebas kurang dari satu",
        "fewer than one degree of freedom",
    )
}

/// One split group's goodness-of-fit computation.
struct Computed {
    lead: Vec<Cell>,
    total: f64,
    missing: f64,
    categories: Vec<Words>,
    observed: Vec<f64>,
    expected: Vec<f64>,
    statistic: f64,
    df: i64,
    p: f64,
    test_reason: Option<Words>,
    category_reason: Option<Words>,
    smallest_expected: f64,
}

/// The expected counts, the statistic, the smallest positive expected count, and whether every
/// positive count has a positive expectation.
fn compute(observed: &[f64], total: f64, probs: &Option<Vec<f64>>) -> (Vec<f64>, f64, f64, bool) {
    let (expected, statistic, smallest, usable) = match probs {
        None => (
            vec![f64::NAN; observed.len()],
            f64::NAN,
            f64::INFINITY,
            false,
        ),
        Some(probs) => {
            let mut expected = Vec::with_capacity(observed.len());
            let mut statistic = 0.0;
            let mut smallest = f64::INFINITY;
            let mut usable = true;
            for (index, &p) in probs.iter().enumerate() {
                let e = total * p;
                expected.push(e);
                if e > 0.0 {
                    smallest = smallest.min(e);
                    let d = observed[index] - e;
                    statistic += d * d / e;
                } else if observed[index] > 0.0 {
                    usable = false;
                }
            }
            (expected, statistic, smallest, usable)
        }
    };
    (expected, statistic, smallest, usable)
}

impl Method for GoodnessOfFit {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.nonpar.chi_square_goodness_of_fit",
            "Uji kesesuaian chi-kuadrat",
            "Chi-square goodness-of-fit test",
        )
        .with_description(
            "Membandingkan frekuensi pengamatan suatu variabel kategorik dengan frekuensi \
             harapan menurut peluang kategori; bobot kasus adalah frekuensinya.",
            "Compares the observed frequencies of a categorical variable with the expected \
             frequencies under category probabilities; case weights are the frequencies.",
        )
        .with_profiles(&super::PROFILES)
        .with_slot(slot(VARIABLE, "Variabel", "Variable"))
        .with_option(OptionSpec::text("probabilities", "Peluang", "Probabilities", "").advanced())
        .with_option(OptionSpec::boolean(
            "rescale_probabilities",
            "Skalakan ulang peluang",
            "Rescale probabilities",
            false,
        ))
        .with_option(
            OptionSpec::integer(
                "estimated_parameters",
                "Parameter yang diestimasi",
                "Estimated parameters",
                0,
            )
            .with_range(Some(0.0), None)
            .advanced(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "R chisq.test example: counts 89 37 30 28 2 with expected counts and statistic",
                "SciPy chisquare manual: uniform example statistic 2.0 and p = 0.849145036",
            ],
        )
        .with_reference(reference(
            "pearson_1900",
            "Pearson, K. (1900). On the criterion that a given system of deviations from the \
             probable in the case of a correlated system of variables is such that it can be \
             reasonably supposed to have arisen from random sampling. Philosophical Magazine, \
             Series 5, 50(302), 157-175.",
            "10.1080/14786440009463897",
            "Statistik chi-kuadrat untuk kesesuaian distribusi.",
            "The chi-square criterion for goodness of fit.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        let names = request.role(VARIABLE);
        if names.len() != 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "Pilih tepat satu variabel.",
                    "Choose exactly one variable.",
                )
                .with_slot(VARIABLE),
            );
            return report;
        }
        let name = &names[0];
        let Some(column) = cx.data.column(name) else {
            return report;
        };
        let k = column.categorical().levels.len();
        check_categories(&cx.data, VARIABLE, name, MAX_CATEGORIES, &mut report);
        if !(2..=MAX_CATEGORIES).contains(&k) {
            return report;
        }
        let rescale = request.option_bool("rescale_probabilities") == Some(true);
        let text = request.option_str("probabilities").unwrap_or("");
        if parse_probabilities(text, k, rescale).is_none() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Peluang harus berupa {k} bilangan tidak negatif yang berjumlah satu, \
                         atau kosong untuk peluang sama."
                    ),
                    format!(
                        "The probabilities must be {k} nonnegative numbers summing to one, or \
                         empty for equal probabilities."
                    ),
                )
                .with_slot(VARIABLE)
                .with_column(name),
            );
        }
        let estimated = request.option_i64("estimated_parameters").unwrap_or(0);
        if estimated < 0 || (k as i64) - 1 - estimated < 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "Jumlah parameter yang diestimasi harus menyisakan sedikitnya satu derajat \
                     bebas.",
                    "The number of estimated parameters must leave at least one degree of \
                     freedom.",
                )
                .with_slot(VARIABLE)
                .with_column(name),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let name = &request.role(VARIABLE)[0];
        let rescale = request.option_bool("rescale_probabilities") == Some(true);
        let text = request.option_str("probabilities").unwrap_or("");
        let estimated = request.option_i64("estimated_parameters").unwrap_or(0);
        let mut result = result_of(self.descriptor());
        let split_groups = groups(cx, &mut result);

        let mut computed: Vec<Computed> = Vec::new();
        for group in &split_groups {
            cx.check_cancelled()?;
            let Some(column) = group.data.column(name) else {
                continue;
            };
            let cat = column.categorical();
            let k = cat.levels.len();
            let mut observed = vec![0.0; k];
            let mut total = 0.0;
            let mut missing = 0.0;
            for (row, &code) in cat.codes.iter().enumerate() {
                let weight = group.weight(row);
                if weight == 0.0 {
                    continue;
                }
                match code {
                    Some(code) => {
                        observed[code] += weight;
                        total += weight;
                    }
                    None => missing += weight,
                }
            }
            let probs = parse_probabilities(text, k, rescale);
            let df = (k as i64) - 1 - estimated;
            let (expected, statistic, smallest_expected, usable) =
                compute(&observed, total, &probs);
            let (test_reason, category_reason, p) = if probs.is_none() {
                (
                    Some(reason_probability_count()),
                    Some(reason_probability_count()),
                    f64::NAN,
                )
            } else if total <= 0.0 {
                (Some(reason_no_cases()), None, f64::NAN)
            } else if df < 1 {
                (Some(reason_df()), None, f64::NAN)
            } else if !usable {
                (
                    Some(reason_zero_expected()),
                    Some(reason_zero_expected()),
                    f64::NAN,
                )
            } else {
                let p = ChiSquared::new(df as f64)
                    .map(|law| law.sf(statistic))
                    .unwrap_or(f64::NAN);
                (None, None, p)
            };
            computed.push(Computed {
                lead: split_cells(&group.split),
                total,
                missing,
                categories: cat.levels.iter().map(level_name).collect(),
                observed,
                expected,
                statistic,
                df,
                p,
                test_reason,
                category_reason,
                smallest_expected,
            });
        }

        let decimals = decimals_for(
            computed
                .iter()
                .flat_map(|c| c.observed.iter().chain(c.expected.iter()))
                .copied()
                .filter(|value| value.is_finite()),
        );
        let lead = split_columns(&cx.data);
        let mut cases = table("cases", w("Kasus", "Cases"), &lead)
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")));
        let mut categories = table("categories", w("Kategori", "Categories"), &lead)
            .column(Column::text("category", w("Kategori", "Category")))
            .column(Column::num("observed", w("Teramati", "Observed"), decimals))
            .column(Column::num(
                "expected",
                w("Diharapkan", "Expected"),
                decimals,
            ))
            .column(Column::num(
                "difference",
                w("Selisih", "Difference"),
                decimals,
            ))
            .column(Column::num(
                "contribution",
                w("Kontribusi", "Contribution"),
                decimals,
            ))
            .column(Column::num(
                "residual",
                w("Residu Pearson", "Pearson residual"),
                decimals,
            ));
        let mut tests = table("tests", w("Uji kesesuaian", "Goodness-of-fit test"), &lead)
            .column(Column::num("statistic", w("X²", "X²"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Derajat bebas adalah jumlah kategori dikurangi satu dan banyaknya parameter yang \
             diestimasi.",
            "The degrees of freedom are the number of categories minus one and minus the \
             number of estimated parameters.",
        ));

        let mut warned = false;
        for c in &computed {
            let with = |cells: &[Cell]| [c.lead.as_slice(), cells].concat();
            cases.row(with(&[Cell::Number(c.total), Cell::Number(c.missing)]));
            for (index, category) in c.categories.iter().enumerate() {
                let observed_i = c.observed[index];
                let expected_i = c.expected[index];
                let reason_cell = |reason: &Option<Words>| -> Cell {
                    match reason {
                        Some(reason) => Cell::Undefined(reason.clone()),
                        None => Cell::Number(0.0),
                    }
                };
                let (contribution, residual) = if expected_i > 0.0 {
                    let difference = observed_i - expected_i;
                    (
                        Cell::Number(difference * difference / expected_i),
                        Cell::Number(difference / expected_i.sqrt()),
                    )
                } else {
                    (
                        reason_cell(&c.category_reason),
                        reason_cell(&c.category_reason),
                    )
                };
                let expected_cell = if c.category_reason.is_some() && expected_i.is_nan() {
                    reason_cell(&c.category_reason)
                } else {
                    Cell::Number(expected_i)
                };
                categories.row(with(&[
                    category.clone().into(),
                    Cell::Number(observed_i),
                    expected_cell,
                    if expected_i.is_nan() {
                        reason_cell(&c.category_reason)
                    } else {
                        Cell::Number(observed_i - expected_i)
                    },
                    contribution,
                    residual,
                ]));
            }
            match &c.test_reason {
                Some(reason) => {
                    let df_cell = if reason == &reason_df() {
                        Cell::Undefined(reason.clone())
                    } else {
                        Cell::Number(c.df as f64)
                    };
                    tests.row(with(&[
                        Cell::Undefined(reason.clone()),
                        df_cell,
                        Cell::Undefined(reason.clone()),
                    ]));
                }
                None => {
                    if c.smallest_expected < 5.0 && !warned {
                        warned = true;
                        result.warn(
                            "W_SMALL_EXPECTED",
                            "Frekuensi harapan terkecil kurang dari 5; aproksimasi chi-kuadrat \
                             mungkin kurang baik.",
                            "The smallest expected count is below 5; the chi-square \
                             approximation may be poor.",
                        );
                    }
                    tests.row(with(&[
                        Cell::Number(c.statistic),
                        Cell::Number(c.df as f64),
                        Cell::Number(c.p),
                    ]));
                }
            }
        }
        result.push(cases.build());
        result.push(categories.build());
        result.push(tests.build());
        Ok(result)
    }
}
