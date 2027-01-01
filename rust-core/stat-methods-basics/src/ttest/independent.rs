//! `general.ttest.independent`, `general.ttest.equivalence_tost`,
//! `general.ttest.two_proportions_z` and `general.ttest.variance_ratio_f`.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, Reference, Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, FisherF};
use stat_report::{Cell, Column, Words, decimals_for};

use super::means::{Alternative, Approximation, Contrast, Group, pooled, unequal};
use super::proportions::{
    success_level, success_option, success_value_option, tally_filtered, two_proportions_z,
};
use super::standardized::{self, Effect, average, glass};
use super::{
    PROFILES, Plan, cumming_finch, effect_line, first_options, hedges, largest, last_options,
    summary,
};
use crate::comparison::{Comparison, Set, slots, validate};
use crate::crosstabs::check_categories;
use crate::descriptives::limit_columns;
use crate::descriptives::{Unit, scale_decimals};
use crate::frame::{alpha, groups, result_of, split_cells, split_columns, unknown, variable};
use crate::frame::{level, w};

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

// =================================================================== TOST

const SLOT: &str = "variables";

pub(crate) struct EquivalenceTost;

struct TostChoice {
    equal: bool,
    unequal: bool,
    approximation: Approximation,
}

impl TostChoice {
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
        }
    }

    fn tests(&self, a: Group, b: Group) -> Vec<(Words, Contrast)> {
        let mut tests = Vec::new();
        if self.unequal {
            tests.push((
                w("Tidak sama (Welch)", "Unequal (Welch)"),
                unequal(a, b, self.approximation),
            ));
        }
        if self.equal {
            tests.push((w("Sama (Student)", "Equal (Student)"), pooled(a, b)));
        }
        tests
    }
}

impl Method for EquivalenceTost {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.equivalence_tost",
            "Uji equivalensi TOST (dua kelompok bebas)",
            "Equivalence test TOST (two independent groups)",
        )
        .with_description(
            "Menguji apakah perbedaan dua rata-rata berada di dalam batas equivalensi yang \
             diberikan, dengan dua uji t satu sisi (TOST).",
            "Tests whether the difference of two means lies inside given equivalence bounds, \
             with two one-sided t tests (TOST).",
        )
        .with_profiles(&PROFILES);
        let descriptor = slots(descriptor)
            .with_option(OptionSpec::float(
                "lower_bound",
                "Batas bawah equivalensi",
                "Lower equivalence bound",
                -0.5,
            ))
            .with_option(OptionSpec::float(
                "upper_bound",
                "Batas atas equivalensi",
                "Upper equivalence bound",
                0.5,
            ))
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
            .with_option(OptionSpec::boolean(
                "reverse",
                "Kurangkan kelompok pertama dari kelompok kedua",
                "Subtract the first group from the second",
                false,
            ))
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
                    "schuirmann_1987",
                    "Schuirmann, D. J. (1987). A comparison of the Two One-Sided Tests Procedure and \
                     the Power Approach for Assessing the Equivalence of Average Bioavailability. \
                     Journal of Pharmacokinetics and Biopharmaceutics, 15(6), 657-680.",
                    "Prosedur TOST.",
                    "The TOST procedure.",
                )
                .with_doi("10.1007/BF01068419")
                .verified(),
            )
            .with_reference(
                Reference::new(
                    "lakens_2017",
                    "Lakens, D. (2017). Equivalence tests: A practical primer for t tests, correlations, \
                     and meta-analyses. Social Psychological and Personality Science, 8(8), 355-362.",
                    "Penjelasan TOST dan hubungannya dengan interval kepercayaan.",
                    "An explanation of TOST and its relation to the confidence interval.",
                )
                .with_doi("10.1177/1948550617697177")
                .verified(),
            )
            .with_reference(hedges())
            .with_reference(cumming_finch())
            .with_verification(
                VerificationLevel::ReferenceImpl,
                &[
                    "Python twin in stats/ of this repository: sleep data against statsmodels ttost_ind (unequal), Welch p_tost 0.890110 with bounds -0.5 to 0.5, pooled p_tost 0.055871 with bounds -3 to 3 (P-101)",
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
        let choice = TostChoice::new(request);
        let reverse = request.option_bool("reverse") == Some(true);
        let low = request.option_f64("lower_bound").unwrap_or(-0.5);
        let upp = request.option_f64("upper_bound").unwrap_or(0.5);
        let level_value = level(request);
        let alpha2 = 2.0 * alpha(level_value);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let units = || comparison.sets.iter().flat_map(|set| &set.units);
        let fine = decimals_for(units().map(|unit| unit.moments.se()));
        let decimals = comparison
            .sets
            .iter()
            .map(|set| scale_decimals(&set.units))
            .max()
            .unwrap_or(2);
        let contrast = || Column::text("contrast", w("Selisih", "Difference"));
        let mut tests = comparison
            .table(
                cx,
                "tests",
                w("Uji equivalensi (TOST)", "Equivalence test (TOST)"),
            )
            .column(contrast())
            .column(Column::text("variances", w("Varians", "Variances")))
            .column(Column::num(
                "difference",
                w("Perbedaan", "Difference"),
                fine,
            ))
            .column(Column::num(
                "lower_bound",
                w("Batas bawah", "Lower bound"),
                fine,
            ))
            .column(Column::num(
                "upper_bound",
                w("Batas atas", "Upper bound"),
                fine,
            ))
            .column(Column::num("se", w("Galat baku", "Std. error"), fine))
            .column(Column::num("t_lower", w("t bawah", "t lower"), 3))
            .column(Column::num("t_upper", w("t atas", "t upper"), 3))
            .column(Column::num("df", w("dk", "df"), 2))
            .column(Column::p("p_lower", w("p bawah", "p lower")))
            .column(Column::p("p_upper", w("p atas", "p upper")))
            .column(Column::p("p_tost", w("p (TOST)", "p (TOST)")));
        tests.note(w(
            "Uji equivalensi berada pada batas yang dinyatakan di dalam selang kepercayaan 100(1-2\u{03b1})%.",
            "The equivalence test is at the bounds stated in the 100(1-2\u{03b1})% confidence interval.",
        ));
        let mut effects = comparison
            .table(cx, "effects", w("Ukuran efek", "Effect sizes"))
            .column(contrast())
            .column(Column::text("measure", w("Ukuran", "Measure")))
            .column(Column::num("unit", w("Pembagi", "Standardizer"), decimals))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 3));
        // Effect intervals of the equivalence test use the 100(1-2alpha)% level.
        let [elower, eupper] = limit_columns(1.0 - alpha2, 3);
        effects = effects.column(elower).column(eupper);
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let empty = Group {
                n: 0.0,
                mean: f64::NAN,
                variance: f64::NAN,
            };
            let (a, b, names, why) = match pair(set, reverse) {
                Some((first, second)) => {
                    let values = [first, second].map(|unit| largest(unit.sample.values()));
                    let most = values[0].max(values[1]);
                    let (a, b) = (summary(first, most), summary(second, most));
                    (a, b, [first, second].map(group_name), reason(a, b))
                }
                None => {
                    let why = w(
                        "kedua kelompok harus berisi kasus",
                        "both groups need cases",
                    );
                    let names = [w("kelompok 1", "group 1"), w("kelompok 2", "group 2")];
                    (empty, empty, names, why)
                }
            };
            let name = Cell::from(Words::new(
                format!("({}) - ({})", names[0].id, names[1].id),
                format!("({}) - ({})", names[0].en, names[1].en),
            ));
            for (variances, test) in choice.tests(a, b) {
                let bad = test.se.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater);
                let or = |value: f64| {
                    if bad {
                        Cell::Undefined(why.clone())
                    } else {
                        Cell::or(value, &why)
                    }
                };
                let t_lower = if bad {
                    f64::NAN
                } else {
                    (test.difference - low) / test.se
                };
                let t_upper = if bad {
                    f64::NAN
                } else {
                    (test.difference - upp) / test.se
                };
                let p_lower = test.p(low, Alternative::Greater);
                let p_upper = test.p(upp, Alternative::Less);
                let p_tost = p_lower.max(p_upper);
                let mut line = set.lead.clone();
                line.extend([
                    name.clone(),
                    variances.into(),
                    Cell::or(test.difference, &why),
                    low.into(),
                    upp.into(),
                    or(test.se),
                    or(t_lower),
                    or(t_upper),
                    or(test.df),
                    or(p_lower),
                    or(p_upper),
                    or(p_tost),
                ]);
                tests.row(line);
            }
            let (d, df) = average(a, b, choice.approximation, alpha2);
            let effects_of = [
                (w("d Cohen", "Cohen's d"), d),
                (w("g Hedges", "Hedges' g"), d.corrected(df)),
                (glass_name(&names[0]), glass(a, b, a, b, false, alpha2)),
                (glass_name(&names[1]), glass(a, b, b, a, false, alpha2)),
            ];
            for (measure, effect) in effects_of {
                let mut line = set.lead.clone();
                line.push(name.clone());
                line.extend(effect_line(measure, &effect, &why));
                effects.row(line);
            }
        }
        comparison.tables.push(tests.build());
        comparison.tables.push(effects.build());
        Ok(comparison.finish())
    }
}

// ================================================================ variance ratio

pub(crate) struct VarianceRatio;

fn variance_ratio(
    a: Group,
    b: Group,
    ratio0: f64,
    alternative: Alternative,
    alpha: f64,
) -> Option<(f64, f64, f64, f64, f64)> {
    if a.n < 2.0
        || b.n < 2.0
        || a.variance.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || b.variance.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || ratio0.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    {
        return None;
    }
    let ratio = a.variance / b.variance;
    let f = ratio / ratio0;
    let law = FisherF::new(a.n - 1.0, b.n - 1.0).ok()?;
    let p = match alternative {
        Alternative::TwoSided => (2.0 * law.cdf(f).min(law.sf(f))).min(1.0),
        Alternative::Less => law.cdf(f),
        Alternative::Greater => law.sf(f),
    };
    let lo = ratio / law.quantile(1.0 - alpha / 2.0);
    let hi = ratio / law.quantile(alpha / 2.0);
    Some((ratio, f, p, lo, hi))
}

impl Method for VarianceRatio {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.variance_ratio_f",
            "Uji rasio varians (F)",
            "Variance ratio test (F)",
        )
        .with_description(
            "Menguji apakah rasio dua varians sama dengan nilai yang diberikan, dengan statistik F.",
            "Tests whether the ratio of two variances equals a given value, with the F statistic.",
        )
        .with_profiles(&PROFILES);
        let descriptor = first_options(slots(descriptor))
            .with_option(
                OptionSpec::float(
                    "null_ratio",
                    "Rasio menurut hipotesis nol",
                    "Ratio under the null hypothesis",
                    1.0,
                )
                .advanced(),
            )
            .with_option(OptionSpec::boolean(
                "reverse",
                "Kurangkan kelompok pertama dari kelompok kedua",
                "Subtract the first group from the second",
                false,
            ));
        last_options(descriptor)
            .with_reference(
                Reference::new(
                    "box_1953",
                    "Box, G. E. P. (1953). Non-Normality and Tests on Variances. Biometrika, 40(3-4), \
                     318-335.",
                    "Kerapuhan uji varians terhadap nonnormalitas.",
                    "The fragility of variance tests under non-normality.",
                )
                .with_doi("10.1093/biomet/40.3-4.318")
                .verified(),
            )
            .with_verification(
                VerificationLevel::ReferenceImpl,
                &[
                    "Python twin in stats/ of this repository (SciPy f distribution): fuel data variances 10.568182 and 7.454545, ratio 1.417683, p 0.572475 (P-101)",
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
        let plan = Plan::new(request, "null_ratio");
        let ratio0 = plan.null;
        let reverse = request.option_bool("reverse") == Some(true);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let units = || comparison.sets.iter().flat_map(|set| &set.units);
        let fine = decimals_for(units().map(|unit| unit.moments.variance));
        let contrast = || Column::text("contrast", w("Selisih", "Difference"));
        let [lower, upper] = limit_columns(plan.level, fine);
        let mut tests = comparison
            .table(cx, "tests", w("Uji rasio varians", "Variance ratio test"))
            .column(contrast())
            .column(Column::num("variance1", w("Varians 1", "Variance 1"), fine))
            .column(Column::num("variance2", w("Varians 2", "Variance 2"), fine))
            .column(Column::num("ratio", w("Rasio", "Ratio"), fine))
            .column(Column::num("f", w("F", "F"), 3))
            .column(Column::num("df1", w("dk1", "df1"), 1))
            .column(Column::num("df2", w("dk2", "df2"), 1))
            .column(Column::p("p", w("p", "p")))
            .column(lower)
            .column(upper);
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let empty = Group {
                n: 0.0,
                mean: f64::NAN,
                variance: f64::NAN,
            };
            let (a, b, names, why) = match pair(set, reverse) {
                Some((first, second)) => {
                    let values = [first, second].map(|unit| largest(unit.sample.values()));
                    let most = values[0].max(values[1]);
                    let (a, b) = (summary(first, most), summary(second, most));
                    (a, b, [first, second].map(group_name), reason(a, b))
                }
                None => {
                    let why = w(
                        "kedua kelompok harus berisi kasus",
                        "both groups need cases",
                    );
                    let names = [w("kelompok 1", "group 1"), w("kelompok 2", "group 2")];
                    (empty, empty, names, why)
                }
            };
            let name = Cell::from(Words::new(
                format!("({}) - ({})", names[0].id, names[1].id),
                format!("({}) - ({})", names[0].en, names[1].en),
            ));
            let mut line = set.lead.clone();
            line.push(name);
            match variance_ratio(a, b, ratio0, plan.alternative, plan.alpha) {
                Some((ratio, f, p, lo, hi)) => {
                    line.extend([
                        a.variance.into(),
                        b.variance.into(),
                        ratio.into(),
                        f.into(),
                        (a.n - 1.0).into(),
                        (b.n - 1.0).into(),
                        p.into(),
                        lo.into(),
                        hi.into(),
                    ]);
                }
                None => {
                    line.push(Cell::or(a.variance, &why));
                    line.push(Cell::or(b.variance, &why));
                    line.extend(vec![Cell::Undefined(why.clone()); 7]);
                }
            }
            tests.row(line);
        }
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}

// =============================================================== two proportions

pub(crate) struct TwoProportionsZ;

const GROUP: &str = "group";

fn check_outcome(cx: &ValidateCx<'_>, request: &MethodRequest, report: &mut ValidationReport) {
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
}

impl Method for TwoProportionsZ {
    fn descriptor(&self) -> MethodDescriptor {
        let descriptor = MethodDescriptor::new(
            "general.ttest.two_proportions_z",
            "Uji z dua proporsi",
            "Two-proportion z test",
        )
        .with_description(
            "Menguji apakah proporsi suatu kategori sama dalam dua kelompok, dengan statistik z \
             gabungan dan interval Wald tak gabungan untuk selisihnya.",
            "Tests whether the proportion of a category is equal in two groups, with the pooled \
             z statistic and the unpooled Wald interval for the difference.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(SLOT, "Variabel", "Variables").with_count(1, None))
        .with_slot(Slot::new(GROUP, "Kelompok", "Group").with_count(0, Some(1)));
        let descriptor = first_options(descriptor)
            .with_option(success_option())
            .with_option(success_value_option());
        last_options(descriptor)
            .with_reference(
                Reference::new(
                    "brown_cai_dasgupta_2001",
                    "Brown, L. D., Cai, T. T., & DasGupta, A. (2001). Interval estimation for a binomial \
                     proportion. Statistical Science, 16(2), 101-133.",
                    "Perbandingan cakupan interval proporsi.",
                    "Comparison of coverage of proportion intervals.",
                )
                .with_doi("10.1214/ss/1009213286")
                .verified(),
            )
            .with_verification(
                VerificationLevel::Published,
                &[
                    "statsmodels proportions_ztest and confint_proportions_2indep (wald), Python twin in stats/ of this repository: 5 of 83 and 12 of 99, z -1.407830, p 0.159181 (P-101)",
                ],
            )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        check_outcome(cx, request, &mut report);
        for name in request.role(GROUP) {
            check_categories(&cx.data, GROUP, name, 2, &mut report);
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
        let alternative = match request.option_str("alternative") {
            Some("less") => Alternative::Less,
            Some("greater") => Alternative::Greater,
            _ => Alternative::TwoSided,
        };
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        let group_name = request.role(GROUP).first().cloned();
        struct TwoRow {
            lead: Vec<Cell>,
            x1: f64,
            n1: f64,
            x2: f64,
            n2: f64,
            missing: f64,
            found: Option<(f64, f64, f64, f64, f64)>,
        }
        let mut rows: Vec<TwoRow> = Vec::new();
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((90 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            for name in request.role(SLOT) {
                let whole = cx.data.column(name).ok_or_else(|| unknown(name))?;
                let categories = whole.categorical();
                let Some(level_index) = success_level(&whole, &categories, request)? else {
                    continue;
                };
                let success = categories.levels[level_index].value.clone();
                let mut lead = split_cells(&group.split);
                lead.push(Cell::from(variable(&cx.data, name)));
                let Some(gname) = &group_name else {
                    rows.push(TwoRow {
                        lead,
                        x1: 0.0,
                        n1: 0.0,
                        x2: 0.0,
                        n2: 0.0,
                        missing: 0.0,
                        found: None,
                    });
                    continue;
                };
                let gcolumn = group.data.column(gname).ok_or_else(|| unknown(gname))?;
                let gcodes = gcolumn.categorical().codes.clone();
                let mut seen: Vec<usize> = Vec::new();
                let mut masks: Vec<Vec<bool>> = Vec::new();
                for code in gcodes.iter().flatten() {
                    if !seen.contains(code) {
                        seen.push(*code);
                        masks.push(gcodes.iter().map(|c| *c == Some(*code)).collect());
                    }
                }
                if seen.len() < 2 {
                    rows.push(TwoRow {
                        lead,
                        x1: 0.0,
                        n1: 0.0,
                        x2: 0.0,
                        n2: 0.0,
                        missing: 0.0,
                        found: None,
                    });
                    continue;
                }
                let t1 = tally_filtered(group, name, &success, Some(&masks[0]))?;
                let t2 = tally_filtered(group, name, &success, Some(&masks[1]))?;
                let missing = t1.missing + t2.missing;
                let found =
                    two_proportions_z(t1.success, t1.n, t2.success, t2.n, alternative, alpha_value);
                rows.push(TwoRow {
                    lead,
                    x1: t1.success,
                    n1: t1.n,
                    x2: t2.success,
                    n2: t2.n,
                    missing,
                    found,
                });
            }
        }
        let decimals = decimals_for(
            rows.iter()
                .filter(|row| row.n1 > 0.0)
                .map(|row| row.x1 / row.n1),
        )
        .max(3);
        let [lower, upper] = limit_columns(level_value, decimals);
        let mut lead_columns = split_columns(&cx.data);
        lead_columns.push(Column::text("variable", w("Variabel", "Variable")));
        let mut tests = crate::descriptives::table(
            "tests",
            w("Uji z dua proporsi", "Two-proportion z test"),
            &lead_columns,
        )
        .column(Column::int("count1", w("Frekuensi 1", "Count 1")))
        .column(Column::int("n1", w("N1", "N1")))
        .column(Column::int("count2", w("Frekuensi 2", "Count 2")))
        .column(Column::int("n2", w("N2", "N2")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(Column::num("proportion1", w("Proporsi 1", "Proportion 1"), decimals).bounded())
        .column(Column::num("proportion2", w("Proporsi 2", "Proportion 2"), decimals).bounded())
        .column(Column::num(
            "difference",
            w("Perbedaan", "Difference"),
            decimals,
        ))
        .column(Column::num("se", w("Galat baku", "Std. error"), decimals))
        .column(Column::num("z", w("z", "z"), 3))
        .column(Column::p("p", w("p", "p")))
        .column(lower.bounded())
        .column(upper.bounded());
        let why = w(
            "proporsi gabungan harus tegas antara 0 dan 1",
            "the pooled proportion must be strictly between 0 and 1",
        );
        for row in rows {
            let TwoRow {
                lead,
                x1,
                n1,
                x2,
                n2,
                missing,
                found,
            } = row;
            let mut line = lead;
            line.push(x1.into());
            line.push(n1.into());
            line.push(x2.into());
            line.push(n2.into());
            line.push(missing.into());
            let share = |x: f64, n: f64| {
                if n > 0.0 {
                    Cell::Number(x / n)
                } else {
                    Cell::Undefined(crate::descriptives::no_values())
                }
            };
            line.push(share(x1, n1));
            line.push(share(x2, n2));
            match found {
                Some((diff, se, z, p, reach)) => {
                    line.push(diff.into());
                    line.push(se.into());
                    line.push(z.into());
                    line.push(p.into());
                    line.push((diff - reach).into());
                    line.push((diff + reach).into());
                }
                None => line.extend(vec![Cell::Undefined(why.clone()); 6]),
            }
            tests.row(line);
        }
        result.push(tests.build());
        Ok(result)
    }
}
