//! `general.corr`: correlation coefficients. Specification: `docs/literature/corr.md`.

mod coefficients;

pub use coefficients::{
    Kendall, Partial, Pearson, Spearman, kendall_tau_b, partial, pearson, spearman,
};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};
use stat_resample::{Bootstrap, Interval, Scheme, Streams, replicate};

use crate::descriptives::{Unit, limit_columns, no_values, table};
use crate::frame::{
    Values, alpha, check_numeric, groups, level, level_option, listwise, missing_option,
    numeric_slot, result_of, split_cells, split_columns, variable, w,
};
use coefficients::fisher_interval;

const FIRST: &str = "first";
const SECOND: &str = "second";
const CONTROLS: &str = "controls";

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
