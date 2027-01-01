//! `general.effect_size`: standardised differences of two means and proportions of variance of a
//! one-way layout. Specification: `docs/literature/effect-size.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::comparison::{Comparison, Set, charts_option, slots, validate};
use crate::descriptives::{Unit, limit_columns, scale_decimals};
use crate::frame::{alpha, level, level_option, missing_option, w};
use crate::ttest::means::{Group, pooled_variance};
use crate::ttest::standardized::{Effect, pooled as pooled_effect};
use crate::variation::{OneWay, Proportion, one_way};

/// The most groups.
const LEVELS: usize = 100;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(EffectSize(Kind::CohensD));
    registry.register(EffectSize(Kind::HedgesG));
    registry.register(EffectSize(Kind::EtaSquared));
    registry.register(EffectSize(Kind::PartialEtaSquared));
    registry.register(EffectSize(Kind::OmegaSquared));
}

/// Cohen's d of the difference `first - second` in pooled standard deviations, with its
/// noncentral-t interval at level `alpha`.
pub fn cohess_d(first: Group, second: Group, alpha: f64) -> Effect {
    let df = first.n + second.n - 2.0;
    pooled_effect(first, second, df, alpha)
}

/// Hedges' g: Cohen's d with the exact gamma correction for the bias of the standardised
/// difference, interval scaled by the same factor.
pub fn hedges_g(first: Group, second: Group, alpha: f64) -> Effect {
    let df = first.n + second.n - 2.0;
    pooled_effect(first, second, df, alpha).corrected(df)
}

/// A proportion of variance with its population interval and the degrees of freedom behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtaEffect {
    pub value: f64,
    pub lower: f64,
    pub upper: f64,
    pub df1: f64,
    pub df2: f64,
}

fn eta_effect(table: &OneWay, alpha: f64, value: f64) -> EtaEffect {
    let size = Proportion::new(table.test(), table.n);
    let (lower, upper) = if table.df2 > 0.0 {
        size.limits(alpha)
    } else {
        (f64::NAN, f64::NAN)
    };
    EtaEffect {
        value,
        lower,
        upper,
        df1: table.df1,
        df2: table.df2,
    }
}

/// Eta squared of a one-way layout: `SSB/SST`, with its population interval from the
/// noncentral F distribution.
pub fn eta_squared(table: &OneWay, alpha: f64) -> EtaEffect {
    let value = if table.df2 > 0.0 && table.within > 0.0 && table.between + table.within > 0.0 {
        table.between / (table.between + table.within)
    } else {
        f64::NAN
    };
    eta_effect(table, alpha, value)
}

/// Partial eta squared of a one-way effect: `SSB/(SSB+SSW)`. In a one-way layout this is the
/// same number as eta squared; in factorial models the partial values differ and are reported
/// by the factorial methods.
pub fn partial_eta_squared(table: &OneWay, alpha: f64) -> EtaEffect {
    eta_squared(table, alpha)
}

/// Omega squared of a one-way layout: the bias-adjusted proportion
/// `(SSB - df1*MSE)/(SST + MSE)`, with the population interval of the proportion above.
pub fn omega_squared(table: &OneWay, alpha: f64) -> EtaEffect {
    let size = Proportion::new(table.test(), table.n);
    let value = if table.df2 > 0.0 && table.within > 0.0 && table.between + table.within > 0.0 {
        size.omega()
    } else {
        f64::NAN
    };
    eta_effect(table, alpha, value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    CohensD,
    HedgesG,
    EtaSquared,
    PartialEtaSquared,
    OmegaSquared,
}

pub(crate) struct EffectSize(Kind);

fn group_name(unit: &Unit) -> Words {
    match unit.lead.last() {
        Some(Cell::Words(name)) => name.clone(),
        _ => unit.name.clone(),
    }
}

fn contrast(a: &Words, b: &Words) -> Words {
    Words::new(
        format!("({}) - ({})", a.id, b.id),
        format!("({}) - ({})", a.en, b.en),
    )
}

/// The groups of a set as summaries.
fn groups(set: &Set) -> Vec<Group> {
    set.units
        .iter()
        .map(|unit| Group {
            n: unit.moments.n,
            mean: unit.moments.mean,
            variance: unit.moments.variance,
        })
        .collect()
}

/// The values and frequency weights of a set's groups, in group order.
fn parts(set: &Set) -> Vec<(&[f64], Option<&[f64]>)> {
    set.units
        .iter()
        .map(|unit| {
            (
                unit.values.values.as_slice(),
                unit.values.weights.as_deref(),
            )
        })
        .collect()
}

fn two_groups_reason() -> Words {
    w(
        "ukuran efek ini memerlukan tepat dua kelompok",
        "this effect size needs exactly two groups",
    )
}

fn groups_reason() -> Words {
    w(
        "diperlukan sedikitnya dua kelompok yang berisi kasus",
        "at least two groups with cases are needed",
    )
}

fn no_degrees_reason() -> Words {
    w(
        "jumlah kasus harus lebih besar daripada jumlah kelompok",
        "there must be more cases than groups",
    )
}

fn no_variation_reason() -> Words {
    w("nilainya tidak bervariasi", "the values do not vary")
}

impl EffectSize {
    fn note(&self) -> Words {
        match self.0 {
            Kind::CohensD => w(
                "Selisih rata-rata dibagi simpangan baku gabungan kedua kelompok. \
                 Selangnya memakai distribusi t takpusat dan tidak memuat nol tepat bila \
                 uji t gabungan menolak pada taraf yang sama.",
                "The difference of the means divided by the pooled standard deviation of the \
                 two groups. The interval uses the noncentral t distribution and excludes \
                 zero exactly when the pooled t test rejects at the same level.",
            ),
            Kind::HedgesG => w(
                "Seperti d de Cohen, dengan faktor koreksi gamma Hedges yang menghilangkan \
                 bias sampel kecil pada selisih terstandardisasi.",
                "Like Cohen's d, with Hedges' gamma correction factor that removes the \
                 small-sample bias of the standardised difference.",
            ),
            Kind::EtaSquared => w(
                "Bagian jumlah kuadrat total yang dijelaskan oleh perbedaan rata-rata \
                 kelompok dalam tata letak satu arah. Selang populasi memakai distribusi \
                 F takpusat.",
                "The share of the total sum of squares explained by the differences of the \
                 group means in the one-way layout. The population interval uses the \
                 noncentral F distribution.",
            ),
            Kind::PartialEtaSquared => w(
                "Jumlah kuadrat efek dibagi jumlah kuadrat efek ditambah galat. Dalam tata \
                 letak satu arah nilai ini sama dengan eta kuadrat; dalam model faktorial \
                 keduanya berbeda dan nilai parsialnya dilaporkan metode faktorial.",
                "The sum of squares of the effect divided by that sum of squares plus the \
                 error. In a one-way layout it equals eta squared; in factorial models the \
                 two differ and the factorial methods report the partial values.",
            ),
            Kind::OmegaSquared => w(
                "Proporsi varians seperti eta kuadrat, tetapi disesuaikan terhadap bias: \
                 taksirannya dapat negatif bila efeknya kecil. Selangnya adalah selang \
                 populasi yang sama dengan eta kuadrat.",
                "A proportion of variance like eta squared, adjusted for bias: the estimate \
                 can be negative for small effects. Its interval is the same population \
                 interval as eta squared's.",
            ),
        }
    }
}

impl Method for EffectSize {
    fn descriptor(&self) -> MethodDescriptor {
        let (id, title_id, title_en, desc_id, desc_en, verification, sources): (
            &str,
            &str,
            &str,
            &str,
            &str,
            VerificationLevel,
            Vec<&str>,
        ) = match self.0 {
            Kind::CohensD => (
                "general.effect_size.cohens_d",
                "d de Cohen",
                "Cohen's d",
                "Selisih rata-rata dua kelompok dibagi simpangan baku gabungannya, dengan \
                 selang kepercayaan dari distribusi t takpusat.",
                "The difference of two group means divided by their pooled standard \
                 deviation, with a confidence interval from the noncentral t distribution.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 nct inversion on the groups \
                     [1, 2, 4, 8, 16, 3] and [2, 3, 5, 9, 4]: d 0.234300, interval \
                     [-0.963653, 1.419545] on 9 degrees of freedom",
                ],
            ),
            Kind::HedgesG => (
                "general.effect_size.hedges_g",
                "g de Hedges",
                "Hedges' g",
                "Selisih rata-rata dua kelompok yang terstandardisasi, dengan koreksi \
                 gamma Hedges untuk bias sampel kecil dan selangnya.",
                "The standardised difference of two group means, with Hedges' gamma \
                 correction for small-sample bias and its interval.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 nct inversion on the groups \
                     [1, 2, 4, 8, 16, 3] and [2, 3, 5, 9, 4]: correction 0.913875, g \
                     0.214121, interval [-0.880659, 1.297287]",
                ],
            ),
            Kind::EtaSquared => (
                "general.effect_size.eta_squared",
                "Eta kuadrat",
                "Eta squared",
                "Bagian jumlah kuadrat total yang dijelaskan oleh perbedaan rata-rata \
                 kelompok dalam tata letak satu arah, dengan selang populasi.",
                "The share of the total sum of squares explained by the differences of the \
                 group means in a one-way layout, with a population interval.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 ncf inversion on the NIST \
                     four-group example: eta squared 0.645795, interval [0.213614, \
                     0.758095]; ToothGrowth by dose: 0.702864 [0.554487, 0.776615]",
                ],
            ),
            Kind::PartialEtaSquared => (
                "general.effect_size.partial_eta_squared",
                "Eta kuadrat parsial",
                "Partial eta squared",
                "Jumlah kuadrat efek dibagi jumlah kuadrat efek ditambah galat; dalam tata \
                 letak satu arah sama dengan eta kuadrat.",
                "The sum of squares of the effect divided by that sum of squares plus the \
                 error; in a one-way layout equal to eta squared.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 ncf inversion on the NIST \
                     four-group example: partial eta squared 0.645795, interval [0.213614, \
                     0.758095], coinciding with eta squared in the one-way layout",
                ],
            ),
            Kind::OmegaSquared => (
                "general.effect_size.omega_squared",
                "Omega kuadrat",
                "Omega squared",
                "Proporsi varians yang disesuaikan terhadap bias dari perbedaan rata-rata \
                 kelompok dalam tata letak satu arah, dengan selang populasi.",
                "The bias-adjusted proportion of variance of the differences of the group \
                 means in a one-way layout, with a population interval.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 ncf inversion on the NIST \
                     four-group example: omega squared 0.566833; ToothGrowth by dose: \
                     0.688847",
                ],
            ),
        };
        let mut descriptor = slots(
            MethodDescriptor::new(id, title_id, title_en)
                .with_description(desc_id, desc_en)
                .with_profiles(&PROFILES),
        )
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(verification, &sources);
        for reference in match self.0 {
            Kind::CohensD => vec![cohen_1988(), lakens_2013()],
            Kind::HedgesG => vec![hedges_1981(), lakens_2013()],
            Kind::EtaSquared => vec![cohen_1973(), steiger_2004()],
            Kind::PartialEtaSquared => vec![cohen_1973(), olejnik_algina_2003()],
            Kind::OmegaSquared => vec![olejnik_algina_2003(), okada_2013()],
        } {
            descriptor = descriptor.with_reference(reference);
        }
        descriptor
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, LEVELS)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let level = level(request);
        let alpha = alpha(level);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let decimals = comparison.sets.iter().map(|set| scale_decimals(&set.units));
        let decimals = decimals.max().unwrap_or(2);
        let [lower, upper] = limit_columns(level, 4);
        let value_name = match self.0 {
            Kind::CohensD => w("d", "d"),
            Kind::HedgesG => w("g", "g"),
            Kind::EtaSquared => w("eta kuadrat", "eta squared"),
            Kind::PartialEtaSquared => w("eta kuadrat parsial", "partial eta squared"),
            Kind::OmegaSquared => w("omega kuadrat", "omega squared"),
        };
        let value_key = match self.0 {
            Kind::CohensD => "d",
            Kind::HedgesG => "g",
            Kind::EtaSquared => "eta_squared",
            Kind::PartialEtaSquared => "partial_eta_squared",
            Kind::OmegaSquared => "omega_squared",
        };
        let standardised = matches!(self.0, Kind::CohensD | Kind::HedgesG);
        let mut table = comparison
            .table(cx, "effect", w("Ukuran efek", "Effect size"))
            .column(Column::text("contrast", w("Selisih", "Difference")))
            .column(Column::num(value_key, value_name, 4))
            .column(lower)
            .column(upper);
        if standardised {
            table = table
                .column(Column::num(
                    "sd",
                    w("Simpangan baku gabungan", "Pooled standard deviation"),
                    decimals,
                ))
                .column(Column::num("df", w("db", "df"), 2));
        } else {
            table = table
                .column(Column::num("df1", w("db 1", "df 1"), 2))
                .column(Column::num("df2", w("db 2", "df 2"), 2));
        }
        table.note(self.note());

        for set in &comparison.sets {
            cx.check_cancelled()?;
            let names: Vec<Words> = set.units.iter().map(group_name).collect();
            if standardised {
                if groups(set).len() != 2 {
                    let mut line = set.lead.clone();
                    line.push(
                        contrast(&w("kelompok 1", "group 1"), &w("kelompok 2", "group 2")).into(),
                    );
                    line.extend(vec![Cell::Undefined(two_groups_reason()); 5]);
                    table.row(line);
                    continue;
                }
                let [first, second] = [groups(set)[0], groups(set)[1]];
                let df = first.n + second.n - 2.0;
                let sd = pooled_variance(first, second).sqrt();
                let effect = if self.0 == Kind::CohensD {
                    cohess_d(first, second, alpha)
                } else {
                    hedges_g(first, second, alpha)
                };
                let tested = effect.value.is_finite()
                    && effect.lower.is_finite()
                    && effect.upper.is_finite();
                let reason = if df.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
                    no_degrees_reason()
                } else {
                    no_variation_reason()
                };
                let cell = |value: f64| {
                    if tested {
                        Cell::Number(value)
                    } else {
                        Cell::Undefined(reason.clone())
                    }
                };
                let sd_cell = if sd.is_finite() {
                    Cell::Number(sd)
                } else {
                    Cell::Undefined(reason.clone())
                };
                let df_cell = if df.is_finite()
                    && df.partial_cmp(&0.0) == Some(std::cmp::Ordering::Greater)
                {
                    Cell::Number(df)
                } else {
                    Cell::Undefined(no_degrees_reason())
                };
                let mut line = set.lead.clone();
                line.push(contrast(&names[0], &names[1]).into());
                line.extend([
                    cell(effect.value),
                    cell(effect.lower),
                    cell(effect.upper),
                    sd_cell,
                    df_cell,
                ]);
                table.row(line);
            } else {
                if set.units.len() < 2 {
                    let mut line = set.lead.clone();
                    line.push(w("pengaruh", "effect").into());
                    line.extend(vec![Cell::Undefined(groups_reason()); 5]);
                    table.row(line);
                    continue;
                }
                let table_one = one_way(&parts(set));
                let effect = match self.0 {
                    Kind::EtaSquared => eta_squared(&table_one, alpha),
                    Kind::PartialEtaSquared => partial_eta_squared(&table_one, alpha),
                    _ => omega_squared(&table_one, alpha),
                };
                let tested = effect.value.is_finite();
                let reason = if table_one.df2.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
                {
                    no_degrees_reason()
                } else {
                    no_variation_reason()
                };
                let cell = |value: f64| {
                    if tested {
                        Cell::Number(value)
                    } else {
                        Cell::Undefined(reason.clone())
                    }
                };
                let mut line = set.lead.clone();
                line.push(w("pengaruh", "effect").into());
                line.extend([
                    cell(effect.value),
                    cell(effect.lower),
                    cell(effect.upper),
                    Cell::Number(effect.df1),
                    Cell::Number(effect.df2),
                ]);
                table.row(line);
            }
        }
        comparison.tables.push(table.build());
        Ok(comparison.finish())
    }
}

fn cohen_1988() -> Reference {
    Reference::new(
        "cohen_1988",
        "Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). \
         Hillsdale, NJ: Lawrence Erlbaum.",
        "Ukuran efek d dan patokannya.",
        "The effect size d and its benchmarks.",
    )
    .verified()
}

fn lakens_2013() -> Reference {
    Reference::new(
        "lakens_2013",
        "Lakens, D. (2013). Calculating and reporting effect sizes to facilitate cumulative \
         science: A practical primer for t-tests and ANOVAs. Frontiers in Psychology, 4, 863.",
        "Rumus d, g, eta kuadrat dan selangnya.",
        "The formulas for d, g, eta squared and their intervals.",
    )
    .with_doi("10.3389/fpsyg.2013.00863")
    .verified()
}

fn hedges_1981() -> Reference {
    Reference::new(
        "hedges_1981",
        "Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and \
         related estimators. Journal of Educational Statistics, 6(2), 107-128.",
        "Faktor koreksi Hedges dan distribusi selisih terstandardisasi.",
        "Hedges' correction factor and the distribution of the standardised difference.",
    )
    .with_doi("10.2307/1164588")
    .verified()
}

fn cohen_1973() -> Reference {
    Reference::new(
        "cohen_1973",
        "Cohen, J. (1973). Eta-squared and partial eta-squared in fixed factor ANOVA designs. \
         Educational and Psychological Measurement, 33(1), 107-112.",
        "Eta kuadrat dan eta kuadrat parsial dalam rancangan faktorial tetap.",
        "Eta squared and partial eta squared in fixed-factor designs.",
    )
    .with_doi("10.1177/001316447303300111")
    .verified()
}

fn steiger_2004() -> Reference {
    Reference::new(
        "steiger_2004",
        "Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests \
         of close fit in the analysis of variance and contrast analysis. Psychological \
         Methods, 9(2), 164-182.",
        "Selang kepercayaan ukuran efek dari distribusi F takpusat.",
        "Effect-size confidence intervals from the noncentral F distribution.",
    )
    .with_doi("10.1037/1082-989X.9.2.164")
    .verified()
}

fn olejnik_algina_2003() -> Reference {
    Reference::new(
        "olejnik_algina_2003",
        "Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: \
         Measures of effect size for some common research designs. Psychological Methods, \
         8(4), 434-447.",
        "Eta kuadrat parsial dan omega kuadrat parsial.",
        "Partial eta squared and partial omega squared.",
    )
    .with_doi("10.1037/1082-989X.8.4.434")
    .verified()
}

fn okada_2013() -> Reference {
    Reference::new(
        "okada_2013",
        "Okada, K. (2013). Is omega squared less biased? A comparison of three major effect \
         size indices in one-way ANOVA. Behaviormetrika, 40(2), 129-147.",
        "Bias eta, epsilon, dan omega kuadrat.",
        "Bias of eta, epsilon and omega squared.",
    )
    .with_doi("10.2333/bhmk.40.129")
    .verified()
}
