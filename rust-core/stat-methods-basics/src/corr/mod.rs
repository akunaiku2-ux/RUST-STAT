//! `general.corr`: correlation coefficients. Specification: `docs/literature/corr.md`.

mod coefficients;

pub use coefficients::{
    Bartlett, Icc, IccIntervals, Kendall, Ordinal, Partial, Pearson, Semipartial, Spearman,
    bartlett_sphericity, icc_analysis, icc_intervals, kendall_tau_b, ordinal_correlation, partial,
    pearson, semipartial, spearman,
};

use stat_contract::{
    ChartKind, EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult,
    OptionSpec, Profile, Reference, Scalar, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, FisherF, Normal, StudentT};
use stat_report::{Cell, ChartBuilder, Column, Positions, Trace, Words, decimals_for};
use stat_resample::{Bootstrap, Interval, Scheme, Streams, replicate};

use crate::comparison::charts_option;
use crate::crosstabs::{check_categories, check_different, slot as category_slot};
use crate::descriptives::{Unit, limit_columns, no_values, t_limits, table};
use crate::frame::{
    Values, alpha, check_numeric, groups, level, level_name, level_option, listwise,
    missing_option, numeric_slot, result_of, scalar, split_cells, split_columns, unknown, variable,
    w,
};
use coefficients::fisher_interval;

const FIRST: &str = "first";
const SECOND: &str = "second";
const CONTROLS: &str = "controls";
const RATERS: &str = "raters";
const VARIABLES: &str = "variables";
const GROUP: &str = "group";
/// The most distinct values an ordinal variable may take and stay a contingency table.
const MAX_CATEGORIES: usize = 20;

/// Resamples of the percentile bootstrap intervals of the rank correlations.
const BOOTSTRAP_DRAWS: usize = 2000;
/// The fewest finite replicates a bootstrap interval may rest on.
const BOOTSTRAP_MINIMUM: usize = 100;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PearsonMethod);
    registry.register(SpearmanMethod);
    registry.register(KendallMethod);
    registry.register(PartialMethod);
    registry.register(SemipartialMethod);
    registry.register(PointBiserialMethod);
    registry.register(PolychoricMethod);
    registry.register(TetrachoricMethod);
    registry.register(IccMethod);
    registry.register(BlandAltmanMethod);
    registry.register(CorrelationMatrixMethod);
    registry.register(CompareCorrelationsMethod);
}

fn reference(
    id: &'static str,
    citation: &'static str,
    doi: &'static str,
    why_id: &'static str,
    why_en: &'static str,
) -> Reference {
    Reference::new(id, citation, why_id, why_en)
        .with_doi(doi)
        .verified()
}

fn pearson_1900() -> Reference {
    reference(
        "pearson_1900",
        "Pearson, K. (1900). On the criterion that a given system of deviations from the \
         probable in the case of a correlated system of variables is such that it can be \
         reasonably supposed to have arisen from random sampling. Philosophical Magazine, \
         Series 5, 50(302), 157-175.",
        "10.1080/14786440009463897",
        "Definisi koefisien korelasi product-moment.",
        "The definition of the product-moment correlation coefficient.",
    )
}

fn bonett_wright_2000() -> Reference {
    reference(
        "bonett_wright_2000",
        "Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating \
         Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28.",
        "10.1007/BF02294183",
        "Varians interval Fisher-z untuk korelasi peringkat dan rentang berlakunya.",
        "Fisher-z interval variances for rank correlations and their stated ranges.",
    )
}

/// A book reference, which has no DOI to register.
fn reference_book(
    id: &'static str,
    citation: &'static str,
    why_id: &'static str,
    why_en: &'static str,
) -> Reference {
    Reference::new(id, citation, why_id, why_en).verified()
}

fn olsson_1979() -> Reference {
    reference(
        "olsson_1979",
        "Olsson, U. (1979). Maximum likelihood estimation of the polychoric correlation \\\n         coefficient. Psychometrika, 44(4), 443-460.",
        "10.1007/bf02296207",
        "Estimasi dua-tahap: ambang dari marginal, lalu korelasi laten dengan likelihood \\\n         penuh maksimum.",
        "The two-step estimate: thresholds from the margins, then the latent correlation \\\n         by maximum likelihood.",
    )
}

fn gupta_1960() -> Reference {
    reference(
        "gupta_1960",
        "Gupta, S. D. (1960). Point biserial correlation coefficient and its generalization. \\\n         Psychometrika, 25(4), 393-408.",
        "10.1007/bf02289756",
        "Koefisien point-biserial sebagai korelasi Pearson dengan satu variabel dikotomi.",
        "The point-biserial coefficient as a Pearson correlation with one dichotomous variable.",
    )
}

fn bartlett_1954() -> Reference {
    reference(
        "bartlett_1954",
        "Bartlett, M. S. (1954). A note on the multiplying factors for various chi-squared \\\n         approximations. Journal of the Royal Statistical Society, Series B, 16(2), 296-298.",
        "10.1111/j.2517-6161.1954.tb00174.x",
        "Uji sphericity matriks korelasi dengan faktor koreksi (2p + 5)/6.",
        "The sphericity test of a correlation matrix with the (2p + 5)/6 correction factor.",
    )
}

fn shrout_fleiss_1979() -> Reference {
    reference(
        "shrout_fleiss_1979",
        "Shrout, P. E., & Fleiss, J. L. (1979). Intraclass correlations: Uses in assessing \\\n         rater reliability. Psychological Bulletin, 86(2), 420-428.",
        "10.1037/0033-2909.86.2.420",
        "Bentuk-bentuk ICC(1,1) sampai ICC(3,k) dari rata-rata kuadrat ANOVA.",
        "The ICC(1,1) to ICC(3,k) forms from the ANOVA mean squares.",
    )
}

fn mcgraw_wong_1996() -> Reference {
    reference(
        "mcgraw_wong_1996",
        "McGraw, K. O., & Wong, S. P. (1996). Forming inferences about some intraclass \\\n         correlation coefficients. Psychological Methods, 1(1), 30-46.",
        "10.1037/1082-989x.1.1.30",
        "Interval kepercayaan ICC dengan derajat bebas Satterthwaite untuk kesepakatan mutlak.",
        "Confidence intervals for the ICC with Satterthwaite degrees of freedom for absolute \\\n         agreement.",
    )
}

fn bland_altman_1986() -> Reference {
    reference(
        "bland_altman_1986",
        "Bland, J. M., & Altman, D. G. (1986). Statistical methods for assessing agreement \\\n         between two methods of clinical measurement. The Lancet, 327(8476), 307-310.",
        "10.1016/s0140-6736(86)90837-8",
        "Bias, batas kesepakatan, dan regresi perbedaan atas rata-rata.",
        "Bias, limits of agreement, and the regression of differences on means.",
    )
}

fn bland_altman_1999() -> Reference {
    reference(
        "bland_altman_1999",
        "Bland, J. M., & Altman, D. G. (1999). Measuring agreement in method comparison \\\n         studies. Statistical Methods in Medical Research, 8(2), 135-160.",
        "10.1191/096228099673819272",
        "Galat baku interval batas kesepakatan, akar(3) kali simpangan baku dibagi akar(n).",
        "The standard error of a limit of agreement, root(3) times the standard deviation \\\n         over root(n).",
    )
}

fn cohen_1988() -> Reference {
    reference_book(
        "cohen_1988",
        "Cohen, J. (1988). Statistical Power Analysis for the Behavioral Sciences (2nd ed.). \\\n         Lawrence Erlbaum Associates.",
        "Transformasi Fisher-z untuk membandingkan dua korelasi bebas; kesetaraan uji-t \\\n         point-biserial dengan uji-t dua sampel.",
        "The Fisher z transformation for comparing two independent correlations; the \\\n         equivalence of the point-biserial t with the two-sample t.",
    )
}

fn cohen_2003() -> Reference {
    reference_book(
        "cohen_2003",
        "Cohen, J., Cohen, P., West, S. G., & Aiken, L. S. (2003). Applied Multiple \\\n         Regression/Correlation Analysis for the Behavioral Sciences (3rd ed.). Lawrence \\\n         Erlbaum Associates.",
        "Definisi korelasi semiparsial: hanya variabel terikat yang diresidualkan terhadap \\\n         pengendali.",
        "The definition of the semipartial correlation: only the outcome is residualized on \\\n         the controls.",
    )
}

fn reason_weighted() -> Words {
    w(
        "kasus berbobot tidak didukung oleh metode ini",
        "weighted cases are not supported by this method",
    )
}

fn reason_few() -> Words {
    w(
        "diperlukan sedikitnya dua kasus lengkap",
        "at least two complete cases are needed",
    )
}

fn reason_constant() -> Words {
    w(
        "variabel konstan; koefisiennya tidak dapat dihitung",
        "constant variable; the coefficient cannot be computed",
    )
}

fn reason_no_exact() -> Words {
    w("nilai-p eksak tidak diminta", "exact p-value not requested")
}

/// One variable pair (and the shared controls of the partial method) of one split group.
struct PairData {
    lead: Vec<Cell>,
    named: Vec<(Words, Values)>,
    controls_words: Words,
    weighted: bool,
}

impl PairData {
    fn first(&self) -> &[f64] {
        &self.named[0].1.values
    }

    fn second(&self) -> &[f64] {
        &self.named[1].1.values
    }

    fn n(&self) -> usize {
        self.first().len()
    }

    fn missing(&self) -> f64 {
        self.named[0].1.missing
    }

    /// Why no statistic of this pair exists, given that the computed coefficient is
    /// undefined when `undefined` holds.
    fn blocked(&self, undefined: bool) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.n() < 2 {
            Some(reason_few())
        } else if undefined {
            Some(reason_constant())
        } else {
            None
        }
    }
}

fn unit_of(name: &Words, values: &Values) -> Unit {
    Unit::new(
        vec![],
        name.clone(),
        Values {
            values: values.values.clone(),
            weights: values.weights.clone(),
            cases: values.cases.clone(),
            missing: values.missing,
        },
    )
}

/// The pairs of the request in every split group. The partial method always completes on
/// all involved variables; the bivariate methods follow the `missing` option.
fn build_pairs(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
    with_controls: bool,
) -> Result<Vec<PairData>, EngineError> {
    let groups = groups(cx, result);
    let firsts = request.role(FIRST);
    let seconds = request.role(SECOND);
    let controls: Vec<String> = if with_controls {
        request.role(CONTROLS).to_vec()
    } else {
        Vec::new()
    };
    let control_labels: Vec<Words> = controls
        .iter()
        .map(|name| variable(&cx.data, name))
        .collect();
    let controls_words = Words::new(
        control_labels
            .iter()
            .map(|label| label.id.clone())
            .collect::<Vec<_>>()
            .join(", "),
        control_labels
            .iter()
            .map(|label| label.en.clone())
            .collect::<Vec<_>>()
            .join(", "),
    );
    let mut found = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((70 * index / groups.len()) as u8, "groups");
        for (first, second) in firsts.iter().zip(seconds.iter()) {
            cx.check_cancelled()?;
            let complete = if with_controls || listwise(request) {
                let all: Vec<String> = firsts
                    .iter()
                    .chain(seconds.iter())
                    .chain(controls.iter())
                    .cloned()
                    .collect();
                group.complete(&all)?
            } else {
                group.complete(&[first.clone(), second.clone()])?
            };
            let mut named = Vec::new();
            for name in std::iter::once(first)
                .chain(std::iter::once(second))
                .chain(controls.iter())
            {
                let values = group.values(name, |_| true, |row| complete[row])?;
                named.push((variable(&cx.data, name), values));
            }
            let weighted = named.iter().any(|(_, values)| {
                values
                    .weights
                    .as_ref()
                    .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
            });
            let pair_words = Words::new(
                format!("{} × {}", named[0].0.id, named[1].0.id),
                format!("{} × {}", named[0].0.en, named[1].0.en),
            );
            let mut lead = split_cells(&group.split);
            lead.push(pair_words.into());
            found.push(PairData {
                lead,
                named,
                controls_words: controls_words.clone(),
                weighted,
            });
        }
    }
    Ok(found)
}

fn pair_lead(cx: &RunCx<'_>, with_controls: bool) -> Vec<Column> {
    let mut lead = split_columns(&cx.data);
    lead.push(Column::text("pair", w("Pasangan", "Pair")));
    if with_controls {
        lead.push(Column::text("controls", w("Pengendali", "Controls")));
    }
    lead
}

fn row_of(pair: &PairData, with_controls: bool, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = pair.lead.clone();
    if with_controls {
        row.push(pair.controls_words.clone().into());
    }
    row.extend(cells);
    row
}

fn cases_table(cx: &RunCx<'_>, pairs: &[PairData], with_controls: bool) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &pair_lead(cx, with_controls))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for pair in pairs {
        cases.row(row_of(
            pair,
            with_controls,
            vec![Cell::Number(pair.n() as f64), Cell::Number(pair.missing())],
        ));
    }
    cases.build()
}

/// Mean and standard deviation of every involved variable on the same cases.
fn statistics_table(cx: &RunCx<'_>, pairs: &[PairData], with_controls: bool) -> Table {
    let units: Vec<Vec<Unit>> = pairs
        .iter()
        .map(|pair| {
            pair.named
                .iter()
                .map(|(name, values)| unit_of(name, values))
                .collect()
        })
        .collect();
    let decimals = decimals_for(
        units
            .iter()
            .flat_map(|pair| pair.iter().map(|unit| unit.moments.sd)),
    );
    let mut statistics = table(
        "statistics",
        w("Variabel", "Variables"),
        &pair_lead(cx, with_controls),
    )
    .column(Column::text("variable", w("Variabel", "Variable")))
    .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
    .column(Column::num(
        "sd",
        w("Simpangan baku", "Std. deviation"),
        decimals,
    ));
    for (pair, units) in pairs.iter().zip(&units) {
        for unit in units {
            statistics.row(row_of(
                pair,
                with_controls,
                vec![
                    unit.name.clone().into(),
                    Cell::or(unit.moments.mean, &no_values()),
                    Cell::or(unit.moments.sd, &unit.reason("two", "dua")),
                ],
            ));
        }
    }
    statistics.build()
}

/// The percentile bootstrap interval of a correlation coefficient over resampled pairs;
/// `None` when it cannot be formed. Cancellation is returned as an engine error.
fn bootstrap_bounds(
    cx: &RunCx<'_>,
    step: u64,
    first: &[f64],
    second: &[f64],
    estimate: f64,
    level_fraction: f64,
    statistic: fn(&[f64], &[f64]) -> f64,
) -> Result<Option<(f64, f64)>, EngineError> {
    if first.len() < 2 || !estimate.is_finite() {
        return Ok(None);
    }
    let scheme = Scheme::Independent { n: first.len() };
    if scheme.check().is_err() {
        return Ok(None);
    }
    let streams = Streams::new(cx.rng_seed).for_step(step);
    let observe = |finished: usize| {
        if finished.is_multiple_of(1000) {
            cx.monitor()
                .progress((100 * finished / BOOTSTRAP_DRAWS) as u8, "bootstrap");
        }
        !cx.monitor().is_cancelled()
    };
    let replicates = replicate(BOOTSTRAP_DRAWS, &streams, &observe, |_, random| {
        let rows = scheme.draw(random);
        let sampled_first: Vec<f64> = rows.iter().map(|&row| first[row]).collect();
        let sampled_second: Vec<f64> = rows.iter().map(|&row| second[row]).collect();
        statistic(&sampled_first, &sampled_second)
    })
    .map_err(|_| EngineError::cancelled())?;
    let finite: Vec<f64> = replicates
        .into_iter()
        .filter(|value| value.is_finite())
        .collect();
    if finite.len() < BOOTSTRAP_MINIMUM {
        return Ok(None);
    }
    let Ok(bootstrap) = Bootstrap::new(estimate, finite) else {
        return Ok(None);
    };
    Ok(bootstrap
        .interval(Interval::Percentile, level_fraction)
        .ok()
        .map(|bounds| (bounds.lower, bounds.upper)))
}

fn reason_bootstrap() -> Words {
    w(
        "interval bootstrap tidak tersedia",
        "bootstrap interval unavailable",
    )
}

/// A cell that is the number unless the pair is blocked.
fn cell(value: f64, blocked: &Option<Words>) -> Cell {
    match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None => Cell::Number(value),
    }
}

fn pair_slots(descriptor: MethodDescriptor) -> MethodDescriptor {
    descriptor
        .with_slot(numeric_slot(FIRST, "Variabel pertama", "First variable"))
        .with_slot(numeric_slot(SECOND, "Variabel kedua", "Second variable"))
}

fn validate_bivariate(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(FIRST), FIRST);
    let second_report = check_numeric(cx, request.role(SECOND), SECOND);
    for issue in second_report.issues {
        report.push(issue);
    }
    let (firsts, seconds) = (request.role(FIRST), request.role(SECOND));
    if firsts.len() != seconds.len() {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                format!(
                    "Ada {} variabel pertama dan {} variabel kedua; jumlahnya harus sama.",
                    firsts.len(),
                    seconds.len()
                ),
                format!(
                    "There are {} first and {} second variables; the numbers must be equal.",
                    firsts.len(),
                    seconds.len()
                ),
            )
            .with_slot(SECOND),
        );
    }
    for (first, second) in firsts.iter().zip(seconds.iter()) {
        if first == second {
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
    }
    report
}

fn validate_partial(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = validate_bivariate(cx, request);
    let controls = check_numeric(cx, request.role(CONTROLS), CONTROLS);
    for issue in controls.issues {
        report.push(issue);
    }
    let names = request.role(CONTROLS);
    if names.is_empty() {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya satu variabel pengendali",
                "at least one control variable is needed",
            )
            .with_slot(CONTROLS),
        );
    }
    let measured: Vec<&String> = request
        .role(FIRST)
        .iter()
        .chain(request.role(SECOND).iter())
        .collect();
    for (position, name) in names.iter().enumerate() {
        if names[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel pengendali \"{name}\" muncul lebih dari satu kali."),
                    format!("Control variable \"{name}\" appears more than once."),
                )
                .with_slot(CONTROLS)
                .with_column(name),
            );
        } else if measured.contains(&name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" tidak boleh menjadi pengendali."),
                    format!("Variable \"{name}\" must not be a control."),
                )
                .with_slot(CONTROLS)
                .with_column(name),
            );
        }
    }
    report
}

struct PearsonMethod;

impl Method for PearsonMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.pearson",
            "Korelasi Pearson",
            "Pearson correlation",
        ))
        .with_description(
            "Mengukur hubungan linear antara dua variabel dengan koefisien product-moment, \
             uji t dua sisi, dan interval kepercayaan Fisher.",
            "Measures the linear association of two variables with the product-moment \
             coefficient, a two-sided t test, and a Fisher confidence interval.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Stata manuals [R] correlate and [R] pwcorr: automobile matrix (n = 74 and 69)",
                "Tuna data of Hollander & Wolfe (printed in the R cor.test manual)",
            ],
        )
        .with_reference(pearson_1900())
        .with_reference(bonett_wright_2000())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, false)?;
        let level = level(request);
        let outside = alpha(level);
        let [lower, upper] = limit_columns(level, 3);
        let mut tests = table(
            "tests",
            w("Korelasi Pearson", "Pearson correlation"),
            &pair_lead(cx, false),
        )
        .column(Column::num("r", w("r", "r"), 3).bounded())
        .column(lower)
        .column(upper)
        .column(Column::num("t", w("t", "t"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Intervalnya memakai transformasi Fisher-z dan memerlukan sedikitnya empat kasus.",
            "The interval uses the Fisher z transformation and needs at least four cases.",
        ));
        let reason_fisher = w(
            "interval Fisher memerlukan sedikitnya empat kasus",
            "the Fisher interval needs at least four cases",
        );
        for pair in &pairs {
            cx.check_cancelled()?;
            let found = pearson(pair.first(), pair.second());
            let blocked = pair.blocked(found.r.is_nan());
            let (lo, hi) = if blocked.is_some() || pair.n() < 4 {
                (f64::NAN, f64::NAN)
            } else {
                fisher_interval(found.r, 1.0 / (pair.n() - 3) as f64, outside)
            };
            let bound = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if pair.n() < 4 => Cell::Undefined(reason_fisher.clone()),
                None => Cell::Number(value),
            };
            tests.row(row_of(
                pair,
                false,
                vec![
                    cell(found.r, &blocked),
                    bound(lo),
                    bound(hi),
                    cell(found.t, &blocked),
                    cell(found.df, &blocked),
                    cell(found.p, &blocked),
                ],
            ));
        }
        result.push(cases_table(cx, &pairs, false));
        result.push(statistics_table(cx, &pairs, false));
        result.push(tests.build());
        Ok(result)
    }
}

struct SpearmanMethod;

fn spearman_statistic(first: &[f64], second: &[f64]) -> f64 {
    spearman(first, second, false, false).rho
}

impl Method for SpearmanMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.spearman",
            "Korelasi peringkat Spearman",
            "Spearman rank correlation",
        ))
        .with_description(
            "Mengukur hubungan monoton lewat peringkat rata-rata; nilai-p eksak dari \
             permutasi untuk sampel kecil, aproksimasi t atau beta momen Stata untuk sampel \
             besar, dan interval pada skala Fisher-z.",
            "Measures monotone association through average ranks; an exact permutation \
             p-value for small samples, the t or Stata moment-beta approximation for larger \
             ones, and an interval on the Fisher z scale.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(
            OptionSpec::boolean("exact_p", "Nilai-p eksak", "Exact p-value", true)
                .with_default_for(Profile::Spss, false)
                .with_default_for(Profile::Stata, false),
        )
        .with_option(
            OptionSpec::choice(
                "approximation",
                "Aproksimasi",
                "Approximation",
                &["t", "beta"],
                "t",
            )
            .with_default_for(Profile::Stata, "beta"),
        )
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "SciPy manual spearmanr: tied example (1 2 3 4 5, 5 6 7 8 7); rho recomputed with SciPy 1.17.1 (P-101)",
                "Stata manual [R] spearman: beta Prob 0.0222 (n = 22) and 0.0722, exact enumerated 0.0747 (n = 11)",
                "Tuna data of Hollander & Wolfe: exact permutation p-value by enumeration",
            ],
        )
        .with_reference(reference(
            "spearman_1904",
            "Spearman, C. (1904). The proof and measurement of association between two \
             things. American Journal of Psychology, 15(1), 72-101.",
            "10.2307/1412159",
            "Asal-usul koefisien korelasi peringkat.",
            "The origin of the rank correlation coefficient.",
        ))
        .with_reference(reference(
            "best_roberts_1975",
            "Best, D. J., & Roberts, D. E. (1975). Algorithm AS 89: The upper tail \
             probabilities of Spearman's rho. Applied Statistics, 24(3), 377-378.",
            "10.2307/2347111",
            "Distribusi eksak rho Spearman untuk sampel kecil.",
            "The exact distribution of Spearman's rho for small samples.",
        ))
        .with_reference(bonett_wright_2000())
        .with_reference(reference(
            "ruscio_2008",
            "Ruscio, J. (2008). Constructing confidence intervals for Spearman's rank \
             correlation with ordinal data: A simulation study comparing analytic and \
             bootstrap methods. Journal of Modern Applied Statistical Methods, 7(2), 416-434.",
            "10.22237/jmasm/1225512360",
            "Interval bootstrap untuk korelasi peringkat di luar rentang analitik.",
            "Bootstrap intervals for rank correlations outside the analytic range.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, false)?;
        let level = level(request);
        let outside = alpha(level);
        let exact_on = request.option_bool("exact_p") != Some(false);
        let beta_on = request.option_str("approximation") == Some("beta");
        let [lower, upper] = limit_columns(level, 3);
        let mut tests = table(
            "tests",
            w("Korelasi Spearman", "Spearman correlation"),
            &pair_lead(cx, false),
        )
        .column(Column::num("rho", w("rho", "rho"), 3).bounded())
        .column(lower)
        .column(upper)
        .column(Column::num("t", w("t", "t"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")))
        .column(Column::p("p_exact", w("p eksak", "Exact p")))
        .column(Column::text("method", w("Metode", "Method")));
        tests.note(w(
            "t dan db mengikuti aproksimasi t; p mengikuti metode pada kolom Metode. \
             Intervalnya memakai varians Bonett-Wright pada skala Fisher-z; di luar \
             rentangnya dipakai interval bootstrap persentil dengan 2.000 replikasi.",
            "t and df belong to the t approximation; p follows the Method column. The \
             interval uses the Bonett-Wright variance on the Fisher z scale; outside its \
             range a percentile bootstrap interval with 2,000 resamples is used.",
        ));
        let reason_many = w(
            "terlalu banyak permutasi; hanya aproksimasi yang dipakai",
            "too many permutations; only the approximation is used",
        );
        for (step, pair) in pairs.iter().enumerate() {
            cx.check_cancelled()?;
            let found = spearman(pair.first(), pair.second(), exact_on, beta_on);
            let blocked = pair.blocked(found.rho.is_nan());
            let (headline, method) = if let Some(p) = found.p_exact {
                (p, w("permutasi eksak", "exact permutation"))
            } else if let Some(p) = found.p_beta {
                (
                    p,
                    w(
                        "aproksimasi beta momen Stata",
                        "Stata moment-beta approximation",
                    ),
                )
            } else {
                (found.p_t, w("aproksimasi t", "t approximation"))
            };
            let exact_cell = match (found.p_exact, &blocked) {
                (Some(p), None) => Cell::Number(p),
                (_, Some(reason)) => Cell::Undefined(reason.clone()),
                _ if !exact_on => Cell::Undefined(reason_no_exact()),
                _ => Cell::Undefined(reason_many.clone()),
            };
            let analytic = pair.n() > 3 && found.rho.is_finite() && found.rho.abs() < 0.95;
            let (lo, hi) = if blocked.is_some() {
                (f64::NAN, f64::NAN)
            } else if analytic {
                fisher_interval(
                    found.rho,
                    (1.0 + found.rho * found.rho / 2.0) / (pair.n() - 3) as f64,
                    outside,
                )
            } else {
                bootstrap_bounds(
                    cx,
                    step as u64,
                    pair.first(),
                    pair.second(),
                    found.rho,
                    level / 100.0,
                    spearman_statistic,
                )?
                .unwrap_or((f64::NAN, f64::NAN))
            };
            let bound = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if value.is_nan() => Cell::Undefined(reason_bootstrap()),
                None => Cell::Number(value),
            };
            tests.row(row_of(
                pair,
                false,
                vec![
                    cell(found.rho, &blocked),
                    bound(lo),
                    bound(hi),
                    cell(found.t, &blocked),
                    cell(found.df, &blocked),
                    cell(headline, &blocked),
                    exact_cell,
                    cell_words(&method, &blocked),
                ],
            ));
        }
        result.push(cases_table(cx, &pairs, false));
        result.push(statistics_table(cx, &pairs, false));
        result.push(tests.build());
        Ok(result)
    }
}

/// A text cell carrying `words` unless the pair is blocked.
fn cell_words(words: &Words, blocked: &Option<Words>) -> Cell {
    match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None => words.clone().into(),
    }
}

struct KendallMethod;

fn kendall_statistic(first: &[f64], second: &[f64]) -> f64 {
    kendall_tau_b(first, second, false, false).tau_b
}

/// Whether any two stored values are equal.
fn has_ties(values: &[f64]) -> bool {
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_unstable_by(|a, b| a.total_cmp(b));
    sorted.windows(2).any(|pair| pair[0] == pair[1])
}

impl Method for KendallMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.kendall_tau_b",
            "Korelasi Kendall tau-b",
            "Kendall tau-b correlation",
        ))
        .with_description(
            "Mengukur kesesuaian peringkat lewat skor Kendall dan tau-b dengan koreksi \
             ikatan; distribusi eksak untuk data tanpa ikatan, aproksimasi normal dengan \
             atau tanpa koreksi kontinuitas selebihnya.",
            "Measures rank concordance through Kendall's score and the tie-corrected \
             tau-b; the exact distribution for untied data, the normal approximation \
             with or without a continuity correction otherwise.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(
            OptionSpec::boolean("exact_p", "Nilai-p eksak", "Exact p-value", true)
                .with_default_for(Profile::Spss, false)
                .with_default_for(Profile::Stata, false),
        )
        .with_option(
            OptionSpec::boolean(
                "continuity_correction",
                "Koreksi kontinuitas",
                "Continuity correction",
                false,
            )
            .with_default_for(Profile::Stata, true),
        )
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "R manual cor.test tuna example: exact 0.05972 and normal 0.04765 (greater tail)",
                "SciPy manual kendalltau tied example: -0.47140452079103173, p 0.2827454599327748",
            ],
        )
        .with_reference(reference(
            "kendall_1938",
            "Kendall, M. G. (1938). A new measure of rank correlation. Biometrika, 30(1/2), 81-93.",
            "10.1093/biomet/30.1-2.81",
            "Definisi tau Kendall.",
            "The definition of Kendall's tau.",
        ))
        .with_reference(reference(
            "knight_1966",
            "Knight, W. R. (1966). A computer method for calculating Kendall's tau with \
             ungrouped data. Journal of the American Statistical Association, 61(314), 436-439.",
            "10.1080/01621459.1966.10480879",
            "Penghitungan tau dalam O(n log n) lewat sort tercampur.",
            "The O(n log n) merge-sort computation of tau.",
        ))
        .with_reference(bonett_wright_2000())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, false)?;
        let level = level(request);
        let outside = alpha(level);
        let exact_on = request.option_bool("exact_p") != Some(false);
        let continuity = request.option_bool("continuity_correction") == Some(true);
        let [lower, upper] = limit_columns(level, 3);
        let mut tests = table(
            "tests",
            w("Korelasi Kendall", "Kendall correlation"),
            &pair_lead(cx, false),
        )
        .column(Column::num("tau_b", w("tau-b", "tau-b"), 3).bounded())
        .column(lower)
        .column(upper)
        .column(Column::num("z", w("z", "z"), 3))
        .column(Column::p("p", w("p", "p")))
        .column(Column::p("p_exact", w("p eksak", "Exact p")))
        .column(Column::text("method", w("Metode", "Method")));
        tests.note(w(
            "Intervalnya memakai varians Bonett-Wright 0.437/(n-4) pada skala Fisher-z \
             untuk |tau| < 0,8; di luar itu dipakai interval bootstrap persentil dengan \
             2.000 replikasi.",
            "The interval uses the Bonett-Wright variance 0.437/(n-4) on the Fisher z \
             scale for |tau| < 0.8; outside it a percentile bootstrap interval with \
             2,000 resamples is used.",
        ));
        let reason_ties = w(
            "ikatan ada; distribusi eksak hanya untuk data tanpa ikatan",
            "ties are present; the exact distribution is for untied data",
        );
        let reason_many = w(
            "terlalu banyak kasus untuk distribusi eksak; hanya aproksimasi yang dipakai",
            "too many cases for the exact distribution; only the approximation is used",
        );
        for (step, pair) in pairs.iter().enumerate() {
            cx.check_cancelled()?;
            let found = kendall_tau_b(pair.first(), pair.second(), continuity, exact_on);
            let blocked = pair.blocked(found.tau_b.is_nan());
            let (headline, method) = if let Some(p) = found.p_exact {
                (p, w("permutasi eksak", "exact permutation"))
            } else if continuity {
                (
                    found.p_normal,
                    w(
                        "aproksimasi normal (koreksi kontinuitas)",
                        "normal approximation (continuity correction)",
                    ),
                )
            } else {
                (
                    found.p_normal,
                    w("aproksimasi normal", "normal approximation"),
                )
            };
            let exact_cell = match (found.p_exact, &blocked) {
                (Some(p), None) => Cell::Number(p),
                (_, Some(reason)) => Cell::Undefined(reason.clone()),
                _ if !exact_on => Cell::Undefined(reason_no_exact()),
                _ if has_ties(pair.first()) || has_ties(pair.second()) => {
                    Cell::Undefined(reason_ties.clone())
                }
                _ => Cell::Undefined(reason_many.clone()),
            };
            let analytic = pair.n() > 4 && found.tau_b.is_finite() && found.tau_b.abs() < 0.8;
            let (lo, hi) = if blocked.is_some() {
                (f64::NAN, f64::NAN)
            } else if analytic {
                fisher_interval(found.tau_b, 0.437 / (pair.n() - 4) as f64, outside)
            } else {
                bootstrap_bounds(
                    cx,
                    step as u64,
                    pair.first(),
                    pair.second(),
                    found.tau_b,
                    level / 100.0,
                    kendall_statistic,
                )?
                .unwrap_or((f64::NAN, f64::NAN))
            };
            let bound = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if value.is_nan() => Cell::Undefined(reason_bootstrap()),
                None => Cell::Number(value),
            };
            tests.row(row_of(
                pair,
                false,
                vec![
                    cell(found.tau_b, &blocked),
                    bound(lo),
                    bound(hi),
                    cell(found.z, &blocked),
                    cell(headline, &blocked),
                    exact_cell,
                    cell_words(&method, &blocked),
                ],
            ));
        }
        result.push(cases_table(cx, &pairs, false));
        result.push(statistics_table(cx, &pairs, false));
        result.push(tests.build());
        Ok(result)
    }
}

struct PartialMethod;

impl Method for PartialMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.partial",
            "Korelasi parsial",
            "Partial correlation",
        ))
        .with_slot(numeric_slot(CONTROLS, "Pengendali", "Controls"))
        .with_description(
            "Korelasi antara dua variabel setelah pengaruh linear pengendali dibuang dari \
             keduanya lewat regresi, dengan uji t dan interval Fisher.",
            "The correlation of two variables after the linear effect of the controls is \
             removed from both by regression, with a t test and a Fisher interval.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &["Stata manual [R] pcorr: automobile example (price on mpg, weight, foreign)"],
        )
        .with_reference(pearson_1900())
        .with_reference(bonett_wright_2000())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_partial(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, true)?;
        let level = level(request);
        let outside = alpha(level);
        let [lower, upper] = limit_columns(level, 3);
        let mut tests = table(
            "tests",
            w("Korelasi parsial", "Partial correlation"),
            &pair_lead(cx, true),
        )
        .column(Column::num("r", w("r", "r"), 3).bounded())
        .column(lower)
        .column(upper)
        .column(Column::num("t", w("t", "t"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Kasus yang dipakai lengkap untuk semua variabel. Intervalnya memakai \
             transformasi Fisher-z dengan varians 1/(n-g-3).",
            "Cases are complete for all variables. The interval uses the Fisher z \
             transformation with variance 1/(n-g-3).",
        ));
        let reason_undefined = w(
            "pengendali menjelaskan salah satu variabel sepenuhnya atau variabelnya konstan",
            "the controls explain one variable completely, or a variable is constant",
        );
        let reason_df = w(
            "derajat bebas tidak positif",
            "non-positive degrees of freedom",
        );
        let reason_cases = w(
            "kasus tidak cukup untuk interval ini",
            "not enough cases for this interval",
        );
        for pair in &pairs {
            cx.check_cancelled()?;
            let controls: Vec<&[f64]> = pair
                .named
                .iter()
                .skip(2)
                .map(|(_, values)| values.values.as_slice())
                .collect();
            let found = partial(pair.first(), pair.second(), &controls);
            let blocked = if pair.weighted {
                Some(reason_weighted())
            } else if pair.n() < 2 {
                Some(reason_few())
            } else if found.r.is_nan() {
                Some(reason_undefined.clone())
            } else {
                None
            };
            let spare = (pair.n() as i64) - (found.controls as i64) - 3;
            let (lo, hi) = if blocked.is_none() && spare >= 1 {
                fisher_interval(found.r, 1.0 / spare as f64, outside)
            } else {
                (f64::NAN, f64::NAN)
            };
            let bound = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if spare < 1 => Cell::Undefined(reason_cases.clone()),
                None => Cell::Number(value),
            };
            let statistic = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if value.is_nan() => Cell::Undefined(reason_df.clone()),
                None => Cell::Number(value),
            };
            tests.row(row_of(
                pair,
                true,
                vec![
                    cell(found.r, &blocked),
                    bound(lo),
                    bound(hi),
                    statistic(found.t),
                    cell(found.df, &blocked),
                    statistic(found.p),
                ],
            ));
        }
        result.push(cases_table(cx, &pairs, true));
        result.push(statistics_table(cx, &pairs, true));
        result.push(tests.build());
        Ok(result)
    }
}

struct SemipartialMethod;

impl Method for SemipartialMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.semipartial",
            "Korelasi semiparsial",
            "Semipartial correlation",
        ))
        .with_slot(numeric_slot(CONTROLS, "Pengendali", "Controls"))
        .with_description(
            "Korelasi variabel pertama dengan variabel kedua setelah pengaruh linear \\\n             pengendali dibuang hanya dari variabel kedua lewat regresi, dengan uji t dan \\\n             interval Fisher.",
            "The semipartial correlation of the first variable with the second after the \\\n             linear effect of the controls is removed from the second variable only, with \\\n             a t test and a Fisher interval.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Residual definition recomputed with SciPy 1.17.1 (least-squares residuals of the second variable on the controls, correlated with the first)",
            ],
        )
        .with_reference(cohen_2003())
        .with_reference(bonett_wright_2000())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_partial(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, true)?;
        let level = level(request);
        let outside = alpha(level);
        let [lower, upper] = limit_columns(level, 3);
        let mut tests = table(
            "tests",
            w("Korelasi semiparsial", "Semipartial correlation"),
            &pair_lead(cx, true),
        )
        .column(Column::num("r", w("r", "r"), 3).bounded())
        .column(lower)
        .column(upper)
        .column(Column::num("t", w("t", "t"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Kasus yang dipakai lengkap untuk semua variabel. Hanya variabel kedua yang \
             diresidualkan; intervalnya memakai transformasi Fisher-z dengan varians \
             1/(n-g-3).",
            "Cases are complete for all variables. Only the second variable is \
             residualized; the interval uses the Fisher z transformation with variance \
             1/(n-g-3).",
        ));
        let reason_undefined = w(
            "pengendali menjelaskan variabel kedua sepenuhnya atau variabelnya konstan",
            "the controls explain the second variable completely, or a variable is constant",
        );
        let reason_df = w(
            "derajat bebas tidak positif",
            "non-positive degrees of freedom",
        );
        let reason_cases = w(
            "kasus tidak cukup untuk interval ini",
            "not enough cases for this interval",
        );
        for pair in &pairs {
            cx.check_cancelled()?;
            let controls: Vec<&[f64]> = pair
                .named
                .iter()
                .skip(2)
                .map(|(_, values)| values.values.as_slice())
                .collect();
            let found = semipartial(pair.first(), pair.second(), &controls);
            let blocked = if pair.weighted {
                Some(reason_weighted())
            } else if pair.n() < 2 {
                Some(reason_few())
            } else if found.r.is_nan() {
                Some(reason_undefined.clone())
            } else {
                None
            };
            let spare = (pair.n() as i64) - (found.controls as i64) - 3;
            let (lo, hi) = if blocked.is_none() && spare >= 1 {
                fisher_interval(found.r, 1.0 / spare as f64, outside)
            } else {
                (f64::NAN, f64::NAN)
            };
            let bound = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if spare < 1 => Cell::Undefined(reason_cases.clone()),
                None => Cell::Number(value),
            };
            let statistic = |value: f64| match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if value.is_nan() => Cell::Undefined(reason_df.clone()),
                None => Cell::Number(value),
            };
            tests.row(row_of(
                pair,
                true,
                vec![
                    cell(found.r, &blocked),
                    bound(lo),
                    bound(hi),
                    statistic(found.t),
                    cell(found.df, &blocked),
                    statistic(found.p),
                ],
            ));
        }
        result.push(cases_table(cx, &pairs, true));
        result.push(statistics_table(cx, &pairs, true));
        result.push(tests.build());
        Ok(result)
    }
}

/// The distinct values of a complete sample, in increasing order.
fn distinct_sorted(values: &[f64]) -> Vec<f64> {
    let mut distinct: Vec<f64> = values.to_vec();
    distinct.sort_unstable_by(|a, b| a.total_cmp(b));
    distinct.dedup();
    distinct
}

fn reason_dichotomy() -> Words {
    w(
        "variabel kedua harus memiliki tepat dua nilai berbeda",
        "the second variable must have exactly two distinct values",
    )
}

/// Mean and standard deviation of `continuous` over the cases whose `dichotomy` equals
/// `level`; the standard deviation is `NaN` for fewer than two cases.
fn level_stats(continuous: &[f64], dichotomy: &[f64], level: f64) -> (usize, f64, f64) {
    let inside: Vec<f64> = continuous
        .iter()
        .zip(dichotomy)
        .filter(|(_, group)| **group == level)
        .map(|(value, _)| *value)
        .collect();
    let n = inside.len();
    if n == 0 {
        return (0, f64::NAN, f64::NAN);
    }
    let mean = inside.iter().sum::<f64>() / n as f64;
    let sd = if n >= 2 {
        let ss: f64 = inside.iter().map(|x| (x - mean) * (x - mean)).sum();
        (ss / ((n - 1) as f64)).sqrt()
    } else {
        f64::NAN
    };
    (n, mean, sd)
}

struct PointBiserialMethod;

impl Method for PointBiserialMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.point_biserial",
            "Korelasi point-biserial",
            "Point-biserial correlation",
        ))
        .with_description(
            "Korelasi Pearson antara variabel kontinu pertama dan variabel dikotomi kedua, \
             dengan rata-rata kedua kelompok, uji t dua sisi, dan interval Fisher.",
            "The Pearson correlation of the continuous first variable with the dichotomous \
             second variable, with both group means, a two-sided t test, and a Fisher \
             interval.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "SciPy 1.17.1 manual pointbiserialr: r, t and p recomputed from the raw cases; group means checked against the cases",
            ],
        )
        .with_reference(gupta_1960())
        .with_reference(cohen_1988())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, false)?;
        let level = level(request);
        let outside = alpha(level);
        let [lower, upper] = limit_columns(level, 3);
        // First pass: the coefficients and the group statistics of every pair.
        let mut outcomes = Vec::with_capacity(pairs.len());
        for pair in &pairs {
            let found = pearson(pair.first(), pair.second());
            let distinct = distinct_sorted(pair.second());
            let blocked = if pair.weighted {
                Some(reason_weighted())
            } else if pair.n() < 2 {
                Some(reason_few())
            } else if distinct.len() != 2 {
                Some(reason_dichotomy())
            } else if found.r.is_nan() {
                Some(reason_constant())
            } else {
                None
            };
            let stats: Vec<(f64, usize, f64, f64)> = distinct
                .iter()
                .map(|&value| {
                    let (n, mean, sd) = level_stats(pair.first(), pair.second(), value);
                    (value, n, mean, sd)
                })
                .collect();
            outcomes.push((found, blocked, stats));
        }
        let decimals = decimals_for(
            outcomes
                .iter()
                .flat_map(|(_, _, stats)| stats.iter().map(|(_, _, mean, sd)| [mean, sd]))
                .flatten()
                .copied()
                .filter(|value| value.is_finite()),
        )
        .max(3);
        let mut tests = table(
            "tests",
            w("Korelasi point-biserial", "Point-biserial correlation"),
            &pair_lead(cx, false),
        )
        .column(Column::num("r", w("r", "r"), 3).bounded())
        .column(lower)
        .column(upper)
        .column(Column::num("t", w("t", "t"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Variabel kedua harus dikotomi dengan tepat dua nilai berbeda; kelompoknya \
             urut menaik. t dan db sama dengan uji t dua sampel gabungan. Intervalnya \
             memakai transformasi Fisher-z dan memerlukan sedikitnya empat kasus.",
            "The second variable must be dichotomous with exactly two distinct values; its \
             groups are in increasing order. t and df equal those of the pooled two-sample \
             t test. The interval uses the Fisher z transformation and needs at least \
             four cases.",
        ));
        let reason_fisher = w(
            "interval Fisher memerlukan sedikitnya empat kasus",
            "the Fisher interval needs at least four cases",
        );
        let reason_two = w(
            "diperlukan sedikitnya dua kasus dalam kelompok",
            "at least two cases in the group are needed",
        );
        let mut groups = table("groups", w("Kelompok", "Groups"), &pair_lead(cx, false))
            .column(Column::text("level", w("Tingkat", "Level")))
            .column(Column::int("n", w("N", "N")))
            .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
            .column(Column::num(
                "sd",
                w("Simpangan baku", "Std. deviation"),
                decimals,
            ));
        for (pair, (found, blocked, stats)) in pairs.iter().zip(&outcomes) {
            cx.check_cancelled()?;
            let (lo, hi) = if blocked.is_some() || pair.n() < 4 {
                (f64::NAN, f64::NAN)
            } else {
                fisher_interval(found.r, 1.0 / (pair.n() - 3) as f64, outside)
            };
            let bound = |value: f64| match blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if pair.n() < 4 => Cell::Undefined(reason_fisher.clone()),
                None => Cell::Number(value),
            };
            tests.row(row_of(
                pair,
                false,
                vec![
                    cell(found.r, blocked),
                    bound(lo),
                    bound(hi),
                    cell(found.t, blocked),
                    cell(found.df, blocked),
                    cell(found.p, blocked),
                ],
            ));
            let group_blocked = pair.weighted.then(reason_weighted);
            if stats.len() == 2 {
                for (value, n, mean, sd) in stats {
                    let sd_cell = match (&group_blocked, *sd) {
                        (Some(reason), _) => Cell::Undefined(reason.clone()),
                        (_, sd) if sd.is_nan() => Cell::Undefined(reason_two.clone()),
                        (_, sd) => Cell::Number(sd),
                    };
                    groups.row(row_of(
                        pair,
                        false,
                        vec![
                            Words::same(&scalar(&Scalar::Number(*value))).into(),
                            Cell::Number(*n as f64),
                            cell(*mean, &group_blocked),
                            sd_cell,
                        ],
                    ));
                }
            } else {
                let reason = blocked.clone().unwrap_or_else(reason_dichotomy);
                let missing = Cell::Undefined(reason.clone());
                groups.row(row_of(
                    pair,
                    false,
                    vec![
                        Cell::Undefined(reason),
                        missing.clone(),
                        missing.clone(),
                        missing,
                    ],
                ));
            }
        }
        result.push(cases_table(cx, &pairs, false));
        result.push(statistics_table(cx, &pairs, false));
        result.push(groups.build());
        result.push(tests.build());
        Ok(result)
    }
}

fn reason_two_each() -> Words {
    w(
        "kedua variabel harus memiliki tepat dua nilai berbeda",
        "each variable must have exactly two distinct values",
    )
}

fn reason_too_many_categories() -> Words {
    w(
        "terlalu banyak nilai berbeda untuk tabel kontingensi (paling banyak 20 kategori)",
        "too many distinct values for a contingency table (at most 20 categories)",
    )
}

fn reason_standard_error() -> Words {
    w(
        "galat baku tidak tersedia pada batas parameter",
        "standard error unavailable at the parameter boundary",
    )
}

/// The contingency table of two complete samples over their distinct values.
fn contingency(
    first: &[f64],
    categories_first: &[f64],
    second: &[f64],
    categories_second: &[f64],
) -> Vec<Vec<f64>> {
    let mut counts = vec![vec![0.0; categories_second.len()]; categories_first.len()];
    let index = |categories: &[f64], value: f64| {
        categories
            .binary_search_by(|probe| probe.total_cmp(&value))
            .unwrap_or_else(|at| at.min(categories.len() - 1))
    };
    for (x, y) in first.iter().zip(second) {
        counts[index(categories_first, *x)][index(categories_second, *y)] += 1.0;
    }
    counts
}

/// The shared run of the polychoric and tetrachoric methods: pairs, cases, statistics,
/// and the two-step maximum-likelihood estimate with its Wald interval.
fn run_ordinal(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
    dichotomous: bool,
) -> Result<MethodResult, EngineError> {
    let mut result = result_of(descriptor);
    let pairs = build_pairs(cx, &mut result, request, false)?;
    let level = level(request);
    let outside = alpha(level);
    let [lower, upper] = limit_columns(level, 3);
    let title = if dichotomous {
        w("Korelasi tetrakhorik", "Tetrachoric correlation")
    } else {
        w("Korelasi polikhorik", "Polychoric correlation")
    };
    let mut tests = table("tests", title, &pair_lead(cx, false))
        .column(Column::num("rho", w("rho", "rho"), 3).bounded())
        .column(Column::num("se", w("Galat baku", "Std. error"), 3))
        .column(lower)
        .column(upper)
        .column(Column::num("z", w("z", "z"), 3))
        .column(Column::p("p", w("p", "p")))
        .column(Column::num(
            "loglik",
            w("Log-likelihood", "Log-likelihood"),
            3,
        ));
    tests.note(w(
        "Ambang kategori berasal dari proporsi marginal lewat invers normal; rho \
         memaksimalkan likelihood profil atas probabilitas persegi panjang normal \
         bivariat. Sel kosong tidak menyumbang. Intervalnya Wald pada skala rho dengan \
         galat baku informasi teramati, terpotong ke [-1, 1].",
        "Category thresholds come from the marginal proportions through the inverse \
         normal; rho maximizes the profile likelihood over bivariate-normal rectangle \
         probabilities. Empty cells do not contribute. The interval is Wald on the rho \
         scale with the observed-information standard error, clipped to [-1, 1].",
    ));
    for pair in &pairs {
        cx.check_cancelled()?;
        let categories_first = distinct_sorted(pair.first());
        let categories_second = distinct_sorted(pair.second());
        let mut blocked = if pair.weighted {
            Some(reason_weighted())
        } else if pair.n() < 2 {
            Some(reason_few())
        } else if dichotomous && (categories_first.len() != 2 || categories_second.len() != 2) {
            Some(reason_two_each())
        } else if categories_first.len() > MAX_CATEGORIES
            || categories_second.len() > MAX_CATEGORIES
        {
            Some(reason_too_many_categories())
        } else {
            None
        };
        let found = if blocked.is_none() {
            let counts = contingency(
                pair.first(),
                &categories_first,
                pair.second(),
                &categories_second,
            );
            let estimate = ordinal_correlation(&counts);
            if estimate.rho.is_nan() {
                blocked = Some(reason_constant());
            }
            estimate
        } else {
            Ordinal {
                rho: f64::NAN,
                se: f64::NAN,
                loglik: f64::NAN,
            }
        };
        let se_ok = found.se.is_finite() && found.se > 0.0;
        let reach = if se_ok {
            Normal::standard().upper_quantile(outside / 2.0) * found.se
        } else {
            f64::NAN
        };
        let reason_se = reason_standard_error();
        let measured = |value: f64| match &blocked {
            Some(reason) => Cell::Undefined(reason.clone()),
            None if value.is_nan() => Cell::Undefined(reason_se.clone()),
            None => Cell::Number(value),
        };
        let z_statistic = if se_ok {
            found.rho / found.se
        } else {
            f64::NAN
        };
        let p_value = if se_ok {
            2.0 * Normal::standard().sf(z_statistic.abs())
        } else {
            f64::NAN
        };
        tests.row(row_of(
            pair,
            false,
            vec![
                cell(found.rho, &blocked),
                measured(found.se),
                measured((found.rho - reach).clamp(-1.0, 1.0)),
                measured((found.rho + reach).clamp(-1.0, 1.0)),
                measured(z_statistic),
                measured(p_value),
                cell(found.loglik, &blocked),
            ],
        ));
    }
    result.push(cases_table(cx, &pairs, false));
    result.push(statistics_table(cx, &pairs, false));
    result.push(tests.build());
    Ok(result)
}

struct PolychoricMethod;

impl Method for PolychoricMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.polychoric",
            "Korelasi polikhorik",
            "Polychoric correlation",
        ))
        .with_description(
            "Mengestimasi korelasi dua variabel laten normal dari tabel kontingensi \
             ordinal keduanya dengan likelihood maksimum dua-tahap, lengkap dengan \
             galat baku dan interval Wald.",
            "Estimates the correlation of two latent normal variables from their ordinal \
             contingency table by two-step maximum likelihood, with a standard error and \
             a Wald interval.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Two-step ML recomputed independently with SciPy 1.17.1 (bounded profile-likelihood optimization over bivariate-normal rectangle probabilities)",
            ],
        )
        .with_reference(olsson_1979())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_ordinal(cx, request, self.descriptor(), false)
    }
}

struct TetrachoricMethod;

impl Method for TetrachoricMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.tetrachoric",
            "Korelasi tetrakhorik",
            "Tetrachoric correlation",
        ))
        .with_description(
            "Mengestimasi korelasi dua variabel laten normal dari tabel 2x2 keduanya \
             dengan likelihood maksimum dua-tahap, lengkap dengan galat baku dan \
             interval Wald.",
            "Estimates the correlation of two latent normal variables from their two-by-two \
             table by two-step maximum likelihood, with a standard error and a Wald \
             interval.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Two-by-two case of the polychoric two-step ML, recomputed independently with SciPy 1.17.1",
            ],
        )
        .with_reference(olsson_1979())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_ordinal(cx, request, self.descriptor(), true)
    }
}

fn reason_zero_error() -> Words {
    w(
        "ragam galat nol; koefisiennya tidak terdefinisi",
        "zero error variance; the coefficient is undefined",
    )
}

fn reason_unavailable() -> Words {
    w("tidak tersedia", "unavailable")
}

fn validate_icc(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let names = request.role(RATERS);
    let mut report = check_numeric(cx, names, RATERS);
    if names.len() < 2 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya dua variabel penilai",
                "at least two rater variables are needed",
            )
            .with_slot(RATERS),
        );
    }
    for (position, name) in names.iter().enumerate() {
        if names[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel penilai \"{name}\" muncul lebih dari satu kali."),
                    format!("Rater variable \"{name}\" appears more than once."),
                )
                .with_slot(RATERS)
                .with_column(name),
            );
        }
    }
    report
}

struct IccMethod;

impl Method for IccMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.corr.icc",
            "Korelasi intraclass",
            "Intraclass correlation",
        )
        .with_slot(numeric_slot(RATERS, "Penilai", "Raters"))
        .with_description(
            "Korelasi intraclass subjek-subjek yang dinilai beberapa penilai dari tabel \
             subjek x penilai: keenam bentuk Shrout-Fleiss dan McGraw-Wong dengan uji F \
             dan interval F.",
            "The intraclass correlation of subjects rated by several raters from the \
             subjects-by-raters table: all six Shrout-Fleiss and McGraw-Wong forms with \
             F tests and F intervals.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(
            OptionSpec::choice(
                "model",
                "Model",
                "Model",
                &["one_way", "two_way_random", "two_way_mixed"],
                "two_way_random",
            ),
        )
        .with_option(
            OptionSpec::choice(
                "measure",
                "Pengukuran",
                "Measurement",
                &["single", "average"],
                "single",
            ),
        )
        .with_option(
            OptionSpec::choice(
                "definition",
                "Definisi",
                "Definition",
                &["absolute", "consistency"],
                "absolute",
            ),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "All six forms and McGraw-Wong intervals recomputed with pingouin 0.7.0 intraclass_corr; mean squares from the two-way decomposition checked by hand",
            ],
        )
        .with_reference(shrout_fleiss_1979())
        .with_reference(mcgraw_wong_1996())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_icc(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let level = level(request);
        let outside = alpha(level);
        let model = request.option_str("model").unwrap_or("two_way_random");
        let measure = request.option_str("measure").unwrap_or("single");
        let definition = request.option_str("definition").unwrap_or("absolute");
        let names: Vec<String> = request.role(RATERS).to_vec();
        let split_groups = groups(cx, &mut result);
        let lead = split_columns(&cx.data);
        // First pass: the complete subjects-by-raters table of every split group.
        struct Outcome {
            lead: Vec<Cell>,
            analysis: coefficients::Icc,
            intervals: IccIntervals,
            blocked: Option<Words>,
            missing: f64,
        }
        let mut outcomes = Vec::with_capacity(split_groups.len());
        for (index, group) in split_groups.iter().enumerate() {
            cx.progress((70 * index / split_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let complete = group.complete(&names)?;
            let mut columns = Vec::with_capacity(names.len());
            for name in &names {
                columns.push(group.values(name, |_| true, |row| complete[row])?);
            }
            let weighted = columns.first().is_some_and(|values| {
                values
                    .weights
                    .as_ref()
                    .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
            });
            let subjects = columns.first().map_or(0, |values| values.values.len());
            let rows: Vec<Vec<f64>> = (0..subjects)
                .map(|i| columns.iter().map(|values| values.values[i]).collect())
                .collect();
            let analysis = icc_analysis(&rows);
            let blocked = if weighted {
                Some(reason_weighted())
            } else if subjects < 2 {
                Some(reason_few())
            } else {
                None
            };
            outcomes.push(Outcome {
                lead: split_cells(&group.split),
                intervals: icc_intervals(&analysis, outside),
                analysis,
                blocked,
                missing: (group.data.n_rows() - subjects) as f64,
            });
        }
        let decimals = decimals_for(
            outcomes
                .iter()
                .flat_map(|outcome| {
                    [
                        outcome.analysis.ss_subjects,
                        outcome.analysis.ss_raters,
                        outcome.analysis.ss_error,
                        outcome.analysis.ss_within,
                        outcome.analysis.ms_subjects,
                        outcome.analysis.ms_raters,
                        outcome.analysis.ms_error,
                        outcome.analysis.ms_within,
                    ]
                })
                .filter(|value| value.is_finite()),
        )
        .max(3);
        let one_way_model = model == "one_way";
        let mut cases = table("cases", w("Kasus", "Cases"), &lead)
            .column(Column::int("subjects", w("Subjek", "Subjects")))
            .column(Column::int("raters", w("Penilai", "Raters")))
            .column(Column::int("missing", w("Hilang", "Missing")));
        let mut anova = table(
            "anova",
            w("Analisis varians", "Analysis of variance"),
            &lead,
        )
        .column(Column::text("source", w("Sumber", "Source")))
        .column(Column::num("ss", w("JK", "SS"), decimals))
        .column(Column::int("df", w("db", "df")))
        .column(Column::num("ms", w("RK", "MS"), decimals))
        .column(Column::num("f", w("F", "F"), 3))
        .column(Column::p("p", w("p", "p")));
        anova.note(w(
            "Penguraian sesuai model terpilih. Kasus lengkap pada semua penilai yang \
             dipakai; bobot kasus tidak didukung.",
            "The decomposition of the selected model. Cases complete on every rater are \
             used; case weights are not supported.",
        ));
        let [lower, upper] = limit_columns(level, 3);
        let mut forms = table("forms", w("Bentuk ICC", "ICC forms"), &lead)
            .column(Column::text("form", w("Bentuk", "Form")))
            .column(Column::num("icc", w("ICC", "ICC"), 3))
            .column(lower.clone())
            .column(upper.clone());
        forms.note(w(
            "Keenam bentuk Shrout-Fleiss/McGraw-Wong dari tabel lengkap subjek x penilai; \
             bentuk andalan mengikuti opsi Model, Pengukuran, dan Definisi.",
            "All six Shrout-Fleiss/McGraw-Wong forms of the complete subjects-by-raters \
             table; the headline form follows the Model, Measurement, and Definition \
             options.",
        ));
        let mut tests = table(
            "tests",
            w("Korelasi intraclass", "Intraclass correlation"),
            &lead,
        )
        .column(Column::text("form", w("Bentuk", "Form")))
        .column(Column::num("icc", w("ICC", "ICC"), 3))
        .column(lower)
        .column(upper)
        .column(Column::num("f", w("F", "F"), 3))
        .column(Column::int("df1", w("db1", "df1")))
        .column(Column::int("df2", w("db2", "df2")))
        .column(Column::p("p", w("p", "p")));
        let reason_zero = reason_zero_error();
        let reason_none = reason_unavailable();
        let reason_mixed = w(
            "kesepakatan mutlak memerlukan penilai acak; pilih model two_way_random",
            "absolute agreement needs random raters; choose the two_way_random model",
        );
        for outcome in &outcomes {
            let a = &outcome.analysis;
            let (n, k) = (a.subjects as f64, a.raters as f64);
            cases.row(
                outcome
                    .lead
                    .iter()
                    .cloned()
                    .chain([
                        Cell::Number(a.subjects as f64),
                        Cell::Number(a.raters as f64),
                        Cell::Number(outcome.missing),
                    ])
                    .collect(),
            );
            let source_row = |source: Words, ss: f64, df: f64, ms: f64, f: f64, p: f64| {
                outcome
                    .lead
                    .iter()
                    .cloned()
                    .chain([
                        source.into(),
                        cell(ss, &outcome.blocked),
                        cell(df, &outcome.blocked),
                        cell(ms, &outcome.blocked),
                        cell(f, &outcome.blocked),
                        cell(p, &outcome.blocked),
                    ])
                    .collect::<Vec<Cell>>()
            };
            if one_way_model {
                anova.row(source_row(
                    w("Subjek", "Subjects"),
                    a.ss_subjects,
                    n - 1.0,
                    a.ms_subjects,
                    a.f_one_way,
                    a.p_one_way,
                ));
                let within = outcome
                    .lead
                    .iter()
                    .cloned()
                    .chain([
                        w("Dalam subjek", "Within subjects").into(),
                        cell(a.ss_within, &outcome.blocked),
                        cell(n * (k - 1.0), &outcome.blocked),
                        cell(a.ms_within, &outcome.blocked),
                        Cell::Blank,
                        Cell::Blank,
                    ])
                    .collect();
                anova.row(within);
            } else {
                anova.row(source_row(
                    w("Subjek", "Subjects"),
                    a.ss_subjects,
                    n - 1.0,
                    a.ms_subjects,
                    a.f_two_way,
                    a.p_two_way,
                ));
                let f_raters = if a.ms_error == 0.0 {
                    f64::NAN
                } else {
                    a.ms_raters / a.ms_error
                };
                let p_raters = FisherF::new(k - 1.0, (n - 1.0) * (k - 1.0))
                    .map_or(f64::NAN, |law| law.sf(f_raters));
                let raters_blocked = match &outcome.blocked {
                    Some(reason) => Some(reason.clone()),
                    None if a.ms_error <= 0.0 => Some(reason_zero.clone()),
                    None => None,
                };
                anova.row(
                    outcome
                        .lead
                        .iter()
                        .cloned()
                        .chain([
                            w("Penilai", "Raters").into(),
                            cell(a.ss_raters, &outcome.blocked),
                            cell(k - 1.0, &outcome.blocked),
                            cell(a.ms_raters, &outcome.blocked),
                            cell(f_raters, &raters_blocked),
                            cell(p_raters, &raters_blocked),
                        ])
                        .collect::<Vec<Cell>>(),
                );
                let residual = outcome
                    .lead
                    .iter()
                    .cloned()
                    .chain([
                        w("Residu", "Residual").into(),
                        cell(a.ss_error, &outcome.blocked),
                        cell((n - 1.0) * (k - 1.0), &outcome.blocked),
                        cell(a.ms_error, &outcome.blocked),
                        Cell::Blank,
                        Cell::Blank,
                    ])
                    .collect();
                anova.row(residual);
            }
            // (label, value, interval, one-way form?) for the six forms, in display order.
            let iv = &outcome.intervals;
            let six: [(&str, f64, (f64, f64), bool); 6] = [
                ("ICC(1,1)", a.one_single, iv.one_single, true),
                ("ICC(A,1)", a.abs_single, iv.abs_single, false),
                ("ICC(C,1)", a.cons_single, iv.cons_single, false),
                ("ICC(1,k)", a.one_average, iv.one_average, true),
                ("ICC(A,k)", a.abs_average, iv.abs_average, false),
                ("ICC(C,k)", a.cons_average, iv.cons_average, false),
            ];
            for (label, value, (lo, hi), one_way_form) in six {
                let form_blocked = match &outcome.blocked {
                    Some(reason) => Some(reason.clone()),
                    None if one_way_form && a.ms_within <= 0.0 => Some(reason_zero.clone()),
                    None if !one_way_form && a.ms_error <= 0.0 => Some(reason_zero.clone()),
                    None => None,
                };
                let bound = |bound: f64| match &form_blocked {
                    Some(reason) => Cell::Undefined(reason.clone()),
                    None if bound.is_nan() => Cell::Undefined(reason_none.clone()),
                    None => Cell::Number(bound),
                };
                forms.row(
                    outcome
                        .lead
                        .iter()
                        .cloned()
                        .chain([
                            Words::same(label).into(),
                            cell(value, &form_blocked),
                            bound(lo),
                            bound(hi),
                        ])
                        .collect(),
                );
            }
            // The headline form selected by the options.
            let (label, value, bounds, f_stat, p_value, df2, one_way_form) =
                match (model, measure, definition) {
                    ("one_way", "average", _) => (
                        "ICC(1,k)",
                        a.one_average,
                        iv.one_average,
                        a.f_one_way,
                        a.p_one_way,
                        n * (k - 1.0),
                        true,
                    ),
                    ("one_way", _, _) => (
                        "ICC(1,1)",
                        a.one_single,
                        iv.one_single,
                        a.f_one_way,
                        a.p_one_way,
                        n * (k - 1.0),
                        true,
                    ),
                    ("two_way_mixed", "average", "consistency") => (
                        "ICC(3,k)",
                        a.cons_average,
                        iv.cons_average,
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    ("two_way_mixed", _, "consistency") => (
                        "ICC(3,1)",
                        a.cons_single,
                        iv.cons_single,
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    ("two_way_mixed", "average", _) => (
                        "ICC(3,k)",
                        f64::NAN,
                        (f64::NAN, f64::NAN),
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    ("two_way_mixed", _, _) => (
                        "ICC(3,1)",
                        f64::NAN,
                        (f64::NAN, f64::NAN),
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    (_, "average", "consistency") => (
                        "ICC(C,k)",
                        a.cons_average,
                        iv.cons_average,
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    (_, _, "consistency") => (
                        "ICC(C,1)",
                        a.cons_single,
                        iv.cons_single,
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    (_, "average", _) => (
                        "ICC(A,k)",
                        a.abs_average,
                        iv.abs_average,
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                    _ => (
                        "ICC(A,1)",
                        a.abs_single,
                        iv.abs_single,
                        a.f_two_way,
                        a.p_two_way,
                        (n - 1.0) * (k - 1.0),
                        false,
                    ),
                };
            let mixed_absolute = model == "two_way_mixed" && definition != "consistency";
            let headline_blocked = match &outcome.blocked {
                Some(reason) => Some(reason.clone()),
                None if mixed_absolute => Some(reason_mixed.clone()),
                None if one_way_form && a.ms_within <= 0.0 => Some(reason_zero.clone()),
                None if !one_way_form && a.ms_error <= 0.0 => Some(reason_zero.clone()),
                None => None,
            };
            let headline_bound = |bound: f64| match &headline_blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if bound.is_nan() => Cell::Undefined(reason_none.clone()),
                None => Cell::Number(bound),
            };
            tests.row(
                outcome
                    .lead
                    .iter()
                    .cloned()
                    .chain([
                        Words::same(label).into(),
                        cell(value, &headline_blocked),
                        headline_bound(bounds.0),
                        headline_bound(bounds.1),
                        cell(f_stat, &outcome.blocked),
                        cell(n - 1.0, &outcome.blocked),
                        cell(df2, &outcome.blocked),
                        cell(p_value, &outcome.blocked),
                    ])
                    .collect(),
            );
        }
        result.push(cases.build());
        result.push(anova.build());
        result.push(forms.build());
        result.push(tests.build());
        Ok(result)
    }
}

fn reason_means_constant() -> Words {
    w(
        "rata-rata pasangan konstan; slope tidak terdefinisi",
        "constant pair means; the slope is undefined",
    )
}

fn reason_trend() -> Words {
    w(
        "diperlukan sedikitnya tiga kasus untuk regresi slope",
        "the slope regression needs at least three cases",
    )
}

struct BlandAltmanMethod;

impl Method for BlandAltmanMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.bland_altman",
            "Kesepakatan Bland–Altman",
            "Bland–Altman agreement",
        ))
        .with_description(
            "Kesepakatan dua metode pengukuran: bias rata-rata, simpangan baku perbedaan, \
             batas kesepakatan 95% beserta intervalnya, dan regresi perbedaan atas \
             rata-rata.",
            "Agreement of two measurement methods: mean bias, standard deviation of the \
             differences, 95% limits of agreement with their intervals, and the regression \
             of differences on means.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Bias, limits of agreement and their intervals recomputed with SciPy 1.17.1 (Student t critical values); proportional-bias slope from the OLS fit of differences on means",
            ],
        )
        .with_reference(bland_altman_1986())
        .with_reference(bland_altman_1999())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_bivariate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        const AGREEMENT: f64 = 1.96;
        const MAX_PLOTS: usize = 12;
        let mut result = result_of(self.descriptor());
        let pairs = build_pairs(cx, &mut result, request, false)?;
        let level = level(request);
        let drawn = request.option_bool("charts") != Some(false);
        if drawn && pairs.len() > MAX_PLOTS {
            result.warn(
                "W_CHARTS_OMITTED",
                "Diagram Bland-Altman hanya dibuat untuk paling banyak 12 pasangan.",
                "Bland-Altman plots are only drawn for at most 12 pairs.",
            );
        }
        struct Outcome {
            means: Vec<f64>,
            diffs: Vec<f64>,
            bias: f64,
            sd: f64,
            loa_lo: f64,
            loa_hi: f64,
            slope: f64,
            se_slope: f64,
            t_slope: f64,
            p_slope: f64,
            df_slope: f64,
            blocked: Option<Words>,
            slope_blocked: Option<Words>,
        }
        let mut outcomes = Vec::with_capacity(pairs.len());
        for pair in &pairs {
            let diffs: Vec<f64> = pair
                .first()
                .iter()
                .zip(pair.second())
                .map(|(first, second)| second - first)
                .collect();
            let means: Vec<f64> = pair
                .first()
                .iter()
                .zip(pair.second())
                .map(|(first, second)| 0.5 * (first + second))
                .collect();
            let n = pair.n();
            let blocked = if pair.weighted {
                Some(reason_weighted())
            } else if n < 2 {
                Some(reason_few())
            } else {
                None
            };
            let bias = if n > 0 {
                diffs.iter().sum::<f64>() / n as f64
            } else {
                f64::NAN
            };
            let sd = if n >= 2 {
                let ss: f64 = diffs.iter().map(|d| (d - bias) * (d - bias)).sum();
                (ss / ((n - 1) as f64)).sqrt()
            } else {
                f64::NAN
            };
            let centre_mean = if n > 0 {
                means.iter().sum::<f64>() / n as f64
            } else {
                f64::NAN
            };
            let sxx: f64 = means
                .iter()
                .map(|m| (m - centre_mean) * (m - centre_mean))
                .sum();
            let sxy: f64 = means
                .iter()
                .zip(&diffs)
                .map(|(m, d)| (m - centre_mean) * (d - bias))
                .sum();
            let slope_blocked = match &blocked {
                Some(reason) => Some(reason.clone()),
                None if sxx <= 0.0 => Some(reason_means_constant()),
                None => None,
            };
            let slope = if sxx > 0.0 { sxy / sxx } else { f64::NAN };
            let df_slope = n as f64 - 2.0;
            let sse: f64 = diffs
                .iter()
                .zip(&means)
                .map(|(d, m)| {
                    let fitted = bias + slope * (m - centre_mean);
                    (d - fitted) * (d - fitted)
                })
                .sum();
            let se_slope = if df_slope > 0.0 && sxx > 0.0 {
                (sse / df_slope / sxx).sqrt()
            } else {
                f64::NAN
            };
            let t_slope = slope / se_slope;
            let p_slope = StudentT::new(df_slope).map_or(f64::NAN, |law| law.two_sided(t_slope));
            outcomes.push(Outcome {
                means,
                diffs,
                bias,
                sd,
                loa_lo: bias - AGREEMENT * sd,
                loa_hi: bias + AGREEMENT * sd,
                slope,
                se_slope,
                t_slope,
                p_slope,
                df_slope,
                blocked,
                slope_blocked,
            });
        }
        let decimals = decimals_for(
            outcomes
                .iter()
                .flat_map(|outcome| [outcome.bias, outcome.sd, outcome.loa_lo, outcome.loa_hi])
                .filter(|value| value.is_finite()),
        )
        .max(3);
        let slope_decimals = decimals_for(
            outcomes
                .iter()
                .flat_map(|outcome| [outcome.slope, outcome.se_slope])
                .filter(|value| value.is_finite()),
        )
        .max(3);
        let [lower, upper] = limit_columns(level, decimals);
        let mut agreement = table(
            "agreement",
            w("Kesepakatan Bland–Altman", "Bland–Altman agreement"),
            &pair_lead(cx, false),
        )
        .column(Column::text("measure", w("Ukuran", "Measure")))
        .column(Column::num("value", w("Nilai", "Value"), decimals))
        .column(lower)
        .column(upper);
        agreement.note(w(
            "Perbedaan adalah variabel kedua dikurangi variabel pertama. Batas \
             kesepakatan adalah bias ± 1,96 kali simpangan baku perbedaan; interval \
             batas memakai galat baku akar(3) kali simpangan baku dibagi akar(n).",
            "The difference is the second variable minus the first. The limits of \
             agreement are the bias ± 1.96 standard deviations of the differences; the \
             limit intervals use the standard error root(3) times the standard deviation \
             over root(n).",
        ));
        let mut trend = table(
            "trend",
            w("Bias proporsional", "Proportional bias"),
            &pair_lead(cx, false),
        )
        .column(Column::num("slope", w("Slope", "Slope"), slope_decimals))
        .column(Column::num(
            "se_slope",
            w("Galat baku slope", "Slope std. error"),
            slope_decimals,
        ))
        .column(Column::num("t", w("t", "t"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        trend.note(w(
            "Regresi OLS perbedaan atas rata-rata pasangan; slope yang jauh dari nol \
             menandakan bias proporsional.",
            "The OLS regression of the differences on the pair means; a slope far from \
             zero signals proportional bias.",
        ));
        let reason_trend = reason_trend();
        for (index, (pair, outcome)) in pairs.iter().zip(&outcomes).enumerate() {
            cx.check_cancelled()?;
            let n = pair.n() as f64;
            let df = n - 1.0;
            let se_loa = libm::sqrt(3.0) * outcome.sd / n.sqrt();
            let rows: [(Words, f64, (f64, f64)); 3] = [
                (
                    w("Bias rata-rata", "Mean bias"),
                    outcome.bias,
                    t_limits(outcome.bias, outcome.sd / n.sqrt(), df, level),
                ),
                (
                    w("Batas bawah kesepakatan", "Lower limit of agreement"),
                    outcome.loa_lo,
                    t_limits(outcome.loa_lo, se_loa, df, level),
                ),
                (
                    w("Batas atas kesepakatan", "Upper limit of agreement"),
                    outcome.loa_hi,
                    t_limits(outcome.loa_hi, se_loa, df, level),
                ),
            ];
            for (label, value, (lo, hi)) in rows {
                let bound = |bound: f64| match &outcome.blocked {
                    Some(reason) => Cell::Undefined(reason.clone()),
                    None if bound.is_nan() => Cell::Undefined(reason_unavailable()),
                    None => Cell::Number(bound),
                };
                agreement.row(row_of(
                    pair,
                    false,
                    vec![
                        label.into(),
                        cell(value, &outcome.blocked),
                        bound(lo),
                        bound(hi),
                    ],
                ));
            }
            let slope_bound = |value: f64| match &outcome.slope_blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if value.is_nan() => Cell::Undefined(reason_trend.clone()),
                None => Cell::Number(value),
            };
            trend.row(row_of(
                pair,
                false,
                vec![
                    cell(outcome.slope, &outcome.slope_blocked),
                    slope_bound(outcome.se_slope),
                    slope_bound(outcome.t_slope),
                    cell(outcome.df_slope, &outcome.blocked),
                    slope_bound(outcome.p_slope),
                ],
            ));
            if drawn && pairs.len() <= MAX_PLOTS && outcome.blocked.is_none() {
                let mut chart = ChartBuilder::new(
                    &format!("bland_altman_{}", index + 1),
                    ChartKind::Generic,
                    Words::new(
                        format!(
                            "Plot Bland–Altman: {} × {}",
                            pair.named[0].0.id, pair.named[1].0.id
                        ),
                        format!(
                            "Bland–Altman plot: {} × {}",
                            pair.named[0].0.en, pair.named[1].0.en
                        ),
                    ),
                    w("Rata-rata kedua metode", "Mean of the two methods"),
                    w("Perbedaan (kedua − pertama)", "Difference (second − first)"),
                );
                chart.series(Trace::points(
                    w("Kasus", "Cases"),
                    Positions::Numbers(&outcome.means),
                    &outcome.diffs,
                ));
                chart.horizontal(outcome.bias, w("Bias rata-rata", "Mean bias"));
                chart.horizontal(
                    outcome.loa_lo,
                    w("Batas bawah kesepakatan", "Lower limit of agreement"),
                );
                chart.horizontal(
                    outcome.loa_hi,
                    w("Batas atas kesepakatan", "Upper limit of agreement"),
                );
                result.push(chart.build());
            }
        }
        result.push(cases_table(cx, &pairs, false));
        result.push(statistics_table(cx, &pairs, false));
        result.push(agreement.build());
        result.push(trend.build());
        Ok(result)
    }
}

fn reason_singular() -> Words {
    w(
        "matriks korelasi singular; uji tidak terdefinisi",
        "singular correlation matrix; the test is undefined",
    )
}

fn reason_df_cases() -> Words {
    w(
        "kasus terlalu sedikit untuk jumlah variabel",
        "too few cases for the number of variables",
    )
}

fn reason_df_nonpositive() -> Words {
    w(
        "derajat bebas tidak positif",
        "non-positive degrees of freedom",
    )
}

fn validate_matrix(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let names = request.role(VARIABLES);
    let mut report = check_numeric(cx, names, VARIABLES);
    if names.len() < 2 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya dua variabel",
                "at least two variables are needed",
            )
            .with_slot(VARIABLES),
        );
    }
    for (position, name) in names.iter().enumerate() {
        if names[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" muncul lebih dari satu kali."),
                    format!("Variable \"{name}\" appears more than once."),
                )
                .with_slot(VARIABLES)
                .with_column(name),
            );
        }
    }
    report
}

struct CorrelationMatrixMethod;

impl Method for CorrelationMatrixMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.corr.correlation_matrix_tests",
            "Uji matriks korelasi",
            "Correlation matrix tests",
        )
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_description(
            "Uji sphericity Bartlett atas matriks korelasi beberapa variabel dari kasus \
             lengkap, dilengkapi matriksnya dan uji tiap pasangan.",
            "Bartlett's sphericity test of the correlation matrix of several variables \
             from complete cases, with the matrix itself and its pairwise tests.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Determinant, Bartlett statistic and pairwise tests recomputed with SciPy 1.17.1 (eigenvalues of the correlation matrix; chi-squared upper tail)",
            ],
        )
        .with_reference(bartlett_1954())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_matrix(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let names: Vec<String> = request.role(VARIABLES).to_vec();
        let p = names.len();
        let split_groups = groups(cx, &mut result);
        let lead = split_columns(&cx.data);
        struct Outcome {
            lead: Vec<Cell>,
            labels: Vec<Words>,
            matrix: Vec<Vec<f64>>,
            pairs: Vec<(usize, usize, Pearson)>,
            bartlett: Bartlett,
            n: usize,
            blocked: Option<Words>,
            pairs_blocked: Option<Words>,
        }
        let mut outcomes = Vec::with_capacity(split_groups.len());
        for (index, group) in split_groups.iter().enumerate() {
            cx.progress((70 * index / split_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let complete = group.complete(&names)?;
            let mut columns = Vec::with_capacity(p);
            for name in &names {
                columns.push(group.values(name, |_| true, |row| complete[row])?);
            }
            let weighted = columns.first().is_some_and(|values| {
                values
                    .weights
                    .as_ref()
                    .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
            });
            let n = columns.first().map_or(0, |values| values.values.len());
            let labels: Vec<Words> = names.iter().map(|name| variable(&cx.data, name)).collect();
            let mut matrix = vec![vec![0.0; p]; p];
            let mut pairs_found = Vec::new();
            for (i, column) in columns.iter().enumerate() {
                matrix[i][i] = 1.0;
                for (j, other) in columns.iter().enumerate().skip(i + 1) {
                    let found = pearson(&column.values, &other.values);
                    matrix[i][j] = found.r;
                    matrix[j][i] = found.r;
                    pairs_found.push((i, j, found));
                }
            }
            let constant = pairs_found.iter().any(|(_, _, found)| found.r.is_nan());
            let bartlett = if constant {
                Bartlett {
                    det: f64::NAN,
                    chi2: f64::NAN,
                    df: (p as f64) * ((p as f64) - 1.0) / 2.0,
                    p: f64::NAN,
                    min_eigenvalue: f64::NAN,
                }
            } else {
                bartlett_sphericity(&matrix, n)
            };
            let factor = (n as f64) - 1.0 - (2.0 * p as f64 + 5.0) / 6.0;
            let pairs_blocked = if weighted {
                Some(reason_weighted())
            } else if n < 2 {
                Some(reason_few())
            } else if constant {
                Some(reason_constant())
            } else {
                None
            };
            let blocked = match &pairs_blocked {
                Some(reason) => Some(reason.clone()),
                None if factor <= 0.0 => Some(reason_df_cases()),
                None if bartlett.chi2.is_nan() => Some(reason_singular()),
                None => None,
            };
            outcomes.push(Outcome {
                lead: split_cells(&group.split),
                labels,
                matrix,
                pairs: pairs_found,
                bartlett,
                n,
                blocked,
                pairs_blocked,
            });
        }
        let decimals = decimals_for(
            outcomes
                .iter()
                .flat_map(|outcome| [outcome.bartlett.det, outcome.bartlett.min_eigenvalue])
                .filter(|value| value.is_finite()),
        )
        .max(3);
        let level = level(request);
        let outside = alpha(level);
        let [ci_lower, ci_upper] = limit_columns(level, 3);
        let mut tests = table(
            "tests",
            w("Uji sphericity Bartlett", "Bartlett's sphericity test"),
            &lead,
        )
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("variables", w("Variabel", "Variables")))
        .column(Column::num("det", w("Determinan", "Determinant"), decimals))
        .column(Column::num(
            "eigen_min",
            w("Eigen terkecil", "Smallest eigenvalue"),
            decimals,
        ))
        .column(Column::num("chi2", w("Khi-kuadrat", "Chi-squared"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Kasus yang dipakai lengkap untuk semua variabel. Khi-kuadrat adalah \
             -(n - 1 - (2p + 5)/6) kali log determinan matriks korelasi; determinan nol \
             berarti singular.",
            "Cases are complete for all variables. The chi-squared statistic is \
             -(n - 1 - (2p + 5)/6) times the log determinant of the correlation matrix; \
             a zero determinant means singular.",
        ));
        let mut matrix_table = {
            let mut builder = table("matrix", w("Matriks korelasi", "Correlation matrix"), &lead)
                .column(Column::text("variable", w("Variabel", "Variable")));
            for (j, label) in outcomes
                .first()
                .map_or(&[][..], |first| &first.labels)
                .iter()
                .enumerate()
            {
                builder = builder.column(Column::num(
                    &format!("v{}", j + 1),
                    label.clone(),
                    3,
                ));
            }
            builder
        };
        matrix_table.note(w(
            "Korelasi Pearson antarvariabel pada kasus lengkap yang sama.",
            "Pearson correlations between the variables on the same complete cases.",
        ));
        let mut pairs_table = table("pairs", w("Uji pasangan", "Pairwise tests"), &lead)
            .column(Column::text(
                "first",
                w("Variabel pertama", "First variable"),
            ))
            .column(Column::text(
                "second",
                w("Variabel kedua", "Second variable"),
            ))
            .column(Column::num("r", w("r", "r"), 3).bounded())
            .column(ci_lower)
            .column(ci_upper)
            .column(Column::num("t", w("t", "t"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")));
        let reason_df = reason_df_nonpositive();
        let reason_fisher = w(
            "interval Fisher memerlukan sedikitnya empat kasus",
            "the Fisher interval needs at least four cases",
        );
        for outcome in &outcomes {
            let b = &outcome.bartlett;
            tests.row(
                outcome
                    .lead
                    .iter()
                    .cloned()
                    .chain([
                        Cell::Number(outcome.n as f64),
                        Cell::Number(p as f64),
                        cell(b.det, &outcome.blocked),
                        cell(b.min_eigenvalue, &outcome.blocked),
                        cell(b.chi2, &outcome.blocked),
                        Cell::Number(b.df),
                        cell(b.p, &outcome.blocked),
                    ])
                    .collect(),
            );
            for (i, label) in outcome.labels.iter().enumerate() {
                let mut row = outcome.lead.clone();
                row.push(label.clone().into());
                for (j, value) in outcome.matrix[i].iter().enumerate() {
                    row.push(if i == j {
                        Cell::Number(1.0)
                    } else if let Some(reason) = &outcome.pairs_blocked {
                        Cell::Undefined(reason.clone())
                    } else if value.is_nan() {
                        Cell::Undefined(reason_constant())
                    } else {
                        Cell::Number(*value)
                    });
                }
                matrix_table.row(row);
            }
            for (i, j, found) in &outcome.pairs {
                let statistic = |value: f64| match &outcome.pairs_blocked {
                    Some(reason) => Cell::Undefined(reason.clone()),
                    None if value.is_nan() => Cell::Undefined(reason_df.clone()),
                    None => Cell::Number(value),
                };
                let (lo, hi) = if outcome.pairs_blocked.is_none() && outcome.n >= 4 {
                    fisher_interval(found.r, 1.0 / (outcome.n - 3) as f64, outside)
                } else {
                    (f64::NAN, f64::NAN)
                };
                let bound = |value: f64| match &outcome.pairs_blocked {
                    Some(reason) => Cell::Undefined(reason.clone()),
                    None if outcome.n < 4 => Cell::Undefined(reason_fisher.clone()),
                    None => Cell::Number(value),
                };
                pairs_table.row(
                    outcome
                        .lead
                        .iter()
                        .cloned()
                        .chain([
                            outcome.labels[*i].clone().into(),
                            outcome.labels[*j].clone().into(),
                            cell(found.r, &outcome.pairs_blocked),
                            bound(lo),
                            bound(hi),
                            statistic(found.t),
                            Cell::Number(found.df),
                            statistic(found.p),
                        ])
                        .collect(),
                );
            }
        }
        result.push(tests.build());
        result.push(matrix_table.build());
        result.push(pairs_table.build());
        Ok(result)
    }
}

fn reason_levels() -> Words {
    w(
        "variabel kelompok harus memiliki tepat dua tingkat",
        "the group variable must have exactly two levels",
    )
}

fn reason_few_z() -> Words {
    w(
        "setiap kelompok memerlukan sedikitnya empat kasus lengkap",
        "each group needs at least four complete cases",
    )
}

fn reason_perfect() -> Words {
    w(
        "korelasi sempurna tidak memiliki transformasi Fisher-z berhingga",
        "a perfect correlation has no finite Fisher z",
    )
}

fn validate_compare(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(FIRST), FIRST);
    let second_report = check_numeric(cx, request.role(SECOND), SECOND);
    for issue in second_report.issues {
        report.push(issue);
    }
    let (firsts, seconds, group) = (
        request.role(FIRST),
        request.role(SECOND),
        request.role(GROUP),
    );
    if firsts.len() != 1 || seconds.len() != 1 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "tepat satu variabel pertama dan satu variabel kedua diperlukan",
                "exactly one first and one second variable are needed",
            )
            .with_slot(FIRST),
        );
    }
    if firsts.len() == 1 && seconds.len() == 1 && firsts[0] == seconds[0] {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                format!("Variabel \"{}\" dipakai untuk kedua peran.", seconds[0]),
                format!("Variable \"{}\" is used for both roles.", seconds[0]),
            )
            .with_slot(SECOND)
            .with_column(&seconds[0]),
        );
    }
    for name in group {
        check_categories(&cx.data, GROUP, name, 2, &mut report);
    }
    check_different(GROUP, firsts, group, &mut report);
    check_different(GROUP, seconds, group, &mut report);
    report
}

struct CompareCorrelationsMethod;

impl Method for CompareCorrelationsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        pair_slots(MethodDescriptor::new(
            "general.corr.compare_correlations",
            "Perbandingan korelasi",
            "Comparing correlations",
        ))
        .with_slot(category_slot(GROUP, "Kelompok", "Group"))
        .with_description(
            "Membandingkan korelasi Pearson dua variabel pada dua kelompok bebas dengan \
             uji perbedaan Fisher-z.",
            "Compares the Pearson correlation of two variables in two independent groups \
             with the Fisher z difference test.",
        )
        .with_profiles(&PROFILES)
        .with_option(level_option())
        .with_option(
            OptionSpec::choice(
                "alternative",
                "Alternatif",
                "Alternative",
                &["two_sided", "greater", "less"],
                "two_sided",
            ),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "Fisher-z difference recomputed with SciPy 1.17.1 (normal p-values; group correlations from the raw cases)",
            ],
        )
        .with_reference(cohen_1988())
        .with_reference(bonett_wright_2000())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_compare(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let level = level(request);
        let outside = alpha(level);
        let alternative = request.option_str("alternative").unwrap_or("two_sided");
        let [lower, upper] = limit_columns(level, 3);
        let lead = split_columns(&cx.data);
        let mut tests = table(
            "tests",
            w("Perbandingan korelasi", "Comparing correlations"),
            &lead,
        )
        .column(Column::text(
            "group_1",
            w("Kelompok pertama", "First group"),
        ))
        .column(Column::num("r_1", w("r1", "r1"), 3).bounded())
        .column(Column::int("n_1", w("N1", "N1")))
        .column(Column::text("group_2", w("Kelompok kedua", "Second group")))
        .column(Column::num("r_2", w("r2", "r2"), 3).bounded())
        .column(Column::int("n_2", w("N2", "N2")))
        .column(Column::num(
            "z_difference",
            w("Selisih Fisher-z", "Fisher-z difference"),
            3,
        ))
        .column(lower)
        .column(upper)
        .column(Column::num("z", w("Z", "Z"), 3))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Dua kelompok bebas dari variabel kelompok, urut menaik. Z adalah selisih \
             Fisher-z dibagi galat baku gabungannya; intervalnya untuk selisih Fisher-z.",
            "Two independent groups of the group variable, in increasing order. Z is the \
             Fisher-z difference over its combined standard error; the interval belongs \
             to the Fisher-z difference.",
        ));
        let (Some(group_name), Some(first_name), Some(second_name)) = (
            request.role(GROUP).first().cloned(),
            request.role(FIRST).first().cloned(),
            request.role(SECOND).first().cloned(),
        ) else {
            result.push(tests.build());
            return Ok(result);
        };
        let split_groups = groups(cx, &mut result);
        for (position, group) in split_groups.iter().enumerate() {
            cx.progress((70 * position / split_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let column = group
                .data
                .column(&group_name)
                .ok_or_else(|| unknown(&group_name))?;
            let categories = column.categorical();
            let complete_xy = group.complete(&[first_name.clone(), second_name.clone()])?;
            struct LevelData {
                name: Words,
                x: Vec<f64>,
                y: Vec<f64>,
            }
            let mut level_data = Vec::with_capacity(categories.levels.len());
            let mut weighted = false;
            for (index, level_value) in categories.levels.iter().enumerate() {
                let inside = |row: usize| categories.codes[row] == Some(index);
                let xs = group.values(&first_name, inside, |row| complete_xy[row])?;
                let ys = group.values(&second_name, inside, |row| complete_xy[row])?;
                weighted |= xs
                    .weights
                    .as_ref()
                    .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0));
                weighted |= ys
                    .weights
                    .as_ref()
                    .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0));
                level_data.push(LevelData {
                    name: level_name(level_value),
                    x: xs.values,
                    y: ys.values,
                });
            }
            let lead_cells = split_cells(&group.split);
            if level_data.len() != 2 {
                let reason = reason_levels();
                let first_label = level_data.first().map_or_else(
                    || Cell::Undefined(reason.clone()),
                    |data| data.name.clone().into(),
                );
                let absent = Cell::Undefined(reason);
                tests.row(
                    lead_cells
                        .into_iter()
                        .chain([
                            first_label,
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent.clone(),
                            absent,
                        ])
                        .collect(),
                );
                continue;
            }
            let (d1, d2) = (&level_data[0], &level_data[1]);
            let f1 = pearson(&d1.x, &d1.y);
            let f2 = pearson(&d2.x, &d2.y);
            let (n1, n2) = (d1.x.len(), d2.x.len());
            let r_blocked = |found_r: f64| {
                if weighted {
                    Some(reason_weighted())
                } else if found_r.is_nan() {
                    Some(reason_constant())
                } else {
                    None
                }
            };
            let (z1, z2) = (libm::atanh(f1.r), libm::atanh(f2.r));
            let diff = z1 - z2;
            let se_diff = if n1 > 3 && n2 > 3 {
                (1.0 / (n1 - 3) as f64 + 1.0 / (n2 - 3) as f64).sqrt()
            } else {
                f64::NAN
            };
            let diff_blocked = if weighted {
                Some(reason_weighted())
            } else if f1.r.is_nan() || f2.r.is_nan() {
                Some(reason_constant())
            } else if n1 < 4 || n2 < 4 {
                Some(reason_few_z())
            } else if !z1.is_finite() || !z2.is_finite() {
                Some(reason_perfect())
            } else {
                None
            };
            let reach = Normal::standard().upper_quantile(outside / 2.0) * se_diff;
            let z_statistic = diff / se_diff;
            let p_value = match alternative {
                "greater" => Normal::standard().sf(z_statistic),
                "less" => Normal::standard().sf(-z_statistic),
                _ => 2.0 * Normal::standard().sf(z_statistic.abs()),
            };
            let bound = |value: f64| match &diff_blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None => Cell::Number(value),
            };
            tests.row(
                lead_cells
                    .into_iter()
                    .chain([
                        d1.name.clone().into(),
                        cell(f1.r, &r_blocked(f1.r)),
                        Cell::Number(n1 as f64),
                        d2.name.clone().into(),
                        cell(f2.r, &r_blocked(f2.r)),
                        Cell::Number(n2 as f64),
                        cell(diff, &diff_blocked),
                        bound(diff - reach),
                        bound(diff + reach),
                        cell(z_statistic, &diff_blocked),
                        cell(p_value, &diff_blocked),
                    ])
                    .collect(),
            );
        }
        result.push(tests.build());
        Ok(result)
    }
}
