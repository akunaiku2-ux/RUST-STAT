//! `general.ttest.independent`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::means::{Approximation, Contrast, Group, pooled, unequal};
use super::standardized::{self, Effect, average, glass};
use super::{
    PROFILES, Plan, cumming_finch, effect_line, first_options, hedges, largest, last_options,
    summary,
};
use crate::comparison::{Comparison, Set, slots, validate};
use crate::descriptives::{Unit, scale_decimals};
use crate::frame::w;

pub(crate) struct Independent;

/// Which tests and effect sizes are wanted.
struct Choice {
    equal: bool,
    unequal: bool,
    approximation: Approximation,
    /// The pooled standard deviation instead of the root of the average variance.
    pooled_unit: bool,
}

impl Choice {
    fn new(request: &MethodRequest) -> Self {
        let variances = request.option_str("variances");
        Self {
            equal: matches!(variances, Some("equal" | "both")),
            unequal: variances != Some("equal"),
            approximation: if request.option_str("df") == Some("welch") {
                Approximation::Welch
            } else {
                Approximation::Satterthwaite
            },
            pooled_unit: request.option_str("standardizer") == Some("pooled"),
        }
    }

    /// Names and values of the tests.
    fn tests(&self, a: Group, b: Group) -> Vec<(Words, Contrast)> {
        let mut tests = Vec::new();
        if self.unequal {
            let test = unequal(a, b, self.approximation);
            tests.push((w("Tidak sama (Welch)", "Unequal (Welch)"), test));
        }
        if self.equal {
            tests.push((w("Sama (Student)", "Equal (Student)"), pooled(a, b)));
        }
        tests
    }

    fn effects(
        &self,
        (a, first): (Group, &Words),
        (b, second): (Group, &Words),
        alpha: f64,
    ) -> Vec<(Words, Effect)> {
        let (d, df) = if self.pooled_unit {
            let df = a.n + b.n - 2.0;
            let of_interval = if self.equal {
                df
            } else {
                unequal(a, b, self.approximation).df
            };
            (standardized::pooled(a, b, of_interval, alpha), df)
        } else {
            average(a, b, self.approximation, alpha)
        };
        vec![
            (w("d Cohen", "Cohen's d"), d),
            (w("g Hedges", "Hedges' g"), d.corrected(df)),
            (
                glass_name(first),
                glass(a, b, a, b, self.pooled_unit, alpha),
            ),
            (
                glass_name(second),
                glass(a, b, b, a, self.pooled_unit, alpha),
            ),
        ]
    }
}

fn glass_name(control: &Words) -> Words {
    Words::new(
        format!("Delta Glass, simpangan baku {}", control.id),
        format!("Glass's delta, standard deviation of {}", control.en),
    )
}

/// The two groups in the order of the difference.
fn pair(set: &Set, reverse: bool) -> Option<(&Unit, &Unit)> {
    match set.units.as_slice() {
        [first, second] if reverse => Some((second, first)),
        [first, second] => Some((first, second)),
        _ => None,
    }
}

/// Why a test or an effect size does not exist.
fn reason(a: Group, b: Group) -> Words {
    if a.n + b.n <= 2.0 {
        w(
            "diperlukan sedikitnya tiga kasus",
            "at least three cases are needed",
        )
    } else if a.n <= 1.0 || b.n <= 1.0 {
        w(
            "setiap kelompok harus memiliki sedikitnya dua kasus",
            "each group needs at least two cases",
        )
    } else {
        w(
            "nilainya tidak bervariasi di dalam kelompok",
            "the values do not vary within the group",
        )
    }
}

impl Method for Independent {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.independent",
            "Uji t dua sampel independen",
            "Independent-samples t test",
        )
        .with_description(
            "Membandingkan rata-rata variabel numerik antara dua kelompok, tanpa atau dengan asumsi \
             varians yang sama, dengan interval kepercayaan dan ukuran efek.",
            "Compares the means of a numeric variable in two groups, with or without assuming equal \
             variances, with confidence interval and effect sizes.",
        )
        .with_profiles(&PROFILES);
        let descriptor = first_options(slots(descriptor))
            .with_option(
                OptionSpec::choice(
                    "variances",
                    "Varians kedua kelompok",
                    "Variances of the groups",
                    &["unequal", "equal", "both"],
                    "unequal",
                )
                .with_default_for(Profile::Spss, "both")
                .with_default_for(Profile::Stata, "equal"),
            )
            .with_option(
                OptionSpec::choice(
                    "standardizer",
                    "Pembagi ukuran efek",
                    "Standardizer of the effect size",
                    &["average", "pooled"],
                    "average",
                )
                .with_default_for(Profile::Spss, "pooled")
                .with_default_for(Profile::Stata, "pooled"),
            )
            .with_option(OptionSpec::boolean(
                "reverse",
                "Kurangkan kelompok pertama dari kelompok kedua",
                "Subtract the first group from the second",
                false,
            ))
            .with_option(
                OptionSpec::float(
                    "null_difference",
                    "Selisih menurut hipotesis nol",
                    "Difference under the null hypothesis",
                    0.0,
                )
                .advanced(),
            )
            .with_option(
                OptionSpec::choice(
                    "df",
                    "Derajat bebas untuk varians tidak sama",
                    "Degrees of freedom for unequal variances",
                    &["satterthwaite", "welch"],
                    "satterthwaite",
                )
                .advanced(),
            );
        last_options(descriptor)
            .with_reference(
                Reference::new(
                    "welch_1947",
                    "Welch, B. L. (1947). The generalization of 'Student's' problem when several \
                     different population variances are involved. Biometrika, 34(1-2), 28-35.",
                    "Uji tanpa asumsi varians yang sama.",
                    "The test without equal variances.",
                )
                .with_doi("10.1093/biomet/34.1-2.28")
                .verified(),
            )
            .with_reference(
                Reference::new(
                    "satterthwaite_1946",
                    "Satterthwaite, F. E. (1946). An approximate distribution of estimates of \
                     variance components. Biometrics Bulletin, 2(6), 110-114.",
                    "Derajat bebas untuk varians yang tidak sama.",
                    "Degrees of freedom for unequal variances.",
                )
                .with_doi("10.2307/3002019")
                .verified(),
            )
            .with_reference(
                Reference::new(
                    "delacre_2017",
                    "Delacre, M., Lakens, D., & Leys, C. (2017). Why psychologists should by default \
                     use Welch's t-test instead of Student's t-test. International Review of Social \
                     Psychology, 30(1), 92-101.",
                    "Mengapa uji Welch menjadi pilihan awal.",
                    "Why the test of Welch is the default.",
                )
                .with_doi("10.5334/irsp.82")
                .verified(),
            )
            .with_reference(
                Reference::new(
                    "delacre_2021",
                    "Delacre, M., Lakens, D., Ley, C., Liu, L., & Leys, C. (2021). Why Hedges' g*s \
                     based on the non-pooled standard deviation should be reported with Welch's \
                     t-test. PsyArXiv.",
                    "Ukuran efek dengan akar rata-rata varians dan koreksi biasnya.",
                    "Effect size with the root of the average variance, and its correction.",
                )
                .with_doi("10.31234/osf.io/tu6mp")
                .verified(),
            )
            .with_reference(hedges())
            .with_reference(cumming_finch())
            .with_verification(
                VerificationLevel::Published,
                &[
                    "Stata manual, ttest: fuel data, pooled and Welch",
                    "Stata esize and esizei: d, g and Glass's delta with intervals, equal and unequal \
                     variances",
                    "R, sleep data: Welch test and interval",
                    "Printed SPSS output (Peter, 2024): effect sizes and intervals",
                ],
            )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, 2)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let plan = Plan::new(request, "null_difference");
        let choice = Choice::new(request);
        let reverse = request.option_bool("reverse") == Some(true);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let units = || comparison.sets.iter().flat_map(|set| &set.units);
        let fine = decimals_for(units().map(|unit| unit.moments.se()));
        let decimals = comparison.sets.iter().map(|set| scale_decimals(&set.units));
        let decimals = decimals.max().unwrap_or(2);
        let contrast = || Column::text("contrast", w("Selisih", "Difference"));
        let mut tests = plan.columns(
            comparison
                .table(cx, "tests", w("Uji t", "t test"))
                .column(contrast())
                .column(Column::text("variances", w("Varians", "Variances"))),
            w("Selisih rata-rata", "Mean difference"),
            fine,
        );
        let mut effects = plan.effect_columns(
            comparison
                .table(cx, "effects", w("Ukuran efek", "Effect sizes"))
                .column(contrast()),
            decimals,
        );
        effects.note(if choice.pooled_unit {
            w(
                "d dan g memakai simpangan baku gabungan. Intervalnya menganggap varians kedua kelompok \
                 sama.",
                "d and g use the pooled standard deviation. The intervals assume equal variances in both \
                 groups.",
            )
        } else {
            w(
                "d dan g memakai akar rata-rata kedua varians. Intervalnya tidak menganggap varians kedua \
                 kelompok sama.",
                "d and g use the root of the average of the two variances. The intervals do not assume \
                 equal variances.",
            )
        });
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let empty = Group {
                n: 0.0,
                mean: f64::NAN,
                variance: f64::NAN,
            };
            let (a, b, names, reason) = match pair(set, reverse) {
                Some((first, second)) => {
                    let values = [first, second].map(|unit| largest(unit.sample.values()));
                    let most = values[0].max(values[1]);
                    let (a, b) = (summary(first, most), summary(second, most));
                    (a, b, [first, second].map(group_name), reason(a, b))
                }
                None => {
                    let reason = w(
                        "kedua kelompok harus berisi kasus",
                        "both groups need cases",
                    );
                    let names = [w("kelompok 1", "group 1"), w("kelompok 2", "group 2")];
                    (empty, empty, names, reason)
                }
            };
            let name = Cell::from(Words::new(
                format!("({}) - ({})", names[0].id, names[1].id),
                format!("({}) - ({})", names[0].en, names[1].en),
            ));
            for (variances, test) in choice.tests(a, b) {
                let mut line = set.lead.clone();
                line.extend([name.clone(), variances.into()]);
                line.extend(plan.line(&test, &reason));
                tests.row(line);
            }
            for (measure, effect) in choice.effects((a, &names[0]), (b, &names[1]), plan.alpha) {
                let mut line = set.lead.clone();
                line.push(name.clone());
                line.extend(effect_line(measure, &effect, &reason));
                effects.row(line);
            }
        }
        comparison.tables.push(tests.build());
        comparison.tables.push(effects.build());
        Ok(comparison.finish())
    }
}

/// The variable of the groups with its value.
fn group_name(unit: &Unit) -> Words {
    match unit.lead.last() {
        Some(Cell::Words(name)) => name.clone(),
        _ => unit.name.clone(),
    }
}
