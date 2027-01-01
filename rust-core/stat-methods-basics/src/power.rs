//! `general.power`: power and sample-size planning. These methods take no
//! variables; every input is an option (an assumed effect, a supplied sample
//! size, a target power, and the confidence level). Specification:
//! `docs/literature/power.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx};
use stat_math::distribution::{Continuous, FisherF, NoncentralF, NoncentralT, Normal, StudentT};
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::descriptives::table;
use crate::frame::{alpha, level, level_option, result_of, w};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// Cap for the required-size search.
const MAX_N: i64 = 10_000_000;

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(Power(Kind::SampleSize));
    registry.register(Power(Kind::PowerAnalysis));
    registry.register(Power(Kind::TTest));
    registry.register(Power(Kind::Anova));
    registry.register(Power(Kind::Proportions));
    registry.register(Power(Kind::Correlation));
    registry.register(Power(Kind::Regression));
    registry.register(Power(Kind::Survey));
}

/// The eight power analyses of C-208.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    SampleSize,
    PowerAnalysis,
    TTest,
    Anova,
    Proportions,
    Correlation,
    Regression,
    Survey,
}

/// One power method; the kind chooses the design, so all eight share the
/// descriptor shape and the one-row result.
#[derive(Debug, Clone, Copy)]
pub struct Power(Kind);

impl Method for Power {
    fn descriptor(&self) -> MethodDescriptor {
        let (id, title_id, title_en, desc_id, desc_en, verification): (
            &str,
            &str,
            &str,
            &str,
            &str,
            &str,
        ) = match self.0 {
            Kind::SampleSize => (
                "general.power.sample_size",
                "Ukuran sampel",
                "Sample size",
                "Ukuran sampel untuk rerata dengan pendekatan normal pada selisih dan \
                 simpangan baku yang diasumsikan.",
                "Sample size for a mean under the normal approximation, from an assumed \
                 difference and standard deviation.",
                "Independent recomputation with SciPy 1.17 (normal): d = 0.5 requires \
                 n = 32 (continuous 31.396); power at n = 30 is 0.781908.",
            ),
            Kind::PowerAnalysis => (
                "general.power.power_analysis",
                "Analisis kuasa",
                "Power analysis",
                "Kuasa dan ukuran sampel untuk rerata dengan pendekatan normal pada \
                 selisih dan simpangan baku yang diasumsikan.",
                "Power and sample size for a mean under the normal approximation, from an \
                 assumed difference and a standard deviation.",
                "Independent recomputation with SciPy 1.17 (normal): d = 0.5 requires \
                 n = 32; power at n = 30 is 0.781908, at n = 32 is 0.807430.",
            ),
            Kind::TTest => (
                "general.power.power_ttest",
                "Kuasa uji-t",
                "Power of a t test",
                "Kuasa uji-t satu sampel atau dua sampel yang sama besar menurut d de \
                 Cohen, dari distribusi t takpusat yang eksak.",
                "Power of a one-sample or equal-two-sample t test for Cohen's d, from the \
                 exact noncentral t distribution.",
                "Independent recomputation with SciPy 1.17 nct: two-sample d = 0.5 \
                 requires 64 per group (power 0.801460); one-sample requires 34.",
            ),
            Kind::Anova => (
                "general.power.power_anova",
                "Kuasa ANOVA satu arah",
                "Power of a one-way ANOVA",
                "Kuasa uji F ANOVA satu arah menurut f de Cohen dan jumlah kelompok, \
                 dari distribusi F takpusat.",
                "Power of the one-way ANOVA F test for Cohen's f and the number of \
                 groups, from the noncentral F distribution.",
                "Independent recomputation with SciPy 1.17 ncf: f = 0.25 with k = 3 \
                 requires total N = 158; power at N = 60 is 0.374431.",
            ),
            Kind::Proportions => (
                "general.power.power_proportions",
                "Kuasa dua proporsi",
                "Power for two proportions",
                "Kuasa uji dua proporsi dengan ukuran kelompok yang sama, dari \
                 pendekatan normal dengan galat baku gabungan di bawah nol.",
                "Power of the two-proportion test with equal group sizes, from the \
                 normal approximation with the pooled null standard error.",
                "Independent recomputation with SciPy 1.17 (normal): 0.5 against 0.6 \
                 requires 388 per group (continuous 387.339).",
            ),
            Kind::Correlation => (
                "general.power.power_correlation",
                "Kuasa korelasi",
                "Power of a correlation",
                "Kuasa uji korelasi menurut transformasi z Fisher dari korelasi \
                 populasi yang diasumsikan.",
                "Power of the correlation test from Fisher's z transform of an assumed \
                 population correlation.",
                "Independent recomputation with SciPy 1.17 (normal): rho = 0.3 requires \
                 n = 85 (continuous 84.928); power at n = 85 is 0.800346.",
            ),
            Kind::Regression => (
                "general.power.power_regression",
                "Kuasa regresi",
                "Power of a regression",
                "Kuasa uji F keseluruhan regresi menurut f kuadrat dan jumlah \
                 prediktor, dari distribusi F takpusat.",
                "Power of the overall regression F test for f squared and the number \
                 of predictors, from the noncentral F distribution.",
                "Independent recomputation with SciPy 1.17 ncf: f2 = 0.15 with p = 3 \
                 requires total N = 77; power at N = 50 is 0.582130.",
            ),
            Kind::Survey => (
                "general.power.sample_size_survey",
                "Ukuran sampel survei",
                "Survey sample size",
                "Ukuran sampel survei untuk proporsi dengan margin galat sasaran, \
                 koreksi populasi terbatas, efek desain, dan tingkat respons.",
                "Survey sample size for a proportion at a target margin of error, with \
                 the finite-population correction, design effect, and response rate.",
                "Independent recomputation with SciPy 1.17 (normal): p = 0.5 and margin \
                 0.05 require 385; population 10000 requires 370.",
            ),
        };
        let mut descriptor = MethodDescriptor::new(id, title_id, title_en)
            .with_description(desc_id, desc_en)
            .with_profiles(&PROFILES)
            .with_verification(VerificationLevel::ReferenceImpl, &[verification]);
        for option in options(self.0) {
            descriptor = descriptor.with_option(option);
        }
        for reference in references(self.0) {
            descriptor = descriptor.with_reference(reference);
        }
        descriptor
    }

    fn run(
        &self,
        _cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        result.push(power_table(self.0, request).build());
        Ok(result)
    }
}

fn options(kind: Kind) -> Vec<OptionSpec> {
    match kind {
        Kind::SampleSize | Kind::PowerAnalysis => vec![
            level_option(),
            target_option(),
            size_option(30),
            OptionSpec::float("difference", "Selisih rerata", "Mean difference", 0.5),
            OptionSpec::float("sd", "Simpangan baku", "Std. deviation", 1.0)
                .with_range(Some(0.0001), Some(1.0e12)),
        ],
        Kind::TTest => vec![
            level_option(),
            target_option(),
            size_option(30),
            OptionSpec::float("effect_d", "Ukuran efek d", "Effect size d", 0.5),
            OptionSpec::choice(
                "design",
                "Desain",
                "Design",
                &["one_sample", "two_samples"],
                "one_sample",
            ),
        ],
        Kind::Anova => vec![
            level_option(),
            target_option(),
            size_option(60),
            OptionSpec::float("effect_f", "Ukuran efek f", "Effect size f", 0.25)
                .with_range(Some(0.0), Some(100.0)),
            OptionSpec::integer("groups", "Kelompok", "Groups", 3)
                .with_range(Some(2.0), Some(10000.0)),
        ],
        Kind::Proportions => vec![
            level_option(),
            target_option(),
            size_option(64),
            OptionSpec::float("proportion_1", "Proporsi 1", "Proportion 1", 0.5)
                .with_range(Some(0.0001), Some(0.9999)),
            OptionSpec::float("proportion_2", "Proporsi 2", "Proportion 2", 0.6)
                .with_range(Some(0.0001), Some(0.9999)),
        ],
        Kind::Correlation => vec![
            level_option(),
            target_option(),
            size_option(30),
            OptionSpec::float("correlation", "Korelasi", "Correlation", 0.3)
                .with_range(Some(-0.9999), Some(0.9999)),
        ],
        Kind::Regression => vec![
            level_option(),
            target_option(),
            size_option(50),
            OptionSpec::float(
                "effect_f2",
                "Ukuran efek f kuadrat",
                "Effect size f squared",
                0.15,
            )
            .with_range(Some(0.0), Some(1000.0)),
            OptionSpec::integer("predictors", "Prediktor", "Predictors", 3)
                .with_range(Some(1.0), Some(10000.0)),
        ],
        Kind::Survey => vec![
            level_option(),
            OptionSpec::float(
                "proportion",
                "Proporsi antisipasi",
                "Anticipated proportion",
                0.5,
            )
            .with_range(Some(0.0001), Some(0.9999)),
            OptionSpec::float("margin", "Margin galat", "Margin of error", 0.05)
                .with_range(Some(0.0001), Some(0.5)),
            OptionSpec::integer("population", "Populasi", "Population", 0)
                .with_range(Some(0.0), Some(2.0e9)),
            OptionSpec::float("design_effect", "Efek desain", "Design effect", 1.0)
                .with_range(Some(0.01), Some(100.0)),
            OptionSpec::float("response_rate", "Tingkat respons", "Response rate", 1.0)
                .with_range(Some(0.01), Some(1.0)),
        ],
    }
}

fn target_option() -> OptionSpec {
    OptionSpec::float("target_power", "Kuasa sasaran", "Target power", 0.8)
        .with_range(Some(0.01), Some(0.999))
}

fn size_option(default: i64) -> OptionSpec {
    OptionSpec::integer("sample_size", "Ukuran sampel", "Sample size", default)
        .with_range(Some(1.0), Some(10_000_000.0))
}

fn references(kind: Kind) -> Vec<Reference> {
    let faul_2007 = || {
        Reference::new(
            "faul_2007",
            "Faul, F., Erdfelder, E., Lang, A.-G., & Buchner, A. (2007). G*Power 3: A flexible \
             statistical power analysis program for the social, behavioral, and biomedical \
             sciences. Behavior Research Methods, 39(2), 175-191.",
            "Kuasa eksak t takpusat dan F takpusat.",
            "Exact noncentral t and F power.",
        )
        .with_doi("10.3758/BF03193146")
        .verified()
    };
    let faul_2009 = || {
        Reference::new(
            "faul_2009",
            "Faul, F., Erdfelder, E., Buchner, A., & Lang, A.-G. (2009). Statistical power \
             analyses using G*Power 3.1: Tests for correlation and regression analyses. \
             Behavior Research Methods, 41(4), 1149-1160.",
            "Kuasa korelasi dan regresi.",
            "Correlation and regression power.",
        )
        .with_doi("10.3758/BRM.41.4.1149")
        .verified()
    };
    let lakens_2022 = || {
        Reference::new(
            "lakens_2022",
            "Lakens, D., Scheel, A. M., & Isager, P. M. (2022). Sample size justification. \
             Collabra: Psychology, 8(1), 33267.",
            "Justifikasi ukuran sampel a priori.",
            "Justifying a sample size a priori.",
        )
        .with_doi("10.1525/COLLABRA.33267")
        .verified()
    };
    let cohen = || {
        Reference::new(
            "cohen_1988",
            "Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). \
             Hillsdale, NJ: Lawrence Erlbaum.",
            "Ukuran efek d, f, dan f kuadrat serta tabel ukuran sampel.",
            "The effect sizes d, f, and f squared and sample-size tables.",
        )
        .verified()
    };
    match kind {
        Kind::SampleSize | Kind::PowerAnalysis | Kind::TTest | Kind::Anova => {
            vec![cohen(), faul_2007()]
        }
        Kind::Proportions => vec![cohen(), faul_2007()],
        Kind::Correlation | Kind::Regression => vec![cohen(), faul_2009()],
        Kind::Survey => vec![lakens_2022()],
    }
}

fn zero_effect_reason() -> Words {
    w(
        "efek nol mempunyai kuasa sama dengan taraf pada setiap ukuran",
        "a zero effect has power equal to the level at every size",
    )
}

fn cap_reason() -> Words {
    w(
        "ukuran yang diperlukan melebihi batas pencarian",
        "the required size exceeds the search cap",
    )
}

fn too_small_reason() -> Words {
    w(
        "ukuran terpasok terlalu kecil untuk derajat bebasnya",
        "the supplied size is too small for its degrees of freedom",
    )
}

/// The smallest size at or above `lo` whose power reaches `target`, by bracket
/// doubling and bisection; `MAX_N + 1` when no size up to the cap reaches it.
fn required_size(power: &dyn Fn(i64) -> f64, target: f64, lo: i64) -> i64 {
    let start = lo.max(1);
    if power(start) >= target {
        return start;
    }
    let mut hi = start.saturating_mul(2).max(start + 1);
    while hi <= MAX_N && power(hi) < target {
        hi = hi.saturating_mul(2);
    }
    if hi > MAX_N {
        return MAX_N + 1;
    }
    let mut low = start;
    let mut high = hi;
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if power(mid) >= target {
            high = mid;
        } else {
            low = mid;
        }
    }
    high
}

fn required_cell(required: i64, nonzero: bool) -> Cell {
    if !nonzero {
        return Cell::Undefined(zero_effect_reason());
    }
    if required > MAX_N {
        Cell::Undefined(cap_reason())
    } else {
        Cell::Number(required as f64)
    }
}

fn is_zero(x: f64) -> bool {
    x.partial_cmp(&0.0) == Some(std::cmp::Ordering::Equal)
}

fn target_power(request: &MethodRequest) -> f64 {
    request.option_f64("target_power").unwrap_or(0.8)
}

fn supplied_size(request: &MethodRequest, default: i64) -> i64 {
    request.option_i64("sample_size").unwrap_or(default).max(1)
}

fn z_critical(alpha: f64) -> f64 {
    Normal::standard().upper_quantile(alpha / 2.0)
}

/// Two-tail normal power for a standardised shift `mu` (already scaled by the
/// square root of the size).
fn z_power(mu: f64, za: f64) -> f64 {
    let normal = Normal::standard();
    normal.sf(za - mu) + normal.cdf(-za - mu)
}

fn power_table(kind: Kind, request: &MethodRequest) -> TableBuilder {
    match kind {
        Kind::SampleSize | Kind::PowerAnalysis => z_mean(request),
        Kind::TTest => t_test(request),
        Kind::Anova => anova(request),
        Kind::Proportions => proportions(request),
        Kind::Correlation => correlation(request),
        Kind::Regression => regression(request),
        Kind::Survey => survey(request),
    }
}

fn z_mean(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let za = z_critical(a);
    let target = target_power(request);
    let n = supplied_size(request, 30);
    let diff = request.option_f64("difference").unwrap_or(0.5);
    let sd = request.option_f64("sd").unwrap_or(1.0);
    let bad_sd = w(
        "simpangan baku harus positif",
        "the standard deviation must be positive",
    );
    let sd_ok = sd.partial_cmp(&0.0) == Some(std::cmp::Ordering::Greater) && sd.is_finite();
    let d = if sd_ok { diff / sd } else { f64::NAN };
    let absd = libm::fabs(d);
    let power = |size: i64| z_power(absd * libm::sqrt(size as f64), za);
    let nonzero = d.is_finite() && !is_zero(d);
    let mut builder = table(
        "power",
        w("Kuasa", "Power"),
        &[
            Column::num("d", w("d", "d"), 4),
            Column::num("sd", w("Simpangan baku", "Std. deviation"), 4),
            Column::int("n", w("N terpasok", "Supplied N")),
        ],
    )
    .column(Column::p(
        "power_n",
        w("Kuasa pada N terpasok", "Power at supplied N"),
    ))
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "critical",
        w("Nilai kritis", "Critical value"),
        4,
    ))
    .column(Column::num(
        "noncentrality",
        w("Noncentralitas", "Noncentrality"),
        4,
    ));
    builder.note(w(
        "Pendekatan normal: kuasa rerata satu sampel dari selisih terstandardisasi d.",
        "Normal approximation: one-sample mean power from the standardised difference d.",
    ));
    let achieved = if sd_ok {
        Cell::Number(power(n))
    } else {
        Cell::Undefined(bad_sd.clone())
    };
    let required = if sd_ok {
        required_cell(required_size(&power, target, 1), nonzero)
    } else {
        Cell::Undefined(bad_sd.clone())
    };
    builder.row(vec![
        Cell::or(d, &zero_effect_reason()),
        Cell::or(sd, &bad_sd),
        Cell::Number(n as f64),
        achieved,
        required,
        Cell::Number(za),
        Cell::or(absd * libm::sqrt(n as f64), &zero_effect_reason()),
    ]);
    builder
}

fn t_test(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let target = target_power(request);
    let n = supplied_size(request, 30);
    let d = request.option_f64("effect_d").unwrap_or(0.5);
    let two = request.option_str("design") == Some("two_samples");
    let absd = libm::fabs(d);
    let df_of = |size: i64| -> f64 {
        if two {
            2.0 * size as f64 - 2.0
        } else {
            size as f64 - 1.0
        }
    };
    let delta_of = |size: i64| -> f64 {
        if two {
            absd * libm::sqrt(size as f64 / 2.0)
        } else {
            absd * libm::sqrt(size as f64)
        }
    };
    let power = |size: i64| -> f64 {
        let df = df_of(size);
        if df.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
            return 0.0;
        }
        let crit = StudentT::new(df).map_or(f64::NAN, |dist| dist.upper_quantile(a / 2.0));
        match NoncentralT::new(df, delta_of(size)) {
            Ok(dist) => dist.sf(crit) + dist.cdf(-crit),
            Err(_) => f64::NAN,
        }
    };
    let df_now = df_of(n);
    let crit_now = if df_now.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        f64::NAN
    } else {
        StudentT::new(df_now).map_or(f64::NAN, |dist| dist.upper_quantile(a / 2.0))
    };
    let lo = 2;
    let nonzero = d.is_finite() && !is_zero(d);
    let mut builder = table(
        "power",
        w("Kuasa uji-t", "t-test power"),
        &[
            Column::num("d", w("d", "d"), 4),
            Column::text("design", w("Desain", "Design")),
            Column::int(
                "n",
                if two {
                    w("N per kelompok", "N per group")
                } else {
                    w("N terpasok", "Supplied N")
                },
            ),
        ],
    )
    .column(Column::p(
        "power_n",
        w("Kuasa pada N terpasok", "Power at supplied N"),
    ))
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "critical",
        w("Nilai kritis", "Critical value"),
        4,
    ))
    .column(Column::num(
        "noncentrality",
        w("Noncentralitas", "Noncentrality"),
        4,
    ))
    .column(Column::num("df", w("db", "df"), 2));
    builder.note(w(
        "Eksak dari distribusi t takpusat; N adalah per kelompok pada desain dua sampel.",
        "Exact from the noncentral t distribution; N is per group in the two-sample design.",
    ));
    let achieved = if df_now.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        Cell::Undefined(too_small_reason())
    } else {
        Cell::Number(power(n))
    };
    let required = required_cell(required_size(&power, target, lo), nonzero);
    let design_name = if two {
        w("Dua sampel", "Two samples")
    } else {
        w("Satu sampel", "One sample")
    };
    builder.row(vec![
        Cell::Number(d),
        design_name.into(),
        Cell::Number(n as f64),
        achieved,
        required,
        Cell::or(crit_now, &too_small_reason()),
        Cell::Number(delta_of(n)),
        Cell::or(df_now, &too_small_reason()),
    ]);
    builder
}

fn anova(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let target = target_power(request);
    let n = supplied_size(request, 60);
    let f = request.option_f64("effect_f").unwrap_or(0.25);
    let groups = request.option_i64("groups").unwrap_or(3).max(2);
    let k = groups as f64;
    let df1 = k - 1.0;
    let power = |size: i64| -> f64 {
        let df2 = size as f64 - k;
        if df2.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
            return 0.0;
        }
        let crit = FisherF::new(df1, df2).map_or(f64::NAN, |dist| dist.upper_quantile(a / 2.0));
        match NoncentralF::new(df1, df2, size as f64 * f * f) {
            Ok(dist) => dist.sf(crit),
            Err(_) => f64::NAN,
        }
    };
    let df2_now = n as f64 - k;
    let crit_now = if df2_now.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        f64::NAN
    } else {
        FisherF::new(df1, df2_now).map_or(f64::NAN, |dist| dist.upper_quantile(a / 2.0))
    };
    let nonzero = f.is_finite() && !is_zero(f);
    let mut builder = table(
        "power",
        w("Kuasa ANOVA", "ANOVA power"),
        &[
            Column::num("f", w("f", "f"), 4),
            Column::int("groups", w("Kelompok", "Groups")),
            Column::int("n", w("N total terpasok", "Supplied total N")),
        ],
    )
    .column(Column::p(
        "power_n",
        w("Kuasa pada N terpasok", "Power at supplied N"),
    ))
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "critical",
        w("Nilai kritis", "Critical value"),
        4,
    ))
    .column(Column::num(
        "noncentrality",
        w("Noncentralitas", "Noncentrality"),
        4,
    ))
    .column(Column::num("df1", w("db 1", "df 1"), 2))
    .column(Column::num("df2", w("db 2", "df 2"), 2));
    builder.note(w(
        "Eksak dari distribusi F takpusat dengan noncentralitas N f kuadrat; N adalah \
         ukuran total.",
        "Exact from the noncentral F distribution with noncentrality N f squared; N is \
         the total size.",
    ));
    let achieved = if df2_now.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        Cell::Undefined(too_small_reason())
    } else {
        Cell::Number(power(n))
    };
    let required = required_cell(required_size(&power, target, groups + 1), nonzero);
    builder.row(vec![
        Cell::Number(f),
        Cell::Number(groups as f64),
        Cell::Number(n as f64),
        achieved,
        required,
        Cell::or(crit_now, &too_small_reason()),
        Cell::Number(n as f64 * f * f),
        Cell::Number(df1),
        Cell::or(df2_now, &too_small_reason()),
    ]);
    builder
}

fn proportions(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let za = z_critical(a);
    let target = target_power(request);
    let n = supplied_size(request, 64);
    let p1 = request.option_f64("proportion_1").unwrap_or(0.5);
    let p2 = request.option_f64("proportion_2").unwrap_or(0.6);
    let delta = libm::fabs(p2 - p1);
    let pbar = (p1 + p2) / 2.0;
    let var1 = p1 * (1.0 - p1);
    let var2 = p2 * (1.0 - p2);
    let power = |size: i64| -> f64 {
        let s = size as f64;
        let se0 = libm::sqrt(2.0 * pbar * (1.0 - pbar) / s);
        let se1 = libm::sqrt((var1 + var2) / s);
        let normal = Normal::standard();
        normal.cdf((delta - za * se0) / se1) + normal.sf((delta + za * se0) / se1)
    };
    let nonzero = delta.is_finite() && !is_zero(delta);
    let se1_now = libm::sqrt((var1 + var2) / n as f64);
    let mut builder = table(
        "power",
        w("Kuasa proporsi", "Proportion power"),
        &[
            Column::num("p1", w("p1", "p1"), 4).bounded(),
            Column::num("p2", w("p2", "p2"), 4).bounded(),
            Column::int("n", w("N per kelompok", "N per group")),
        ],
    )
    .column(Column::p(
        "power_n",
        w("Kuasa pada N terpasok", "Power at supplied N"),
    ))
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "critical",
        w("Nilai kritis", "Critical value"),
        4,
    ))
    .column(Column::num(
        "noncentrality",
        w("Noncentralitas", "Noncentrality"),
        4,
    ));
    builder.note(w(
        "Pendekatan normal dengan galat baku gabungan di bawah hipotesis nol; \
         noncentralitas adalah selisih dibagi galat baku alternatifnya.",
        "Normal approximation with the pooled standard error under the null; the \
         noncentrality is the difference over its alternative standard error.",
    ));
    let required = required_cell(required_size(&power, target, 1), nonzero);
    builder.row(vec![
        Cell::Number(p1),
        Cell::Number(p2),
        Cell::Number(n as f64),
        Cell::Number(power(n)),
        required,
        Cell::Number(za),
        Cell::Number(delta / se1_now),
    ]);
    builder
}

fn correlation(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let za = z_critical(a);
    let target = target_power(request);
    let n = supplied_size(request, 30);
    let rho = request.option_f64("correlation").unwrap_or(0.3);
    let zeta = libm::atanh(rho);
    let absz = libm::fabs(zeta);
    let power = |size: i64| -> f64 {
        if size < 4 {
            return 0.0;
        }
        z_power(absz * libm::sqrt((size - 3) as f64), za)
    };
    let nz1 = (n - 3) as f64;
    let mu_now = if nz1.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        f64::NAN
    } else {
        absz * libm::sqrt(nz1)
    };
    let nonzero = rho.is_finite() && !is_zero(rho);
    let mut builder = table(
        "power",
        w("Kuasa korelasi", "Correlation power"),
        &[
            Column::num("rho", w("rho", "rho"), 4).bounded(),
            Column::num("zeta", w("zeta", "zeta"), 4),
            Column::int("n", w("N terpasok", "Supplied N")),
        ],
    )
    .column(Column::p(
        "power_n",
        w("Kuasa pada N terpasok", "Power at supplied N"),
    ))
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "critical",
        w("Nilai kritis", "Critical value"),
        4,
    ))
    .column(Column::num(
        "noncentrality",
        w("Noncentralitas", "Noncentrality"),
        4,
    ));
    builder.note(w(
        "Transformasi z Fisher: kuasa normal dengan noncentralitas |atanh(rho)| \
         kali akar(n-3).",
        "Fisher's z transform: normal power with noncentrality |atanh(rho)| times \
         sqrt(n-3).",
    ));
    let achieved = if nz1.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        Cell::Undefined(too_small_reason())
    } else {
        Cell::Number(power(n))
    };
    let required = required_cell(required_size(&power, target, 4), nonzero);
    builder.row(vec![
        Cell::Number(rho),
        Cell::Number(zeta),
        Cell::Number(n as f64),
        achieved,
        required,
        Cell::Number(za),
        Cell::or(mu_now, &too_small_reason()),
    ]);
    builder
}

fn regression(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let target = target_power(request);
    let n = supplied_size(request, 50);
    let f2 = request.option_f64("effect_f2").unwrap_or(0.15);
    let predictors = request.option_i64("predictors").unwrap_or(3).max(1);
    let df1 = predictors as f64;
    let power = |size: i64| -> f64 {
        let df2 = size as f64 - df1 - 1.0;
        if df2.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
            return 0.0;
        }
        let crit = FisherF::new(df1, df2).map_or(f64::NAN, |dist| dist.upper_quantile(a / 2.0));
        match NoncentralF::new(df1, df2, size as f64 * f2) {
            Ok(dist) => dist.sf(crit),
            Err(_) => f64::NAN,
        }
    };
    let df2_now = n as f64 - df1 - 1.0;
    let crit_now = if df2_now.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        f64::NAN
    } else {
        FisherF::new(df1, df2_now).map_or(f64::NAN, |dist| dist.upper_quantile(a / 2.0))
    };
    let nonzero = f2.is_finite() && !is_zero(f2);
    let mut builder = table(
        "power",
        w("Kuasa regresi", "Regression power"),
        &[
            Column::num("f2", w("f kuadrat", "f squared"), 4),
            Column::int("predictors", w("Prediktor", "Predictors")),
            Column::int("n", w("N total terpasok", "Supplied total N")),
        ],
    )
    .column(Column::p(
        "power_n",
        w("Kuasa pada N terpasok", "Power at supplied N"),
    ))
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "critical",
        w("Nilai kritis", "Critical value"),
        4,
    ))
    .column(Column::num(
        "noncentrality",
        w("Noncentralitas", "Noncentrality"),
        4,
    ))
    .column(Column::num("df1", w("db 1", "df 1"), 2))
    .column(Column::num("df2", w("db 2", "df 2"), 2));
    builder.note(w(
        "Eksak dari distribusi F takpusat dengan noncentralitas N kali f kuadrat; \
         N adalah ukuran total.",
        "Exact from the noncentral F distribution with noncentrality N times f squared; \
         N is the total size.",
    ));
    let achieved = if df2_now.partial_cmp(&1.0) == Some(std::cmp::Ordering::Less) {
        Cell::Undefined(too_small_reason())
    } else {
        Cell::Number(power(n))
    };
    let required = required_cell(required_size(&power, target, predictors + 2), nonzero);
    builder.row(vec![
        Cell::Number(f2),
        Cell::Number(predictors as f64),
        Cell::Number(n as f64),
        achieved,
        required,
        Cell::or(crit_now, &too_small_reason()),
        Cell::Number(n as f64 * f2),
        Cell::Number(df1),
        Cell::or(df2_now, &too_small_reason()),
    ]);
    builder
}

fn survey(request: &MethodRequest) -> TableBuilder {
    let a = alpha(level(request));
    let za = z_critical(a);
    let p = request.option_f64("proportion").unwrap_or(0.5);
    let margin = request.option_f64("margin").unwrap_or(0.05);
    let population = request.option_i64("population").unwrap_or(0).max(0);
    let deff = request.option_f64("design_effect").unwrap_or(1.0);
    let rr = request.option_f64("response_rate").unwrap_or(1.0);
    let base = za * za * p * (1.0 - p) / (margin * margin);
    let respondents = if population > 0 {
        let pop = population as f64;
        base * pop / (base + pop - 1.0)
    } else {
        base
    };
    let required = libm::ceil(respondents * deff / rr);
    let effective = required * rr / deff;
    let fpc = if population > 0 {
        let pop = population as f64;
        libm::fmax((pop - effective) / (pop - 1.0), 0.0)
    } else {
        1.0
    };
    let achieved_margin = za * libm::sqrt(p * (1.0 - p) * fpc / effective);
    let mut builder = table(
        "power",
        w("Ukuran survei", "Survey size"),
        &[
            Column::num("proportion", w("Proporsi", "Proportion"), 4).bounded(),
            Column::int("population", w("Populasi", "Population")),
            Column::num("margin", w("Margin sasaran", "Target margin"), 4),
        ],
    )
    .column(Column::int("n_required", w("N diperlukan", "Required N")))
    .column(Column::num(
        "margin_n",
        w("Margin pada N diperlukan", "Margin at required N"),
        4,
    ))
    .column(Column::num("z", w("z", "z"), 4));
    builder.note(w(
        "Populasi 0 berarti takhingga; ukuran responden memakai koreksi populasi \
         terbatas lalu dikalikan efek desain dan dibagi tingkat respons.",
        "Population 0 means infinite; the respondent size applies the finite-population \
         correction, then the design effect and the response rate.",
    ));
    builder.row(vec![
        Cell::Number(p),
        Cell::Number(population as f64),
        Cell::Number(margin),
        Cell::Number(required),
        Cell::Number(achieved_margin),
        Cell::Number(za),
    ]);
    builder
}
