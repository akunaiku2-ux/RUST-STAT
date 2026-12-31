//! `general.reliability`: internal-consistency coefficients of a scale. Specification:
//! `docs/literature/reliability.md`.

mod coefficients;

pub use coefficients::{Alpha, Omega, cronbach_alpha, mcdonald_omega};

pub(crate) use coefficients::{covariance, total};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Cholesky;
use stat_report::{Cell, Column, Words, decimals_for};
use stat_resample::{Bootstrap, Interval, Scheme, Streams, replicate};

use crate::descriptives::{limit_columns, no_values, table};
use crate::frame::{
    Values, alpha, check_numeric, groups, level, level_option, numeric_slot, result_of,
    split_cells, split_columns, variable, w,
};
use coefficients::{fit_one_factor, omega_of_covariance};

const ITEMS: &str = "items";

/// Resamples of the percentile bootstrap interval of omega.
const BOOTSTRAP_DRAWS: usize = 500;
/// The fewest finite replicates a bootstrap interval may rest on.
const BOOTSTRAP_MINIMUM: usize = 100;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(AlphaMethod);
    registry.register(OmegaMethod);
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

fn cronbach_1951() -> Reference {
    reference(
        "cronbach_1951",
        "Cronbach, L. J. (1951). Coefficient alpha and the internal structure of tests. \
         Psychometrika, 16, 297-334.",
        "10.1007/BF02310555",
        "Definisi alpha sebagai reliabilitas skor total.",
        "The definition of alpha as the reliability of the sum score.",
    )
}

fn feldt_1965() -> Reference {
    reference(
        "feldt_1965",
        "Feldt, L. S. (1965). The approximate sampling distribution of the \
         Kuder-Richardson reliability coefficient twenty. Psychometrika, 30, 357-370.",
        "10.1007/BF02289499",
        "Interval kepercayaan Feldt untuk alpha melalui distribusi F.",
        "The Feldt confidence interval for alpha through the F distribution.",
    )
}

fn mcneish_2018() -> Reference {
    reference(
        "mcneish_2018",
        "McNeish, D. (2018). Thanks coefficient alpha, we'll take it from here. \
         Psychological Methods, 23, 412-433.",
        "10.1037/met0000144",
        "Mengapa omega satu faktor lebih disukai daripada alpha untuk skor total.",
        "Why one-factor omega is preferred to alpha for a sum score.",
    )
}

fn kelley_2016() -> Reference {
    reference(
        "kelley_2016",
        "Kelley, K., & Pornprasertmanit, S. (2016). Confidence intervals for population \
         reliability coefficients: Evaluation of methods, recommendations, and software \
         for composite measures. Psychological Methods, 21, 69-92.",
        "10.1037/a0040086",
        "Omega dari model satu faktor yang diestimasi ML, dengan interval bootstrap.",
        "Omega from a maximum-likelihood one-factor model, with bootstrap intervals.",
    )
}

fn flora_2020() -> Reference {
    reference(
        "flora_2020",
        "Flora, D. B. (2020). Your coefficient alpha is probably wrong, but which \
         coefficient omega is right? A tutorial on using R to obtain better reliability \
         estimates. Advances in Methods and Practices in Psychological Science, 3, \
         484-501.",
        "10.1177/2515245920951747",
        "Bentuk omega yang tepat untuk skala unidimensional yang dijumlahkan.",
        "The appropriate form of omega for a unidimensional summed scale.",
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

fn reason_no_variance() -> Words {
    w(
        "skor total tidak memiliki variasi; koefisiennya tidak dapat dihitung",
        "the sum score has no variance; the coefficient cannot be computed",
    )
}

fn reason_constant() -> Words {
    w(
        "sebuah butir konstan; statistik ini tidak dapat dihitung",
        "an item is constant; this statistic cannot be computed",
    )
}

fn reason_feldt() -> Words {
    w(
        "interval Feldt tidak tersedia karena alpha tidak di bawah 1",
        "the Feldt interval is unavailable because alpha is not below 1",
    )
}

fn reason_alpha_deleted() -> Words {
    w(
        "alpha tanpa butir ini tidak terdefinisi karena hanya satu butir yang tersisa",
        "alpha without this item is undefined because only one item remains",
    )
}

fn reason_three_items() -> Words {
    w(
        "omega memerlukan sedikitnya tiga butir",
        "omega needs at least three items",
    )
}

fn reason_not_pd() -> Words {
    w(
        "matriks kovarians butir tidak positif pasti; omega tidak terdefinisi",
        "the item covariance matrix is not positive definite; omega is undefined",
    )
}

fn reason_no_fit() -> Words {
    w(
        "fit satu faktor tidak konvergen; omega tidak terdefinisi",
        "the one-factor fit did not converge; omega is undefined",
    )
}

fn reason_bootstrap() -> Words {
    w(
        "interval bootstrap tidak tersedia",
        "bootstrap interval unavailable",
    )
}

/// One scale in one split group, on its complete cases.
struct ScaleData {
    lead: Vec<Cell>,
    labels: Vec<Words>,
    columns: Vec<Vec<f64>>,
    n: usize,
    missing: f64,
    weighted: bool,
}

impl ScaleData {
    fn refs(&self) -> Vec<&[f64]> {
        self.columns.iter().map(Vec::as_slice).collect()
    }

    fn items(&self) -> usize {
        self.labels.len()
    }

    /// Why the headline coefficient does not exist, weighted cases first.
    fn blocked(&self, undefined: Option<Words>) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.n < 2 {
            Some(reason_few())
        } else {
            undefined
        }
    }
}

fn build_scales(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<ScaleData>, EngineError> {
    let groups = groups(cx, result);
    let names = request.role(ITEMS);
    let mut found = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((70 * index / groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let complete = group.complete(names)?;
        let complete_count = complete.iter().filter(|&&row| row).count();
        let mut labels = Vec::new();
        let mut columns = Vec::new();
        let mut weighted = false;
        for name in names {
            let values: Values = group.values(name, |_| true, |row| complete[row])?;
            if let Some(weights) = &values.weights
                && weights.iter().any(|&weight| weight != 1.0)
            {
                weighted = true;
            }
            labels.push(variable(&cx.data, name));
            columns.push(values.values);
        }
        found.push(ScaleData {
            lead: split_cells(&group.split),
            labels,
            columns,
            n: complete_count,
            missing: (complete.len() - complete_count) as f64,
            weighted,
        });
    }
    Ok(found)
}

fn scale_lead(cx: &RunCx<'_>) -> Vec<Column> {
    split_columns(&cx.data)
}

fn items_lead(cx: &RunCx<'_>) -> Vec<Column> {
    let mut lead = split_columns(&cx.data);
    lead.push(Column::text("item", w("Butir", "Item")));
    lead
}

fn row_of(scale: &ScaleData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = scale.lead.clone();
    row.extend(cells);
    row
}

/// A cell holding the number unless the scale is blocked.
fn cell(value: f64, blocked: &Option<Words>) -> Cell {
    match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None => Cell::Number(value),
    }
}

fn cases_table(cx: &RunCx<'_>, scales: &[ScaleData]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for scale in scales {
        cases.row(row_of(
            scale,
            vec![Cell::Number(scale.n as f64), Cell::Number(scale.missing)],
        ));
    }
    cases.build()
}

fn validate_items(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(ITEMS), ITEMS);
    let names = request.role(ITEMS);
    if names.len() < 2 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya dua butir skala",
                "at least two scale items are needed",
            )
            .with_slot(ITEMS),
        );
    }
    for (position, name) in names.iter().enumerate() {
        if names[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Butir \"{name}\" muncul lebih dari satu kali."),
                    format!("Item \"{name}\" appears more than once."),
                )
                .with_slot(ITEMS)
                .with_column(name),
            );
        }
    }
    report
}

struct AlphaMethod;

impl Method for AlphaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reliability.cronbach_alpha",
            "Alpha Cronbach",
            "Cronbach's alpha",
        )
        .with_description(
            "Reliabilitas konsistensi internal skor total sebuah skala: alpha mentah, \
             alpha terstandardisasi, interval Feldt, dan statistik tiap butir pada kasus \
             lengkap.",
            "Internal-consistency reliability of a scale's sum score: raw alpha, \
             standardized alpha, a Feldt interval, and per-item statistics on complete \
             cases.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(ITEMS, "Butir skala", "Scale items"))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "MBESS on the R attitude data: alpha 0.8431428, Feldt interval \
                 0.7393757 to 0.9157731; alpha recomputed with pingouin 0.7.0 (P-102)",
            ],
        )
        .with_reference(cronbach_1951())
        .with_reference(feldt_1965())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_items(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let scales = build_scales(cx, &mut result, request)?;
        let outside = alpha(level(request));
        let [lower, upper] = limit_columns(level(request), 3);
        result.push(cases_table(cx, &scales));

        let mut reliability = table(
            "reliability",
            w("Alpha Cronbach", "Cronbach's alpha"),
            &scale_lead(cx),
        )
        .column(Column::num("alpha", w("alpha", "alpha"), 3))
        .column(Column::num(
            "alpha_standardized",
            w("alpha terstandardisasi", "standardized alpha"),
            3,
        ))
        .column(lower)
        .column(upper);
        reliability.note(w(
            "Kasus lengkap saja yang dihitung; item yang dibalik skornya harus \
             recoded dahulu oleh pengguna.",
            "Only complete cases count; reverse-keyed items must be recoded by the \
             user first.",
        ));
        for scale in &scales {
            cx.check_cancelled()?;
            let found: Alpha = if scale.n >= 2 {
                let cov = covariance(&scale.refs());
                Alpha::from_covariance(&cov, scale.n, outside)
            } else {
                Alpha {
                    alpha: f64::NAN,
                    standardized: f64::NAN,
                    lower: f64::NAN,
                    upper: f64::NAN,
                }
            };
            let blocked_alpha = scale.blocked(if found.alpha.is_nan() {
                Some(reason_no_variance())
            } else {
                None
            });
            let blocked_standardized = scale.blocked(if found.standardized.is_nan() {
                Some(reason_constant())
            } else {
                None
            });
            let blocked_bounds = scale.blocked(if found.alpha.is_nan() {
                Some(reason_no_variance())
            } else if found.lower.is_nan() {
                Some(reason_feldt())
            } else {
                None
            });
            reliability.row(row_of(
                scale,
                vec![
                    cell(found.alpha, &blocked_alpha),
                    cell(found.standardized, &blocked_standardized),
                    cell(found.lower, &blocked_bounds),
                    cell(found.upper, &blocked_bounds),
                ],
            ));
        }
        result.push(reliability.build());
        result.push(items_table(cx, &scales)?);
        Ok(result)
    }
}

/// Mean, standard deviation, item-rest correlation, and alpha if deleted, per item.
fn items_table(cx: &RunCx<'_>, scales: &[ScaleData]) -> Result<Table, EngineError> {
    let decimals = {
        let sds: Vec<f64> = scales
            .iter()
            .flat_map(|scale| {
                scale.columns.iter().map(|column| {
                    if scale.n >= 2 {
                        let mean = total(column.iter().copied()) / scale.n as f64;
                        let centred: Vec<f64> = column.iter().map(|value| value - mean).collect();
                        (total(centred.iter().map(|value| value * value)) / (scale.n - 1) as f64)
                            .sqrt()
                    } else {
                        0.0
                    }
                })
            })
            .collect();
        decimals_for(sds.iter().copied())
    };
    let mut items = table("items", w("Butir", "Items"), &items_lead(cx))
        .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
        .column(Column::num(
            "sd",
            w("Simpangan baku", "Std. deviation"),
            decimals,
        ))
        .column(
            Column::num(
                "item_rest_r",
                w("korelasi butir-sisa", "item-rest correlation"),
                3,
            )
            .bounded(),
        )
        .column(Column::num(
            "alpha_if_deleted",
            w("alpha bila dihapus", "alpha if deleted"),
            3,
        ));
    for scale in scales {
        let cov = if scale.n >= 2 {
            Some(covariance(&scale.refs()))
        } else {
            None
        };
        for (j, label) in scale.labels.iter().enumerate() {
            cx.check_cancelled()?;
            let column = &scale.columns[j];
            let mean = if scale.n > 0 {
                total(column.iter().copied()) / scale.n as f64
            } else {
                f64::NAN
            };
            let blocked_mean = if scale.weighted {
                Some(reason_weighted())
            } else if scale.n == 0 {
                Some(no_values())
            } else {
                None
            };
            let stats = item_statistics(scale, cov.as_ref(), j);
            let mut row = scale.lead.clone();
            row.push(label.clone().into());
            row.push(cell(mean, &blocked_mean));
            row.push(cell(stats.sd, &scale.blocked(None)));
            row.push(cell(stats.rest_r, &scale.blocked(stats.rest_reason)));
            row.push(cell(
                stats.alpha_deleted,
                &scale.blocked(stats.alpha_deleted_reason),
            ));
            items.row(row);
        }
    }
    Ok(items.build())
}

/// Per-item quantities and the reasons they can be undefined on a computable scale.
struct ItemStatistics {
    sd: f64,
    rest_r: f64,
    rest_reason: Option<Words>,
    alpha_deleted: f64,
    alpha_deleted_reason: Option<Words>,
}

/// Standard deviation, item-rest correlation, and alpha without item `j`.
fn item_statistics(
    scale: &ScaleData,
    cov: Option<&stat_linalg::Matrix>,
    j: usize,
) -> ItemStatistics {
    let undefined = ItemStatistics {
        sd: f64::NAN,
        rest_r: f64::NAN,
        rest_reason: Some(reason_constant()),
        alpha_deleted: f64::NAN,
        alpha_deleted_reason: Some(reason_alpha_deleted()),
    };
    let Some(cov) = cov else {
        return undefined;
    };
    let k = scale.items();
    let variance_j = cov[(j, j)];
    let rest_total = total((0..k).filter(|&i| i != j).map(|i| {
        total(
            (0..k)
                .filter(|&inner| inner != j)
                .map(|inner| cov[(i, inner)]),
        )
    }));
    let rest_cov = total((0..k).filter(|&i| i != j).map(|i| cov[(j, i)]));
    let (rest_r, rest_reason) = if variance_j <= 0.0 {
        (f64::NAN, Some(reason_constant()))
    } else if rest_total <= 0.0 {
        (f64::NAN, Some(reason_no_variance()))
    } else {
        (rest_cov / (variance_j * rest_total).sqrt(), None)
    };
    let (alpha_deleted, alpha_deleted_reason) = if k < 3 {
        (f64::NAN, Some(reason_alpha_deleted()))
    } else if rest_total <= 0.0 {
        (f64::NAN, Some(reason_no_variance()))
    } else {
        let trace_rest = total((0..k).filter(|&i| i != j).map(|i| cov[(i, i)]));
        (
            (k - 1) as f64 / (k - 2) as f64 * (1.0 - trace_rest / rest_total),
            None,
        )
    };
    ItemStatistics {
        sd: variance_j.sqrt(),
        rest_r,
        rest_reason,
        alpha_deleted,
        alpha_deleted_reason,
    }
}

struct OmegaMethod;

impl Method for OmegaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reliability.mcdonald_omega",
            "Omega McDonald",
            "McDonald's omega",
        )
        .with_description(
            "Reliabilitas komposit skor total di bawah model satu faktor kongenerik \
             yang diestimasi dengan likelihood maksimum, lengkap dengan muatan \
             terpasang dan interval bootstrap.",
            "Composite reliability (omega) of the sum score under a one-factor \
             congeneric model fitted by maximum likelihood, with the fitted loadings \
             and a bootstrap interval.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(ITEMS, "Butir skala", "Scale items"))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &["MBESS on the R attitude data: omega printed as 0.86"],
        )
        .with_reference(mcneish_2018())
        .with_reference(kelley_2016())
        .with_reference(flora_2020())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_items(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let scales = build_scales(cx, &mut result, request)?;
        let outside = alpha(level(request));
        let level_fraction = 1.0 - outside;
        let [lower, upper] = limit_columns(level(request), 3);
        result.push(cases_table(cx, &scales));

        let mut reliability = table(
            "reliability",
            w("Omega McDonald", "McDonald's omega"),
            &scale_lead(cx),
        )
        .column(Column::num("omega", w("omega", "omega"), 3).bounded())
        .column(lower)
        .column(upper);
        reliability.note(w(
            "Model satu faktor kongenerik diestimasi dengan likelihood maksimum pada \
             matriks kovarians kasus lengkap.",
            "The one-factor congeneric model is fitted by maximum likelihood to the \
             complete-case covariance matrix.",
        ));

        let mut loadings_rows: Vec<Vec<Cell>> = Vec::new();
        for (step, scale) in scales.iter().enumerate() {
            cx.check_cancelled()?;
            let outcome = omega_of_scale(cx, scale, step as u64, level_fraction)?;
            reliability.row(row_of(
                scale,
                vec![
                    cell(outcome.found.omega, &outcome.blocked),
                    cell(outcome.bounds.0, &outcome.blocked_bounds),
                    cell(outcome.bounds.1, &outcome.blocked_bounds),
                ],
            ));
            for (j, label) in scale.labels.iter().enumerate() {
                let mut row = scale.lead.clone();
                row.push(label.clone().into());
                row.push(cell(
                    outcome.found.loadings.get(j).copied().unwrap_or(f64::NAN),
                    &outcome.blocked,
                ));
                row.push(cell(
                    outcome
                        .found
                        .uniquenesses
                        .get(j)
                        .copied()
                        .unwrap_or(f64::NAN),
                    &outcome.blocked,
                ));
                loadings_rows.push(row);
            }
        }
        result.push(reliability.build());

        let mut loadings = table("loadings", w("Muatan", "Loadings"), &items_lead(cx))
            .column(Column::num("loading", w("muatan", "loading"), 3))
            .column(Column::num("uniqueness", w("keunikan", "uniqueness"), 3));
        for row in loadings_rows {
            loadings.row(row);
        }
        result.push(loadings.build());
        Ok(result)
    }
}

/// The omega fit of one scale and its bootstrap bounds, with the blocking reasons of
/// the point estimate and of the bounds (the same unless the bootstrap alone failed).
struct OmegaOutcome {
    found: Omega,
    blocked: Option<Words>,
    blocked_bounds: Option<Words>,
    bounds: (f64, f64),
}

fn omega_of_scale(
    cx: &RunCx<'_>,
    scale: &ScaleData,
    step: u64,
    level_fraction: f64,
) -> Result<OmegaOutcome, EngineError> {
    let undefined = Omega {
        omega: f64::NAN,
        loadings: Vec::new(),
        uniquenesses: Vec::new(),
    };
    let blocked = |reason: Words| {
        Ok(OmegaOutcome {
            found: undefined.clone(),
            blocked_bounds: Some(reason.clone()),
            blocked: Some(reason),
            bounds: (f64::NAN, f64::NAN),
        })
    };
    if scale.weighted {
        return blocked(reason_weighted());
    }
    if scale.n < 2 {
        return blocked(reason_few());
    }
    if scale.items() < 3 {
        return blocked(reason_three_items());
    }
    let cov = covariance(&scale.refs());
    let k = scale.items();
    if (0..k).any(|i| cov[(i, i)] <= 0.0) {
        return blocked(reason_constant());
    }
    if Cholesky::new(&cov).is_err() {
        return blocked(reason_not_pd());
    }
    let found = omega_of_covariance(&cov);
    if !found.omega.is_finite() {
        return blocked(reason_no_fit());
    }
    match bootstrap_bounds(cx, step, scale, &found, level_fraction)? {
        Some(bounds) => Ok(OmegaOutcome {
            found,
            blocked: None,
            blocked_bounds: None,
            bounds,
        }),
        None => Ok(OmegaOutcome {
            found,
            blocked: None,
            blocked_bounds: Some(reason_bootstrap()),
            bounds: (f64::NAN, f64::NAN),
        }),
    }
}

/// The percentile bootstrap interval of omega over resampled complete cases; `None`
/// when fewer than the minimum finite replicates remain.
fn bootstrap_bounds(
    cx: &RunCx<'_>,
    step: u64,
    scale: &ScaleData,
    found: &Omega,
    level_fraction: f64,
) -> Result<Option<(f64, f64)>, EngineError> {
    let n = scale.n;
    if n < 2 || !found.omega.is_finite() {
        return Ok(None);
    }
    let scheme = Scheme::Independent { n };
    if scheme.check().is_err() {
        return Ok(None);
    }
    let streams = Streams::new(cx.rng_seed).for_step(step);
    let observe = |finished: usize| {
        if finished.is_multiple_of(100) {
            cx.monitor()
                .progress((100 * finished / BOOTSTRAP_DRAWS) as u8, "bootstrap");
        }
        !cx.monitor().is_cancelled()
    };
    let start_loadings = found.loadings.clone();
    let start_uniquenesses = found.uniquenesses.clone();
    let columns = &scale.columns;
    let replicates = replicate(BOOTSTRAP_DRAWS, &streams, &observe, |_, random| {
        let rows = scheme.draw(random);
        let sampled: Vec<Vec<f64>> = columns
            .iter()
            .map(|column| rows.iter().map(|&row| column[row]).collect())
            .collect();
        let refs: Vec<&[f64]> = sampled.iter().map(Vec::as_slice).collect();
        let cov = covariance(&refs);
        match fit_one_factor(&cov, Some((&start_loadings, &start_uniquenesses)), 1e-8) {
            Some((loadings, uniquenesses)) => Omega::of(&loadings, &uniquenesses),
            None => f64::NAN,
        }
    })
    .map_err(|_| EngineError::cancelled())?;
    let finite: Vec<f64> = replicates
        .into_iter()
        .filter(|value| value.is_finite())
        .collect();
    if finite.len() < BOOTSTRAP_MINIMUM {
        return Ok(None);
    }
    let Ok(bootstrap) = Bootstrap::new(found.omega, finite) else {
        return Ok(None);
    };
    Ok(bootstrap
        .interval(Interval::Percentile, level_fraction)
        .ok()
        .map(|bounds| (bounds.lower, bounds.upper)))
}
