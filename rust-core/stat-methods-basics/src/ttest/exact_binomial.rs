//! `general.ttest.exact_binomial_test`: exact binomial test with the Clopper-Pearson interval.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::means::Alternative;
use super::proportions::{
    exact_binomial, success_level, success_option, success_value_option, tally,
};
use super::{PROFILES, first_options};
use crate::frame::{
    alpha, groups, level, result_of, split_cells, split_columns, unknown, variable, w,
};

const SLOT: &str = "variables";

pub(crate) struct ExactBinomialTest;

fn reason_weighted() -> Words {
    w(
        "uji binomial eksak memerlukan kasus tak tertimbang",
        "the exact binomial test needs unweighted cases",
    )
}

fn reason_null() -> Words {
    w(
        "proporsi nol harus tegas antara 0 dan 1",
        "the null proportion must be strictly between 0 and 1",
    )
}

impl Method for ExactBinomialTest {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.exact_binomial_test",
            "Uji binomial eksak",
            "Exact binomial test",
        )
        .with_description(
            "Menguji jumlah keberhasilan suatu kategori secara eksak menurut distribusi binomial, \
             dengan interval Clopper-Pearson.",
            "Tests the count of successes of a category exactly under the binomial distribution, \
             with the Clopper-Pearson interval.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(SLOT, "Variabel", "Variables").with_count(1, None));
        first_options(descriptor)
        .with_option(
            OptionSpec::float(
                "null_proportion",
                "Proporsi menurut hipotesis nol",
                "Proportion under the null hypothesis",
                0.5,
            )
            .with_range(Some(0.0), Some(1.0)),
        )
        .with_option(success_option())
        .with_option(success_value_option())
        .with_reference(
            stat_contract::Reference::new(
                "clopper_pearson_1934",
                "Clopper, C. J., & Pearson, E. S. (1934). The use of confidence or fiducial limits \
                 illustrated in the case of the binomial. Biometrika, 26(4), 404-413.",
                "Interval eksak untuk proporsi binomial.",
                "Exact interval for a binomial proportion.",
            )
            .with_doi("10.1093/biomet/26.4.404")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "R binom.test(51, 235, 1/6) values reproduced in the tests of statsmodels 0.15 (main branch), Python twin in stats/ of this repository (P-101)",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for name in request.role(SLOT) {
            let Some(column) = cx.data.column(name) else {
                continue;
            };
            let categories = column.categorical();
            let issue = match success_level(&column, &categories, request) {
                Err(error) => Issue::error(error.code, error.message_id, error.message_en),
                Ok(_) if categories.levels.is_empty() => Issue::error(
                    ErrorCode::NotEnoughObs,
                    format!("Variabel \"{name}\" tidak memiliki nilai."),
                    format!("Variable \"{name}\" has no values."),
                ),
                Ok(_) if categories.levels.len() == 1 => Issue::warning(
                    "W_ONE_CATEGORY",
                    format!("Semua kasus \"{name}\" memiliki nilai yang sama."),
                    format!("All cases of \"{name}\" have the same value."),
                ),
                Ok(_) => continue,
            };
            report.push(issue.with_slot(SLOT).with_column(name));
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let level_value = level(request);
        let alpha_value = alpha(level_value);
        let pi0 = request.option_f64("null_proportion").unwrap_or(0.5);
        let alternative = match request.option_str("alternative") {
            Some("less") => Alternative::Less,
            Some("greater") => Alternative::Greater,
            _ => Alternative::TwoSided,
        };
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        struct Row {
            lead: Vec<Cell>,
            count: f64,
            n: f64,
            missing: f64,
            weighted: bool,
            found: Option<(f64, f64, f64)>,
        }
        let mut rows: Vec<Row> = Vec::new();
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((90 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            for name in request.role(SLOT) {
                let whole = cx.data.column(name).ok_or_else(|| unknown(name))?;
                let categories = whole.categorical();
                let Some(level_index) = success_level(&whole, &categories, request)? else {
                    continue;
                };
                let success = &categories.levels[level_index].value;
                let counted = tally(group, name, success)?;
                let found = if counted.weighted {
                    None
                } else {
                    exact_binomial(
                        counted.success,
                        counted.n,
                        pi0,
                        alternative,
                        alpha_value,
                    )
                };
                let mut lead = split_cells(&group.split);
                lead.push(Cell::from(variable(&cx.data, name)));
                rows.push(Row {
                    lead,
                    count: counted.success,
                    n: counted.n,
                    missing: counted.missing,
                    weighted: counted.weighted,
                    found,
                });
            }
        }
        let decimals = decimals_for(
            rows.iter()
                .filter(|row| row.n > 0.0)
                .map(|row| row.count / row.n),
        )
        .max(3);
        let mut lead_columns = split_columns(&cx.data);
        lead_columns.push(Column::text("variable", w("Variabel", "Variable")));
        let [lower, upper] = crate::descriptives::limit_columns(level_value, decimals);
        let mut tests = crate::descriptives::table(
            "tests",
            w("Uji binomial eksak", "Exact binomial test"),
            &lead_columns,
        )
        .column(Column::int("count", w("Frekuensi", "Count")))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(
            Column::num("proportion", w("Proporsi", "Proportion"), decimals).bounded(),
        )
        .column(Column::num("null", w("Nol", "Null"), decimals))
        .column(Column::p("p", w("p", "p")))
        .column(lower.bounded())
        .column(upper.bounded());
        for row in rows {
            let mut line = row.lead;
            line.push(row.count.into());
            line.push(row.n.into());
            line.push(row.missing.into());
            if row.n > 0.0 {
                line.push(Cell::Number(row.count / row.n));
            } else {
                line.push(Cell::Undefined(crate::descriptives::no_values()));
            }
            line.push(pi0.into());
            match row.found {
                Some((p, lo, hi)) => {
                    line.push(p.into());
                    line.push(lo.into());
                    line.push(hi.into());
                }
                None => {
                    let why = if row.weighted {
                        reason_weighted()
                    } else if row.n > 0.0 {
                        reason_null()
                    } else {
                        crate::descriptives::no_values()
                    };
                    line.extend(vec![Cell::Undefined(why); 3]);
                }
            }
            tests.row(line);
        }
        result.push(tests.build());
        Ok(result)
    }
}
