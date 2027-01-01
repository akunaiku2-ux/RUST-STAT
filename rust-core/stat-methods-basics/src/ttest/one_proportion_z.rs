//! `general.ttest.one_proportion_z`: score z test of one proportion, with the Wilson interval.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, decimals_for};

use super::means::Alternative;
use super::proportions::{one_proportion_z, success_level, success_option, success_value_option, tally};
use super::{PROFILES, first_options};
use crate::descriptives::{limit_columns, no_values};
use crate::frame::{alpha, groups, level, result_of, split_cells, split_columns, unknown, variable, w};

const SLOT: &str = "variables";

pub(crate) struct OneProportionZ;

fn reason_null() -> stat_report::Words {
    w(
        "proporsi nol harus tegas antara 0 dan 1",
        "the null proportion must be strictly between 0 and 1",
    )
}

impl Method for OneProportionZ {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.one_proportion_z",
            "Uji z satu proporsi",
            "One-proportion z test",
        )
        .with_description(
            "Menguji apakah proporsi suatu kategori berbeda dari nilai yang diberikan, dengan \\\n             statistik z skor dan interval Wilson.",
            "Tests whether the proportion of a category differs from a given value, with the score \\\n             z statistic and the Wilson interval.",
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
                    "wilson_1927",
                    "Wilson, E. B. (1927). Probable inference, the law of succession, and statistical \\\n                     inference. Journal of the American Statistical Association, 22(158), 209-212.",
                    "Interval Wilson.",
                    "The Wilson interval.",
                )
                .with_doi("10.1080/01621459.1927.10502953")
                .verified(),
            )
            .with_reference(
                stat_contract::Reference::new(
                    "brown_cai_dasgupta_2001",
                    "Brown, L. D., Cai, T. T., & DasGupta, A. (2001). Interval estimation for a binomial \\\n                     proportion. Statistical Science, 16(2), 101-133.",
                    "Perbandingan cakupan dan anjuran interval.",
                    "Comparison of coverage and recommended intervals.",
                )
                .with_doi("10.1214/ss/1009213286")
                .verified(),
            )
            .with_verification(
                VerificationLevel::Published,
                &["R prop.test (correct = FALSE) values reproduced in the tests of statsmodels 0.15 (main branch): 73 of 86 against 0.9, z squared 2.501292, Wilson interval (P-101)"],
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
        let level = level(request);
        let alpha = alpha(level);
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
            found: Option<(f64, f64, f64, f64)>,
        }
        let mut rows: Vec<Row> = Vec::new();
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((90 * index / client_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            for name in request.role(SLOT) {
                let whole = cx.data.column(name).ok_or_else(|| unknown(name))?;
                let categories = whole.categorical();
                let Some(level_index) = success_level(&whole, &categories, request)? else {
                    continue;
                };
                let success = &categories.levels[level_index].value;
                let counted = tally(group, name, success)?;
                let found = one_proportion_z(
                    counted.success,
                    counted.n,
                    pi0,
                    alternative,
                    alpha,
                );
                let mut lead = split_cells(&group.split);
                lead.push(Cell::Words(variable(&cx.data, name)));
                rows.push(Row {
                    lead,
                    count: counted.success,
                    n: counted.n,
                    missing: counted.missing,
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
        let [lower, upper] = limit_columns(level, decimals);
        let mut tests = crate::descriptives::table(
            "tests",
            w("Uji z proporsi", "One-proportion z test"),
            &lead_columns,
        )
        .column(Column::int("count", w("Frekuensi", "Count")))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(
            Column::num("proportion", w("Proporsi", "Proportion"), decimals).bounded(),
        )
        .column(Column::num("null", w("Nol", "Null"), decimals))
        .column(Column::num("z", w("z", "z"), 3))
        .column(Column::p("p", w("p", "p")))
        .column(lower.bounded())
        .column(upper.bounded());
        for row in rows {
            let empty = no_values();
            let reason = reason_null();
            let mut line = row.lead;
            line.push(row.count.into());
            line.push(row.n.into());
            line.push(row.missing.into());
            if row.n > 0.0 {
                line.push(Cell::Number(row.count / row.n));
            } else {
                line.push(Cell::Undefined(empty.clone()));
            }
            line.push(pi0.into());
            match row.found {
                Some((z, p, lo, hi)) => {
                    line.push(z.into());
                    line.push(p.into());
                    line.push(lo.into());
                    line.push(hi.into());
                }
                None => {
                    let why = if row.n > 0.0 { reason } else { empty };
                    line.extend(vec![Cell::Undefined(why.clone()); 4]);
                }
            }
            tests.row(line);
        }
        result.push(tests.build());
        Ok(result)
    }
}
