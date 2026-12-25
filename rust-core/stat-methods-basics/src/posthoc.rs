//! `general.posthoc`: all pairwise comparisons of the means of independent groups.
//! Specification: `docs/literature/posthoc.md`.

use stat_contract::{
    ChartKind, EngineError, MethodDescriptor, MethodRequest, MethodResult, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, StudentT, StudentizedRange};
use stat_report::{Cell, ChartBuilder, Column, Positions, Trace, Words, decimals_for};

use crate::anova::no_error;
use crate::comparison::{Comparison, Set, charts_option, slots, validate};
use crate::descriptives::{Unit, limit_columns, scale_decimals};
use crate::frame::{alpha, level, level_option, missing_option, w};
use crate::ttest::means::Group;
use crate::variation::one_way;

/// The most groups.
const LEVELS: usize = 100;

/// The most pairs in one set with a chart of the differences.
const CHART_PAIRS: usize = 12;

/// The most sets with charts.
const CHART_SETS: usize = 12;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(Posthoc(Kind::Tukey));
    registry.register(Posthoc(Kind::Bonferroni));
    registry.register(Posthoc(Kind::GamesHowell));
}

/// One pair of groups: the difference `first - second` before any adjustment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    pub first: usize,
    pub second: usize,
    /// `mean[first] - mean[second]`.
    pub difference: f64,
    /// Standard error of the difference.
    pub se: f64,
    /// The studentized range `q` for Tukey and Games-Howell, the t statistic for Bonferroni.
    pub statistic: f64,
    pub df: f64,
    /// The p-value after the adjustment of the procedure; both tails come from `df`.
    pub p: f64,
    pub lower: f64,
    pub upper: f64,
}

fn blank(groups: &[Group], first: usize, second: usize) -> Pair {
    Pair {
        first,
        second,
        difference: groups[first].mean - groups[second].mean,
        se: f64::NAN,
        statistic: f64::NAN,
        df: f64::NAN,
        p: f64::NAN,
        lower: f64::NAN,
        upper: f64::NAN,
    }
}

/// All pairs with the Tukey-Kramer procedure: the pooled error `mse` on `df` degrees of freedom
/// and a familywise level of `alpha`. Exact for equal sizes, conservative otherwise.
pub fn tukey(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    pooled_pairs(groups, mse, df, alpha, true)
}

/// All pairs with Bonferroni's adjustment on the pooled error `mse` with `df` degrees of
/// freedom: each p-value is multiplied by the number of pairs and capped at 1.
pub fn bonferroni(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    pooled_pairs(groups, mse, df, alpha, false)
}

fn pooled_pairs(groups: &[Group], mse: f64, df: f64, alpha: f64, range: bool) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let count = (k * (k - 1) / 2) as f64;
    let law = StudentizedRange::new(k as u32, df)
        .ok()
        .filter(|_| mse > 0.0);
    let t_law = StudentT::new(df).ok().filter(|_| mse > 0.0);
    let crit = if range {
        law.as_ref().map(|law| law.upper_quantile(alpha))
    } else {
        t_law
            .as_ref()
            .map(|law| law.upper_quantile(alpha / (2.0 * count)))
    };
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    for first in 0..k {
        for second in first + 1..k {
            let (a, b) = (&groups[first], &groups[second]);
            let mut pair = blank(groups, first, second);
            if a.n > 0.0 && b.n > 0.0 && mse >= 0.0 {
                let inv = 1.0 / a.n + 1.0 / b.n;
                pair.se = (mse * inv).sqrt();
            }
            if let (Some(crit), Some(se)) = (crit, (pair.se > 0.0).then_some(pair.se)) {
                pair.df = df;
                if range {
                    let q = pair.difference.abs() / (se / std::f64::consts::SQRT_2);
                    pair.statistic = q;
                    pair.p = law.as_ref().map_or(f64::NAN, |law| law.sf(q));
                    let half = crit * se / std::f64::consts::SQRT_2;
                    pair.lower = pair.difference - half;
                    pair.upper = pair.difference + half;
                } else {
                    let t = pair.difference / se;
                    pair.statistic = t;
                    let raw = t_law.as_ref().map_or(f64::NAN, |law| 2.0 * law.sf(t.abs()));
                    pair.p = (count * raw).min(1.0);
                    let half = crit * se;
                    pair.lower = pair.difference - half;
                    pair.upper = pair.difference + half;
                }
            }
            pairs.push(pair);
        }
    }
    pairs
}

/// All pairs with the Games-Howell procedure: each pair has its own variances and Welch
/// degrees of freedom, judged against the studentized range of all `k` groups. A pair is left
/// undefined when a group has at most one case or no variation.
pub fn games_howell(groups: &[Group], alpha: f64) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    for first in 0..k {
        for second in first + 1..k {
            let (a, b) = (&groups[first], &groups[second]);
            let mut pair = blank(groups, first, second);
            let usable = a.n > 1.0 && b.n > 1.0 && a.variance > 0.0 && b.variance > 0.0;
            if a.n > 0.0 && b.n > 0.0 && a.variance >= 0.0 && b.variance >= 0.0 {
                pair.se = (a.variance / a.n + b.variance / b.n).sqrt();
            }
            if usable {
                let (va, vb) = (a.variance / a.n, b.variance / b.n);
                let total = va + vb;
                // In shares of the sum, so that no square leaves the range of numbers.
                let (sa, sb) = (va / total, vb / total);
                pair.df = 1.0 / (sa * sa / (a.n - 1.0) + sb * sb / (b.n - 1.0));
                if let Ok(law) = StudentizedRange::new(k as u32, pair.df) {
                    let q = pair.difference.abs() / (pair.se / std::f64::consts::SQRT_2);
                    pair.statistic = q;
                    pair.p = law.sf(q);
                    let half = law.upper_quantile(alpha) * pair.se / std::f64::consts::SQRT_2;
                    pair.lower = pair.difference - half;
                    pair.upper = pair.difference + half;
                }
            }
            pairs.push(pair);
        }
    }
    pairs
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Tukey,
    Bonferroni,
    GamesHowell,
}

pub(crate) struct Posthoc(Kind);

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

/// The groups of a set as summaries, and the pooled mean square of the one-way model.
fn analyse(set: &Set) -> (Vec<Group>, f64, f64) {
    let groups: Vec<Group> = set
        .units
        .iter()
        .map(|unit| Group {
            n: unit.moments.n,
            mean: unit.moments.mean,
            variance: unit.moments.variance,
        })
        .collect();
    let parts: Vec<(&[f64], Option<&[f64]>)> = set
        .units
        .iter()
        .map(|unit| {
            (
                unit.values.values.as_slice(),
                unit.values.weights.as_deref(),
            )
        })
        .collect();
    let table = one_way(&parts);
    let mse = if table.df2 > 0.0 {
        table.within / table.df2
    } else {
        f64::NAN
    };
    (groups, mse, table.df2)
}

fn pooled_reason(mse: f64, df: f64) -> Words {
    if df <= 0.0 {
        w(
            "jumlah kasus harus lebih besar daripada jumlah kelompok",
            "there must be more cases than groups",
        )
    } else if mse <= 0.0 || mse.is_nan() {
        no_error()
    } else {
        w("", "")
    }
}

fn games_reason(a: &Group, b: &Group) -> Words {
    if a.n <= 1.0 || b.n <= 1.0 {
        w(
            "setiap kelompok harus memiliki sedikitnya dua kasus",
            "each group needs at least two cases",
        )
    } else {
        w(
            "nilainya tidak bervariasi di dalam salah satu kelompok",
            "the values do not vary within one of the groups",
        )
    }
}

impl Posthoc {
    fn pairs(&self, groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
        match self.0 {
            Kind::Tukey => tukey(groups, mse, df, alpha),
            Kind::Bonferroni => bonferroni(groups, mse, df, alpha),
            Kind::GamesHowell => games_howell(groups, alpha),
        }
    }

    fn note(&self) -> Words {
        match self.0 {
            Kind::Tukey => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Dengan ukuran kelompok yang tidak sama, prosedur Tukey-Kramer bersifat konservatif.",
                "Uses the pooled error of all groups, so it assumes equal variances. With unequal \
                 group sizes the Tukey-Kramer procedure is conservative.",
            ),
            Kind::Bonferroni => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Setiap nilai-p dikalikan banyaknya pasangan dalam himpunannya dan dibatasi 1.",
                "Uses the pooled error of all groups, so it assumes equal variances. Each p-value \
                 is multiplied by the number of pairs in its set and capped at 1.",
            ),
            Kind::GamesHowell => w(
                "Setiap pasangan memakai varians kedua kelompoknya sendiri dan derajat bebas \
                 Welch. Dengan kelompok yang sangat kecil, prosedur ini cenderung liberal.",
                "Each pair uses the variances of its own two groups and Welch degrees of freedom. \
                 With very small groups this procedure tends to be liberal.",
            ),
        }
    }

    fn statistic_name(&self) -> Words {
        match self.0 {
            Kind::Bonferroni => w("t", "t"),
            _ => w("q", "q"),
        }
    }
}

impl Method for Posthoc {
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
            Kind::Tukey => (
                "general.posthoc.tukey",
                "Uji Tukey",
                "Tukey's test",
                "Membandingkan semua pasangan rata-rata kelompok secara simultan dengan distribusi \
                 jangkuan pelajar dan memberi interval kepercayaan serentak; untuk ukuran kelompok \
                 yang tidak sama dipakai bentuk Tukey-Kramer.",
                "Compares all pairs of group means simultaneously with the studentized range \
                 distribution and gives simultaneous confidence intervals; the Tukey-Kramer form \
                 is used for unequal group sizes.",
                VerificationLevel::Published,
                vec![
                    "NIST e-Handbook 7.4.7.1: simultaneous intervals for the four-group example",
                    "Stata manual, pwcompare: Tukey adjusted p-values and intervals for fertilizer data",
                ],
            ),
            Kind::Bonferroni => (
                "general.posthoc.bonferroni",
                "Uji Bonferroni",
                "Bonferroni's test",
                "Membandingkan semua pasangan rata-rata kelompok dengan galat gabungan model satu \
                 arah, mengalikan nilai-p setiap pasangan dengan banyaknya pasangan.",
                "Compares all pairs of group means with the pooled error of the one-way model, \
                 multiplying each p-value by the number of pairs.",
                VerificationLevel::Published,
                vec![
                    "Printed SPSS Bonferroni output (Purdue course handout): adjusted significances \
                     and intervals, from the printed differences and within-group mean square",
                ],
            ),
            Kind::GamesHowell => (
                "general.posthoc.games_howell",
                "Uji Games-Howell",
                "Games-Howell test",
                "Membandingkan semua pasangan rata-rata kelompok tanpa menganggap varians sama, \
                 dengan derajat bebas Welch untuk setiap pasangan.",
                "Compares all pairs of group means without assuming equal variances, with Welch \
                 degrees of freedom for each pair.",
                VerificationLevel::Published,
                vec![
                    "rstatix manual, games_howell_test: ToothGrowth results by dose and within \
                     supplement (printed to three significant figures)",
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
            Kind::Tukey => vec![kramer(), hayter()],
            Kind::Bonferroni => vec![dunn()],
            Kind::GamesHowell => vec![games_howell_ref(), sauder()],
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

        let mut analysed = Vec::new();
        for set in &comparison.sets {
            let (groups, mse, df) = analyse(set);
            let pairs = self.pairs(&groups, mse, df, alpha);
            analysed.push((groups, mse, df, pairs));
        }
        let fine = decimals_for(
            analysed
                .iter()
                .flat_map(|(_, _, _, pairs)| pairs.iter().map(|pair| pair.se))
                .filter(|se| se.is_finite()),
        );
        let [lower, upper] = limit_columns(level, decimals);
        let mut table = comparison
            .table(
                cx,
                "comparisons",
                w("Perbandingan berpasangan", "Pairwise comparisons"),
            )
            .column(Column::text("contrast", w("Selisih", "Difference")))
            .column(Column::num(
                "difference",
                w("Selisih rata-rata", "Mean difference"),
                decimals,
            ))
            .column(Column::num("se", w("Galat baku", "Standard error"), fine))
            .column(Column::num("statistic", self.statistic_name(), 3))
            .column(Column::num("df", w("db", "df"), 2))
            .column(Column::p("p", w("p", "p")))
            .column(lower)
            .column(upper);
        table.note(self.note());

        let drawn = !comparison.charts.is_empty() && comparison.sets.len() <= CHART_SETS;
        let mut plots = Vec::new();
        for (index, (set, (groups, mse, df, pairs))) in
            comparison.sets.iter().zip(&analysed).enumerate()
        {
            cx.check_cancelled()?;
            let names: Vec<Words> = set.units.iter().map(group_name).collect();
            if groups.len() < 2 {
                let reason = w(
                    "diperlukan sedikitnya dua kelompok yang berisi kasus",
                    "at least two groups with cases are needed",
                );
                let mut line = set.lead.clone();
                line.push(
                    contrast(&w("kelompok 1", "group 1"), &w("kelompok 2", "group 2")).into(),
                );
                line.extend(vec![Cell::Undefined(reason); 7]);
                table.row(line);
                continue;
            }
            let pooled = pooled_reason(*mse, *df);
            for pair in pairs {
                let reason = if pair.p.is_finite() {
                    pooled.clone()
                } else {
                    match self.0 {
                        Kind::GamesHowell => {
                            games_reason(&groups[pair.first], &groups[pair.second])
                        }
                        _ => pooled.clone(),
                    }
                };
                let tested = pair.p.is_finite();
                let cell = |value: f64| {
                    if tested {
                        Cell::Number(value)
                    } else {
                        Cell::Undefined(reason.clone())
                    }
                };
                let mut line = set.lead.clone();
                line.push(contrast(&names[pair.first], &names[pair.second]).into());
                line.extend([
                    Cell::Number(pair.difference),
                    cell(pair.se),
                    cell(pair.statistic),
                    cell(pair.df),
                    cell(pair.p),
                    cell(pair.lower),
                    cell(pair.upper),
                ]);
                table.row(line);
            }
            if drawn
                && !pairs.is_empty()
                && pairs.len() <= CHART_PAIRS
                && pairs.iter().all(|pair| pair.p.is_finite())
            {
                let labels: Vec<Words> = pairs
                    .iter()
                    .map(|pair| contrast(&names[pair.first], &names[pair.second]))
                    .collect();
                let pick = |get: fn(&Pair) -> f64| pairs.iter().map(get).collect::<Vec<_>>();
                let mut plot = ChartBuilder::new(
                    &format!("differences_{}", index + 1),
                    ChartKind::Generic,
                    Words::new(
                        format!("Selisih rata-rata: {}", set.title.id),
                        format!("Mean differences: {}", set.title.en),
                    ),
                    w("Pasangan", "Pair"),
                    set.title.clone(),
                );
                let name = Words::new(
                    format!("Selisih dan IK {level}%"),
                    format!("Difference and {level}% CI"),
                );
                plot.series(
                    Trace::points(
                        name,
                        Positions::Names(&labels),
                        &pick(|pair| pair.difference),
                    )
                    .with_interval(&pick(|pair| pair.lower), &pick(|pair| pair.upper)),
                );
                plots.push(plot.build());
            }
        }
        comparison.tables.push(table.build());
        comparison.charts.splice(0..0, plots);
        Ok(comparison.finish())
    }
}

fn kramer() -> Reference {
    Reference::new(
        "kramer_1956",
        "Kramer, C. Y. (1956). Extension of multiple range tests to group means with unequal \
         numbers of replications. Biometrics, 12(3), 307.",
        "Bentuk Tukey-Kramer untuk ukuran kelompok yang tidak sama.",
        "The Tukey-Kramer form for unequal group sizes.",
    )
    .with_doi("10.2307/3001469")
    .verified()
}

fn hayter() -> Reference {
    Reference::new(
        "hayter_1984",
        "Hayter, A. J. (1984). A proof of the conjecture that the Tukey-Kramer multiple \
         comparisons procedure is conservative. Annals of Statistics, 12(1), 61-75.",
        "Prosedur ini konservatif untuk ukuran kelompok yang tidak sama dan tidak memerlukan uji F sebelumnya.",
        "The procedure is conservative for unequal group sizes and needs no preceding F test.",
    )
    .with_doi("10.1214/aos/1176346392")
    .verified()
}

fn dunn() -> Reference {
    Reference::new(
        "dunn_1961",
        "Dunn, O. J. (1961). Multiple comparisons among means. Journal of the American Statistical \
         Association, 56(293), 52-64.",
        "Perbandingan semua pasangan rata-rata dengan penyesuaian Bonferroni.",
        "Bonferroni-adjusted comparisons of all pairs of means.",
    )
    .with_doi("10.1080/01621459.1961.10482090")
    .verified()
}

fn games_howell_ref() -> Reference {
    Reference::new(
        "games_howell_1976",
        "Games, P. A., & Howell, J. F. (1976). Pairwise multiple comparison procedures with \
         unequal N's and/or variances: A Monte Carlo study. Journal of Educational Statistics, \
         1(2), 113-125.",
        "Prosedur untuk ukuran kelompok dan varians yang tidak sama.",
        "The procedure for unequal group sizes and variances.",
    )
    .with_doi("10.3102/10769986001002113")
    .verified()
}

fn sauder() -> Reference {
    Reference::new(
        "sauder_demars_2019",
        "Sauder, D. C., & DeMars, C. E. (2019). An updated recommendation for multiple \
         comparisons. Advances in Methods and Practices in Psychological Science, 2(1), 26-44.",
        "Rekomendasi prosedur ini bila asumsi dilanggar, dan kecenderungannya yang liberal untuk kelompok yang sangat kecil.",
        "The recommendation of this procedure when assumptions are violated, and its liberal \
         tendency with very small groups.",
    )
    .with_doi("10.1177/2515245918808784")
    .verified()
}
