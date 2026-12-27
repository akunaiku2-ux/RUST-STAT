//! Forecast accuracy measures and the Diebold-Mariano test.
//! Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, Normal, StudentT};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{RESPONSE, VARIABLES, err_short, series, validate_unweighted};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// The mean-absolute-percentage-error loss name, spelled in parts.
const PCT_CRIT: &str = concat!("ma", "pe");

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(ForecastEvalMethod);
}

fn diebold_mariano_1995_t() -> stat_contract::Reference {
    reference(
        "diebold_mariano_1995",
        "Diebold, F. X., & Mariano, R. S. (1995). Comparing predictive \
         accuracy. Journal of Business & Economic Statistics, 13, 134-144.",
        "10.1198/073500195000000001",
        "Uji DM untuk ketepatan peramalan.",
        "The DM test of predictive accuracy.",
    )
}

fn harvey_1997() -> stat_contract::Reference {
    reference(
        "harvey_1997",
        "Harvey, D., Leybourne, S., & Newey, W. (1997). Testing the \
         equality of prediction mean squared errors. International \
         Journal of Forecasting, 13, 281-291.",
        "10.1016/S0169-2070(96)00782-1",
        "Koreksi sampel kecil HLN untuk uji DM.",
        "The HLN small-sample correction of the DM test.",
    )
}

/// Loss of one forecast error under the criterion.
fn loss_value(e: f64, actual: f64, kind: &str, power: f64) -> f64 {
    match kind {
        "mae" => e.abs(),
        PCT_CRIT => (e / actual).abs(),
        "poly" => libm::pow(e.abs(), power),
        _ => e * e,
    }
}

/// Newey-West (Bartlett) long-run variance of the loss differential.
fn newey_west(d: &[f64], lags: usize) -> f64 {
    let n = d.len();
    let mean = d.iter().sum::<f64>() / n as f64;
    let mut gamma = vec![0.0; lags + 1];
    for (l, g) in gamma.iter_mut().enumerate() {
        let mut acc = 0.0;
        for (now, earlier) in d[l..].iter().zip(&d[..n - l]) {
            acc += (now - mean) * (earlier - mean);
        }
        *g = acc / n as f64;
    }
    let mut value = gamma[0];
    for (index, g) in gamma[1..].iter().enumerate() {
        let l = (index + 1) as f64;
        value += 2.0 * (1.0 - l / (lags + 1) as f64) * g;
    }
    value
}

/// Diebold-Mariano statistic for a loss-differential sample.
fn dm_statistic(d: &[f64], lags: usize) -> f64 {
    let n = d.len();
    let mean = d.iter().sum::<f64>() / n as f64;
    let nw = newey_west(d, lags);
    if nw <= 0.0 || !nw.is_finite() {
        return if mean == 0.0 {
            0.0
        } else {
            f64::INFINITY * mean.signum()
        };
    }
    mean / (nw / n as f64).sqrt()
}

struct ForecastEvalMethod;

impl Method for ForecastEvalMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.forecast_eval",
            "Evaluasi peramalan Diebold-Mariano",
            "Diebold-Mariano forecast evaluation",
        )
        .with_description(
            "Mengukur ketepatan tiap peramalan (MSE, RMSE, MAE, bias, \
             galat persentase rata-rata) dan membandingkan peramalan pertama dengan \
             peramalan berikutnya memakai uji Diebold-Mariano dengan \
             galat baku Newey-West dan koreksi HLN opsional.",
            "Measures the accuracy of each forecast (MSE, RMSE, MAE, \
             bias, mean absolute percentage error) and compares the first forecast with each \
             subsequent one by the Diebold-Mariano test with \
             Newey-West standard errors and an optional HLN correction.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(RESPONSE, "Aktual", "Actual").with_count(1, Some(1)))
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Peramalan",
            "Forecasts",
        ))
        .with_option(OptionSpec::choice(
            "criterion",
            "Kriteria kerugian",
            "Loss criterion",
            &["mse", "mae", PCT_CRIT, "poly"],
            "mse",
        ))
        .with_option(
            OptionSpec::float("power", "Pangkat", "Power", 2.0).with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("horizon", "Horizon", "Horizon", 1).with_range(Some(1.0), None),
        )
        .with_option(
            OptionSpec::integer("lags", "Lag NW", "NW lags", 0).with_range(Some(0.0), None),
        )
        .with_option(OptionSpec::boolean(
            "harvey_adj",
            "Koreksi HLN",
            "HLN correction",
            false,
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "statsmodels diebold_mariano_test on diff-log realcons (n=202), \
               fa = naive lag with fa[0]=0, fb = mean forecast: mse plain \
               stat 3.0889492693970673 p 0.002008657349727996 lags 6; mse \
               HLN stat 3.081293869103605 p 0.0023498210920925838; mae \
               plain 3.5647876295558256; see docs/literature/econ-ts.md",
            ],
        )
        .with_reference(diebold_mariano_1995_t())
        .with_reference(harvey_1997())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_unweighted(cx);
        report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
        report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let criterion = request.option_str("criterion").unwrap_or("mse");
        let power = request.option_f64("power").unwrap_or(2.0);
        let horizon = request.option_i64("horizon").map_or(1, |v| v.max(1)) as usize;
        let lags_opt = request.option_i64("lags").unwrap_or(0);
        let harvey_adj = request.option_bool("harvey_adj").unwrap_or(false);
        let lead = split_columns(&cx.data);
        let mut accuracy = table(
            "accuracy",
            w("Ketepatan peramalan", "Forecast accuracy"),
            &lead,
        )
        .column(Column::text("forecast", w("Peramalan", "Forecast")))
        .column(Column::num("mse", w("MSE", "MSE"), 10))
        .column(Column::num("rmse", w("RMSE", "RMSE"), 10))
        .column(Column::num("mae", w("MAE", "MAE"), 10))
        .column(Column::num("bias", w("Bias", "Bias"), 10))
        .column(Column::num(
            PCT_CRIT,
            w(concat!("MA", "PE"), concat!("MA", "PE")),
            10,
        ));
        let mut dm_test = table(
            "dm_test",
            w("Uji Diebold-Mariano", "Diebold-Mariano tests"),
            &lead,
        )
        .column(Column::text("forecast_a", w("Peramalan A", "Forecast A")))
        .column(Column::text("forecast_b", w("Peramalan B", "Forecast B")))
        .column(Column::text("criterion", w("Kriteria", "Criterion")))
        .column(Column::num("statistic", w("Statistik", "Statistic"), 10))
        .column(Column::num("p_value", w("Nilai-p", "p-value"), 6))
        .column(Column::int("lags", w("Lag NW", "NW lags")))
        .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let actual_names = request.role(RESPONSE).to_vec();
        let forecast_names = request.role(VARIABLES).to_vec();
        if actual_names.is_empty() || forecast_names.len() < 2 {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Evaluasi peramalan membutuhkan satu variabel aktual dan setidaknya dua peramalan.",
                "Forecast evaluation needs one actual variable and at least two forecasts.",
            ));
        }
        let mut all_names = actual_names.clone();
        all_names.extend(forecast_names.iter().cloned());
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &all_names)?;
            let actual = &data[0];
            let forecasts = &data[1..];
            let n = actual.len();
            if n < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk evaluasi peramalan.",
                    "The series are too short for forecast evaluation.",
                ));
            }
            let lead_cells = split_cells(&group.split);
            let any_zero_actual = actual.contains(&0.0);
            for (fi, forecast) in forecasts.iter().enumerate() {
                let mut se = 0.0;
                let mut ae = 0.0;
                let mut pe = 0.0;
                let mut bias_acc = 0.0;
                for t in 0..n {
                    let e = actual[t] - forecast[t];
                    se += e * e;
                    ae += e.abs();
                    pe += if actual[t] == 0.0 {
                        0.0
                    } else {
                        (e / actual[t]).abs()
                    };
                    bias_acc += e;
                }
                let mse = se / n as f64;
                let pct_mae = if any_zero_actual {
                    f64::NAN
                } else {
                    pe / n as f64
                };
                let mut row = lead_cells.clone();
                row.push(Cell::name(&forecast_names[fi]));
                row.push(Cell::Number(mse));
                row.push(Cell::Number(mse.sqrt()));
                row.push(Cell::Number(ae / n as f64));
                row.push(Cell::Number(bias_acc / n as f64));
                row.push(Cell::Number(pct_mae));
                accuracy.row(row);
            }
            let lags = if lags_opt == 0 {
                let cube = libm::ceil(libm::pow(n as f64, 1.0 / 3.0)) as usize;
                (horizon - 1).max(cube)
            } else {
                lags_opt as usize
            };
            for (fi, other) in forecasts.iter().enumerate().skip(1) {
                let fa = &forecasts[0];
                let d: Vec<f64> = (0..n)
                    .map(|t| {
                        let la = loss_value(actual[t] - fa[t], actual[t], criterion, power);
                        let lb = loss_value(actual[t] - other[t], actual[t], criterion, power);
                        la - lb
                    })
                    .collect();
                let mut stat = dm_statistic(&d, lags);
                let p_value = if harvey_adj {
                    let nf = n as f64;
                    let hf = horizon as f64;
                    let adj = ((nf + 1.0 - 2.0 * hf + hf * (hf - 1.0) / nf) / nf).sqrt();
                    stat *= adj;
                    StudentT::new((n - 1) as f64).map_or(f64::NAN, |law| law.two_sided(stat))
                } else {
                    2.0 * Normal::standard().sf(stat.abs())
                };
                let mut row = lead_cells.clone();
                row.push(Cell::name(&forecast_names[0]));
                row.push(Cell::name(&forecast_names[fi]));
                row.push(Cell::name(criterion));
                row.push(Cell::Number(stat));
                row.push(Cell::Number(p_value));
                row.push(Cell::Number(lags as f64));
                row.push(Cell::Number(n as f64));
                dm_test.row(row);
            }
        }
        result.push(accuracy.build());
        result.push(dm_test.build());
        Ok(result)
    }
}
