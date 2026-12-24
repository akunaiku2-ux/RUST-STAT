//! `general.ttest.paired`.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Reference, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::summation::{dot, sum};
use stat_report::{Cell, Column, Words, decimals_for};

use super::means::one;
use super::standardized::{Effect, one_sample};
use super::{
    CHARTS, PROFILES, Plan, cumming_finch, effect_line, first_options, hedges, largest,
    last_options, no_correction, no_test, summary,
};
use crate::descriptives::{Unit, chart, no_values, table};
use crate::frame::{
    Group, Values, check_numeric, groups, listwise, numeric_slot, result_of, split_cells,
    split_columns, split_name, variable, w,
};

const FIRST: &str = "first";
const SECOND: &str = "second";

pub(crate) struct Paired;

/// Two variables in one split group, for the cases that have both.
struct Pair {
    lead: Vec<Cell>,
    name: Words,
    first: Unit,
    second: Unit,
    differences: Unit,
}

impl Pair {
    fn new(
        cx: &RunCx<'_>,
        group: &Group<'_>,
        (first, second): (&String, &String),
        complete: &[bool],
    ) -> Result<Self, EngineError> {
        let unit = |name: &String| -> Result<Unit, EngineError> {
            let label = variable(&cx.data, name);
            let values = group.values(name, |_| true, |row| complete[row])?;
            Ok(Unit::new(vec![label.clone().into()], label, values))
        };
        let (a, b) = (unit(first)?, unit(second)?);
        let name = Words::new(
            format!("{} - {}", a.name.id, b.name.id),
            format!("{} - {}", a.name.en, b.name.en),
        );
        let mut lead = split_cells(&group.split);
        lead.push(name.clone().into());
        let pairs = a.values.values.iter().zip(&b.values.values);
        let differences = Values {
            values: pairs.map(|(a, b)| a - b).collect(),
            weights: a.values.weights.clone(),
            cases: a.values.cases.clone(),
            missing: a.values.missing,
        };
        let title = match split_name(&group.split) {
            Some(split) => Words::new(
                format!("{}, {}", name.id, split.id),
                format!("{}, {}", name.en, split.en),
            ),
            None => name,
        };
        Ok(Self {
            differences: Unit::new(lead.clone(), title.clone(), differences),
            lead,
            name: title,
            first: a,
            second: b,
        })
    }

    /// Pearson's correlation; `NaN` if a variable is constant.
    fn correlation(&self) -> f64 {
        let (a, b) = (&self.first, &self.second);
        if a.sample.is_constant() || b.sample.is_constant() {
            return f64::NAN;
        }
        // The rest of the mean, relative to the standard deviation, is far below the rounding error.
        let score = |unit: &Unit| -> Vec<f64> {
            let moments = &unit.moments;
            let values = unit.values.values.iter();
            values.map(|x| (x - moments.mean) / moments.sd).collect()
        };
        let (x, y) = (score(a), score(b));
        let total = match &a.values.weights {
            Some(weights) => {
                let weighted: Vec<f64> = x.iter().zip(weights).map(|(x, w)| x * w).collect();
                dot(&weighted, &y)
            }
            None => sum(&x.iter().zip(&y).map(|(x, y)| x * y).collect::<Vec<f64>>()),
        };
        (total / (a.moments.n - 1.0)).clamp(-1.0, 1.0)
    }
}

/// The variable pairs of the request.
fn pairs(request: &MethodRequest) -> impl Iterator<Item = (&String, &String)> {
    request.role(FIRST).iter().zip(request.role(SECOND))
}

impl Method for Paired {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.paired",
            "Uji t sampel berpasangan",
            "Paired-samples t test",
        )
        .with_description(
            "Membandingkan rata-rata dua pengukuran pada kasus yang sama lewat selisihnya, dengan \
             interval kepercayaan dan ukuran efek.",
            "Compares the means of two measurements of the same cases through their differences, with \
             confidence interval and effect sizes.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(
            FIRST,
            "Pengukuran pertama",
            "First measurement",
        ))
        .with_slot(numeric_slot(
            SECOND,
            "Pengukuran kedua",
            "Second measurement",
        ));
        let descriptor = first_options(descriptor).with_option(
            OptionSpec::float(
                "null_difference",
                "Selisih menurut hipotesis nol",
                "Difference under the null hypothesis",
                0.0,
            )
            .advanced(),
        );
        last_options(descriptor)
            .with_reference(hedges())
            .with_reference(cumming_finch())
            .with_reference(
                Reference::new(
                    "fitts_2020",
                    "Fitts, D. A. (2020). Commentary on \"A review of effect sizes and their \
                     confidence intervals, Part I: The Cohen's d family\": The degrees of freedom for \
                     paired samples designs. The Quantitative Methods for Psychology, 16(4), 281-294.",
                    "Mengapa d dengan simpangan baku rata-rata tidak diberi interval.",
                    "Why d with the average standard deviation has no interval.",
                )
                .with_doi("10.20982/tqmp.16.4.p281")
                .verified(),
            )
            .with_verification(
                VerificationLevel::Published,
                &[
                    "Stata manual, ttest: example 4, fuel data",
                    "R, sleep data: test and interval",
                    "Printed SPSS output (Peter, 2024): effect sizes and intervals",
                ],
            )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(FIRST), FIRST);
        let second = check_numeric(cx, request.role(SECOND), SECOND);
        for issue in second.issues {
            report.push(issue);
        }
        let (first, second) = (request.role(FIRST), request.role(SECOND));
        if first.len() != second.len() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Ada {} pengukuran pertama dan {} pengukuran kedua; jumlahnya harus sama.",
                        first.len(),
                        second.len()
                    ),
                    format!(
                        "There are {} first and {} second measurements; the numbers must be equal.",
                        first.len(),
                        second.len()
                    ),
                )
                .with_slot(SECOND),
            );
        }
        for (_, second) in pairs(request).filter(|(first, second)| first == second) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{second}\" dipasangkan dengan dirinya sendiri."),
                    format!("Variable \"{second}\" is paired with itself."),
                )
                .with_slot(SECOND)
                .with_column(second),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let plan = Plan::new(request, "null_difference");
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let every = [request.role(FIRST), request.role(SECOND)].concat();
        let mut found: Vec<Pair> = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            cx.progress((70 * index / groups.len()) as u8, "groups");
            for (first, second) in pairs(request) {
                cx.check_cancelled()?;
                let complete = if listwise(request) {
                    group.complete(&every)?
                } else {
                    group.complete(&[first.clone(), second.clone()])?
                };
                found.push(Pair::new(cx, group, (first, second), &complete)?);
            }
        }

        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("pair", w("Pasangan", "Pair")));
        let units = || found.iter().flat_map(|pair| [&pair.first, &pair.second]);
        let decimals = decimals_for(units().map(|unit| unit.moments.sd));
        let fine = decimals_for(found.iter().map(|pair| pair.differences.moments.se()));
        let mut cases = table("cases", w("Pasangan", "Pairs"), &lead)
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")))
            .column(Column::num("r", w("Korelasi", "Correlation"), 3).bounded());
        let mut statistics = table("statistics", w("Pengukuran", "Measurements"), &lead)
            .column(Column::text("variable", w("Variabel", "Variable")))
            .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
            .column(Column::num(
                "sd",
                w("Simpangan baku", "Std. deviation"),
                decimals,
            ))
            .column(Column::num(
                "se",
                w("Galat baku rata-rata", "Std. error of the mean"),
                decimals_for(units().map(|unit| unit.moments.se())),
            ));
        let mut tests = plan.columns(
            table("tests", w("Uji t berpasangan", "Paired t test"), &lead),
            w("Rata-rata selisih", "Mean difference"),
            fine,
        );
        let mut effects = plan.effect_columns(
            table("effects", w("Ukuran efek", "Effect sizes"), &lead),
            decimals_for(found.iter().map(|pair| pair.differences.moments.sd)),
        );
        for pair in &found {
            cx.check_cancelled()?;
            let (first, second, differences) = (&pair.first, &pair.second, &pair.differences);
            let with = |cells: &[Cell]| [pair.lead.as_slice(), cells].concat();
            cases.row(with(&[
                Cell::Number(differences.moments.n),
                Cell::Number(differences.values.missing),
                Cell::or(
                    pair.correlation(),
                    &w(
                        "diperlukan sedikitnya dua pasang dan nilai yang bervariasi",
                        "at least two pairs and values that vary are needed",
                    ),
                ),
            ]));
            for unit in [first, second] {
                let two = unit.reason("two", "dua");
                statistics.row(with(&[
                    unit.name.clone().into(),
                    Cell::or(unit.moments.mean, &no_values()),
                    Cell::or(unit.moments.sd, &two),
                    Cell::or(unit.moments.se(), &two),
                ]));
            }
            // Each difference carries the rounding of the two measurements.
            let most = largest(first.sample.values()).max(largest(second.sample.values()));
            let group = summary(differences, most);
            let reason = no_test(differences);
            tests.row(with(&plan.line(&one(group), &reason)));
            let d = one_sample(group, 0.0, plan.alpha);
            effects.row(with(&effect_line(
                w(
                    "d Cohen, simpangan baku selisih",
                    "Cohen's d, standard deviation of the differences",
                ),
                &d,
                &reason,
            )));
            effects.row(with(&effect_line(
                w(
                    "g Hedges, simpangan baku selisih",
                    "Hedges' g, standard deviation of the differences",
                ),
                &d.corrected(group.n - 1.0),
                &no_correction(differences),
            )));
            let unit = ((first.moments.variance + second.moments.variance) / 2.0).sqrt();
            let average = Effect {
                unit,
                value: group.mean / unit,
                lower: f64::NAN,
                upper: f64::NAN,
            };
            let reason = w(
                "kedua pengukuran harus bervariasi dan memiliki sedikitnya dua kasus",
                "the measurements must vary and have at least two cases",
            );
            let mut line = effect_line(
                w(
                    "d Cohen, akar rata-rata kedua varians",
                    "Cohen's d, root of the average variance",
                ),
                &average,
                &reason,
            );
            if average.value.is_finite() {
                let none = Cell::Undefined(w(
                    "intervalnya bergantung pada korelasi populasi dan tidak dihitung",
                    "its interval depends on the correlation in the population and is not computed",
                ));
                line[3] = none.clone();
                line[4] = none;
            }
            effects.row(with(&line));
        }
        result.push(cases.build());
        result.push(statistics.build());
        result.push(tests.build());
        result.push(effects.build());

        if request.option_bool("charts") != Some(false) {
            if found.len() > CHARTS {
                result.warn(
                    "W_CHARTS_OMITTED",
                    &format!("Grafik hanya dibuat untuk paling banyak {CHARTS} pasangan."),
                    &format!("Charts are only made for at most {CHARTS} pairs."),
                );
            } else {
                for (index, pair) in found.iter().enumerate() {
                    let number = index + 1;
                    let both = [&pair.first, &pair.second];
                    let boxes = chart::boxes(&format!("box_{number}"), &pair.name, &both);
                    let id = format!("normal_{number}");
                    let normal = chart::normal_plot(&id, &pair.name, &pair.differences);
                    for chart in boxes.into_iter().chain(normal) {
                        result.push(chart);
                    }
                }
            }
        }
        Ok(result)
    }
}
