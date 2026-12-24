//! `general.ttest.one_sample`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::means::one;
use super::standardized::one_sample;
use super::{
    CHARTS, PROFILES, Plan, cumming_finch, effect_line, first_options, hedges, largest,
    last_options, no_correction, no_test, summary,
};
use crate::descriptives::explore::{chart_name, group_units, lead_columns};
use crate::descriptives::{Unit, chart, no_values, scale_decimals, table};
use crate::frame::{check_numeric, groups, listwise, numeric_slot, result_of, variable, w};

const SLOT: &str = "variables";

pub(crate) struct OneSample;

impl Method for OneSample {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.one_sample",
            "Uji t satu sampel",
            "One-sample t test",
        )
        .with_description(
            "Membandingkan rata-rata variabel numerik dengan sebuah nilai yang ditentukan, dengan \
             interval kepercayaan dan ukuran efek.",
            "Compares the mean of a numeric variable with a given value, with confidence interval \
             and effect size.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(OptionSpec::float(
            "test_value",
            "Nilai pembanding",
            "Test value",
            0.0,
        ));
        last_options(first_options(descriptor))
            .with_reference(hedges())
            .with_reference(cumming_finch())
            .with_verification(
                VerificationLevel::Published,
                &[
                    "Stata manual, ttest: examples 1 and 6",
                    "Printed SPSS output (Peter, 2024): standardised mean difference and its intervals",
                ],
            )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        check_numeric(cx, request.role(SLOT), SLOT)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names = request.role(SLOT);
        let plan = Plan::new(request, "test_value");
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let mut units: Vec<Unit> = Vec::new();
        let mut titles: Vec<Words> = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            cx.progress((70 * index / groups.len()) as u8, "groups");
            let found = group_units(cx, group, names, &[], true, listwise(request))?;
            for (name, found) in names.iter().zip(found) {
                let label = variable(&cx.data, name);
                titles.extend(found.iter().map(|unit| chart_name(&label, unit)));
                units.extend(found);
            }
        }

        let lead = lead_columns(&cx.data, false);
        let decimals = scale_decimals(&units);
        let fine = decimals_for(units.iter().map(|unit| unit.moments.se()));
        let mut cases = table("cases", w("Kasus", "Cases"), &lead)
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")))
            .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
            .column(Column::num(
                "sd",
                w("Simpangan baku", "Std. deviation"),
                decimals,
            ));
        let mut tests = plan.columns(
            table("tests", w("Uji t", "t test"), &lead),
            w("Rata-rata", "Mean"),
            fine,
        );
        tests = tests.column(Column::num(
            "difference",
            w(
                "Selisih dari nilai pembanding",
                "Difference from test value",
            ),
            fine,
        ));
        let mut effects = plan.effect_columns(
            table("effects", w("Ukuran efek", "Effect sizes"), &lead),
            decimals,
        );
        for unit in &units {
            cx.check_cancelled()?;
            let group = summary(unit, largest(unit.sample.values()).max(plan.null.abs()));
            let (contrast, reason) = (one(group), no_test(unit));
            let with = |cells: &[Cell]| [unit.lead.as_slice(), cells].concat();
            cases.row(with(&[
                Cell::Number(group.n),
                Cell::Number(unit.values.missing),
                Cell::or(group.mean, &no_values()),
                Cell::or(unit.moments.sd, &unit.reason("two", "dua")),
            ]));
            let mut line = with(&plan.line(&contrast, &reason));
            line.push(Cell::or(contrast.difference - plan.null, &reason));
            tests.row(line);
            let d = one_sample(group, plan.null, plan.alpha);
            effects.row(with(&effect_line(w("d Cohen", "Cohen's d"), &d, &reason)));
            effects.row(with(&effect_line(
                w("g Hedges", "Hedges' g"),
                &d.corrected(group.n - 1.0),
                &no_correction(unit),
            )));
        }
        result.push(cases.build());
        result.push(tests.build());
        result.push(effects.build());

        if request.option_bool("charts") != Some(false) {
            if units.len() > CHARTS {
                result.warn(
                    "W_CHARTS_OMITTED",
                    &format!("Plot Q-Q hanya dibuat untuk paling banyak {CHARTS} kelompok."),
                    &format!("Q-Q plots are only made for at most {CHARTS} groups."),
                );
            } else {
                for (index, (unit, title)) in units.iter().zip(&titles).enumerate() {
                    let id = format!("normal_{}", index + 1);
                    if let Some(chart) = chart::normal_plot(&id, title, unit) {
                        result.push(chart);
                    }
                }
            }
        }
        Ok(result)
    }
}
