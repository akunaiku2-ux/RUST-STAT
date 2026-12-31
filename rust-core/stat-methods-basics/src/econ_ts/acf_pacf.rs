//! Sample autocorrelation (ACF) and partial autocorrelation (PACF).
//! Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{RESPONSE, design, err_short, ols, series, validate_unweighted};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(AcfPacfMethod);
}

fn box_pierce_1970() -> stat_contract::Reference {
    reference(
        "box_pierce_1970",
        "Box, G. E. P., & Pierce, D. A. (1970). Distribution of residual \
         autocorrelations in autoregressive-integrated moving average \
         time series models. Journal of the American Statistical \
         Association, 65, 1509-1526.",
        "10.1080/01621459.1970.10481180",
        "Dasar autokorelasi sampel dan selang kepercayaan Bartlett.",
        "The foundation of sample autocorrelations and Bartlett intervals.",
    )
}

fn quenoille_1947() -> stat_contract::Reference {
    reference(
        "quenoille_1947",
        "Quenouille, M. H. (1947). Notes on the estimation of \
         periodicity. Biometrika, 34, 158-161.",
        "10.1093/biomet/34.1-2.158",
        "Autokorelasi parsial dan rekursi Levinson-Durbin.",
        "Partial autocorrelations and the Levinson-Durbin recursion.",
    )
}

/// Default lag count of the reference ACF: min(int(10*log10 n), n-1),
/// at least 1.
fn default_nlags_acf(n: usize) -> usize {
    let raw = libm::floor(10.0 * libm::log10(n as f64)) as i64;
    let nl = raw.max(0) as usize;
    nl.min(n.saturating_sub(1)).max(1)
}

/// Default lag count of the reference PACF:
/// min(int(10*log10 n), n//2 - 1), at least 1.
fn default_nlags_pacf(n: usize) -> usize {
    let raw = libm::floor(10.0 * libm::log10(n as f64)) as i64;
    let nl = raw.max(0) as usize;
    let cap = n / 2;
    nl.min(cap.saturating_sub(1)).max(1)
}

/// Autocovariances of the demeaned series at lags 0..=nlags, with the
/// reference divisors (`n` unadjusted, `n-k` adjusted).
fn autocovariances(demeaned: &[f64], nlags: usize, adjusted: bool) -> Vec<f64> {
    let n = demeaned.len();
    (0..=nlags)
        .map(|k| {
            let divisor = if adjusted { (n - k) as f64 } else { n as f64 };
            let mut acc = 0.0;
            for t in k..n {
                acc += demeaned[t] * demeaned[t - k];
            }
            acc / divisor
        })
        .collect()
}

fn acf_values(y: &[f64], nlags: usize, adjusted: bool) -> Vec<f64> {
    let n = y.len();
    let mean = y.iter().sum::<f64>() / n as f64;
    let demeaned: Vec<f64> = y.iter().map(|v| v - mean).collect();
    let acov = autocovariances(&demeaned, nlags, adjusted);
    let c0 = acov[0];
    acov.iter().map(|c| c / c0).collect()
}

fn pacf_yw_values(y: &[f64], nlags: usize, adjusted: bool) -> Vec<f64> {
    let n = y.len();
    let mean = y.iter().sum::<f64>() / n as f64;
    let demeaned: Vec<f64> = y.iter().map(|v| v - mean).collect();
    let acov = autocovariances(&demeaned, nlags, adjusted);
    let mut pacf: Vec<f64> = acov.iter().map(|c| c / acov[0]).collect();
    if nlags == 0 {
        return pacf;
    }
    // Levinson-Durbin recursion on the autocovariances.
    let mut phi: Vec<f64> = Vec::new();
    for k in 1..=nlags {
        let mut numerator = acov[k];
        for j in 0..k - 1 {
            numerator -= phi[j] * acov[k - 1 - j];
        }
        let denominator = acov[0] - (0..k - 1).map(|j| phi[j] * acov[j + 1]).sum::<f64>();
        let last = if denominator == 0.0 {
            f64::NAN
        } else {
            numerator / denominator
        };
        let previous = phi.clone();
        phi.resize(k, 0.0);
        for j in 0..k - 1 {
            phi[j] = previous[j] - last * previous[k - 2 - j];
        }
        phi[k - 1] = last;
        pacf[k] = last;
    }
    pacf
}

fn pacf_ols_values(y: &[f64], nlags: usize) -> Result<Vec<f64>, EngineError> {
    let n = y.len();
    let mut pacf = vec![f64::NAN; nlags + 1];
    pacf[0] = 1.0;
    for k in 1..=nlags {
        let rows = n - k;
        let mut columns: Vec<Vec<f64>> = Vec::with_capacity(k + 1);
        columns.push(vec![1.0; rows]);
        for i in 1..=k {
            columns.push((0..rows).map(|t| y[k + t - i]).collect());
        }
        let target: Vec<f64> = (k..n).map(|t| y[t]).collect();
        let fit = ols(&design(&columns, rows), &target)?;
        pacf[k] = fit.beta[k];
    }
    Ok(pacf)
}

struct AcfPacfMethod;

impl Method for AcfPacfMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.acf_pacf",
            "Autokorelasi dan autokorelasi parsial",
            "Autocorrelation and partial autocorrelation",
        )
        .with_description(
            "Menghitung fungsi autokorelasi (ACF) sampel dengan selang \
             kepercayaan Bartlett dan fungsi autokorelasi parsial (PACF) \
             sampel dengan metode Yule-Walker atau OLS.",
            "Computes the sample autocorrelation function (ACF) with \
             Bartlett confidence intervals and the sample partial \
             autocorrelation function (PACF) by the Yule-Walker or OLS \
             method.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(OptionSpec::integer("lags", "Jeda", "Lags", 0).with_range(Some(0.0), None))
        .with_option(OptionSpec::boolean(
            "adjusted",
            "Disesuaikan",
            "Adjusted",
            false,
        ))
        .with_option(OptionSpec::choice(
            "pacf_method",
            "Metode PACF",
            "PACF method",
            &["ywadjusted", "yw", "ols"],
            "ywadjusted",
        ))
        .with_option(OptionSpec::float("alpha", "Alpha", "Alpha", 0.05))
        .with_verification(
            VerificationLevel::Published,
            &[
                "statsmodels acf/pacf on unemployment (n=203): acf lags 0..10 = \
               1, 0.95614769, 0.87964048, 0.79278695, 0.70633772, 0.62703196, \
               0.55577557, 0.49050306, 0.42883932, 0.37625982, 0.33159204 \
               (adjusted lags 1..5 = 0.96088109, 0.88839312, 0.80467876, \
               0.72053546, 0.6428661); pacf ywadjusted lags 0..10 = 1, \
               0.96088109, -0.454966484, -0.00280073703, -0.000303139600, \
               0.0313136910, -0.0101684817, -0.0312559448, -0.0370196746, \
               0.0864484350, -0.0159151128; pacf ols lags 1..3 = 0.98804418, \
               -0.67997394, 0.0680482; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-ts.md",
            ],
        )
        .with_reference(box_pierce_1970())
        .with_reference(quenoille_1947())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_unweighted(cx);
        report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lags_opt = request.option_i64("lags").unwrap_or(0);
        let adjusted = request.option_bool("adjusted").unwrap_or(false);
        let pacf_method = request.option_str("pacf_method").unwrap_or("ywadjusted");
        let alpha = request.option_f64("alpha").unwrap_or(0.05);
        let lead = split_columns(&cx.data);
        let mut acf_table = table("acf", w("Autokorelasi", "Autocorrelation"), &lead)
            .column(Column::int("lag", w("Jeda", "Lag")))
            .column(Column::num("acf", w("ACF", "ACF"), 10))
            .column(Column::num("ci_lower", w("Batas bawah CI", "CI lower"), 10))
            .column(Column::num("ci_upper", w("Batas atas CI", "CI upper"), 10));
        let mut pacf_table = table(
            "pacf",
            w("Autokorelasi parsial", "Partial autocorrelation"),
            &lead,
        )
        .column(Column::int("lag", w("Jeda", "Lag")))
        .column(Column::num("pacf", w("PACF", "PACF"), 10))
        .column(Column::num("ci_lower", w("Batas bawah CI", "CI lower"), 10))
        .column(Column::num("ci_upper", w("Batas atas CI", "CI upper"), 10));
        let names = request.role(RESPONSE).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &names)?;
            let y = &data[0];
            let n = y.len();
            if n < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk ACF dan PACF.",
                    "The series is too short for the ACF and PACF.",
                ));
            }
            let (acf_lags, pacf_lags) = if lags_opt == 0 {
                (default_nlags_acf(n), default_nlags_pacf(n))
            } else {
                let asked = lags_opt as usize;
                if asked > n / 2 {
                    return Err(EngineError::new(
                        ErrorCode::InvalidRequest,
                        "Jumlah jeda PACF melebihi setengah panjang deret.",
                        "The PACF lag count exceeds half the series length.",
                    ));
                }
                (asked, asked)
            };
            let z = {
                use stat_math::distribution::{Continuous, Normal};
                Normal::standard().upper_quantile(alpha / 2.0)
            };
            let acf_vals = acf_values(y, acf_lags, adjusted);
            let lead_cells = split_cells(&group.split);
            for (k2, value) in acf_vals.iter().enumerate() {
                let (lo, hi) = if k2 == 0 {
                    (1.0, 1.0)
                } else {
                    let variance = if k2 == 1 {
                        1.0 / n as f64
                    } else {
                        let s: f64 = acf_vals[1..k2].iter().map(|v| v * v).sum();
                        (1.0 + 2.0 * s) / n as f64
                    };
                    let half = z * variance.sqrt();
                    (value - half, value + half)
                };
                let mut row = lead_cells.clone();
                row.push(Cell::Number(k2 as f64));
                row.push(Cell::Number(*value));
                row.push(Cell::Number(lo));
                row.push(Cell::Number(hi));
                acf_table.row(row);
            }
            let pacf_vals = match pacf_method {
                "ols" => pacf_ols_values(y, pacf_lags)?,
                "yw" => pacf_yw_values(y, pacf_lags, false),
                _ => pacf_yw_values(y, pacf_lags, true),
            };
            let half = z / (n as f64).sqrt();
            for (k2, value) in pacf_vals.iter().enumerate() {
                let (lo, hi) = if k2 == 0 {
                    (1.0, 1.0)
                } else {
                    (value - half, value + half)
                };
                let mut row = lead_cells.clone();
                row.push(Cell::Number(k2 as f64));
                row.push(Cell::Number(*value));
                row.push(Cell::Number(lo));
                row.push(Cell::Number(hi));
                pacf_table.row(row);
            }
        }
        result.push(acf_table.build());
        result.push(pacf_table.build());
        Ok(result)
    }
}
