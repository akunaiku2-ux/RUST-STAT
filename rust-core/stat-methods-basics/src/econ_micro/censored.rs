//! Tobit (Type-I censored normal) regression and the Heckman
//! two-step selection correction.
//! Specification: `docs/literature/econ-micro.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::special::{ln_normal_sf, normal_cdf, normal_pdf};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{Group, groups, numeric_slot, result_of, split_cells, unknown, w};
use crate::reg::coefficients::{maximise, ols, row_of, standard_errors};
use crate::reg::{
    PREDICTORS, RESPONSE, build_numeric, intercept_option_spec, opt_cell, p_z, reason_df,
    reason_singular, scale_lead,
};

use super::{
    SELECTION, base_descriptor, probit_fit, reason_selection, validate_heckman, validate_micro,
};

fn tobin_1958() -> stat_contract::Reference {
    crate::reg::reference(
        "tobin_1958",
        "Tobin, J. (1958). Estimation of relationships for limited dependent variables. Econometrica, 26, 24.",
        "10.2307/1907382",
        "Regresi Tobit: regresi normal dengan penyensoran pada nol.",
        "The Tobit model: normal regression censored at zero.",
    )
}

fn heckman_1979() -> stat_contract::Reference {
    crate::reg::reference(
        "heckman_1979",
        "Heckman, J. J. (1979). Sample selection bias as a specification error. Econometrica, 47, 153.",
        "10.2307/1912352",
        "Koreksi seleksi dua tahap dengan rasio Mills invers.",
        "Two-step selection correction with the inverse Mills ratio.",
    )
}

/// Outcome-stage Heckman fit: coefficients, naive standard errors,
/// error scale sigma, and the raw rho ratio.
type HeckmanFit = (Vec<Option<f64>>, Vec<Option<f64>>, f64, f64);

fn tobit_eval(x: &Matrix, y: &[f64], theta: &[f64]) -> Option<(f64, Vec<f64>, Matrix)> {
    let (_n, k) = (x.rows(), x.columns());
    let beta = &theta[..k];
    let log_sigma = theta[k];
    if !log_sigma.is_finite() || log_sigma.abs() > 50.0 {
        return None;
    }
    let sigma = libm::exp(log_sigma);
    let mut ll = 0.0;
    let mut grad = vec![0.0; k + 1];
    let mut info = Matrix::zeros(k + 1, k + 1);
    for (i, &yi) in y.iter().enumerate() {
        let row = row_of(x, i);
        let mu: f64 = row.iter().zip(beta.iter()).map(|(&a, &b)| a * b).sum();
        if yi > 0.0 {
            let a = (yi - mu) / sigma;
            ll += -0.9189385332046727 - log_sigma - 0.5 * a * a;
            for j in 0..k {
                grad[j] += a / sigma * row[j];
            }
            grad[k] += a * a - 1.0;
            for j in 0..k {
                for l in 0..k {
                    info[(j, l)] += row[j] * row[l] / (sigma * sigma);
                }
                let cross_term = 2.0 * a / sigma * row[j];
                info[(j, k)] += cross_term;
                info[(k, j)] += cross_term;
            }
            info[(k, k)] += 2.0 * a * a;
        } else {
            let a = -mu / sigma;
            let cdf = normal_cdf(a);
            if !matches!(cdf.partial_cmp(&0.0), Some(std::cmp::Ordering::Greater))
                || !cdf.is_finite()
            {
                return None;
            }
            ll += ln_normal_sf(mu / sigma);
            let phi = normal_pdf(a);
            let lam = phi / cdf;
            for j in 0..k {
                grad[j] += -lam / sigma * row[j];
            }
            grad[k] += -lam * a;
            let delta = lam * (lam + a);
            for j in 0..k {
                for l in 0..k {
                    info[(j, l)] += delta / (sigma * sigma) * row[j] * row[l];
                }
                let cross_term = -row[j] * lam * (1.0 - a * (a + lam)) / sigma;
                info[(j, k)] += cross_term;
                info[(k, j)] += cross_term;
            }
            info[(k, k)] += lam * (a + lam) * a * a - lam * a;
        }
    }
    if !ll.is_finite() || grad.iter().any(|v| !v.is_finite()) {
        return None;
    }
    for i in 0..=k {
        for j in (i + 1)..=k {
            let avg = 0.5 * (info[(i, j)] + info[(j, i)]);
            info[(i, j)] = avg;
            info[(j, i)] = avg;
        }
    }
    Some((ll, grad, info))
}

struct TobitFit {
    beta: Vec<f64>,
    se: Vec<Option<f64>>,
    sigma: f64,
    sigma_se: Option<f64>,
    loglik: f64,
    iterations: usize,
    censored: usize,
}

fn fit_tobit(x: &Matrix, y: &[f64]) -> Option<TobitFit> {
    let (n, k) = (x.rows(), x.columns());
    if n <= k + 1 || k == 0 {
        return None;
    }
    let censored = y.iter().filter(|&&v| v <= 0.0).count();
    let keep: Vec<usize> = (0..n).filter(|&i| y[i] > 0.0).collect();
    let start = if keep.len() > k {
        let xs = Matrix::from_fn(keep.len(), k, |r, c| x[(keep[r], c)]);
        let ys: Vec<f64> = keep.iter().map(|&i| y[i]).collect();
        ols(&xs, &ys).and_then(|fit| {
            fit.beta.iter().all(|b| b.is_some()).then(|| {
                fit.beta
                    .iter()
                    .map(|b| b.unwrap_or(0.0))
                    .collect::<Vec<f64>>()
            })
        })
    } else {
        None
    };
    let (beta0, log_sigma0) = match start {
        Some(b) => {
            let rss: f64 = keep
                .iter()
                .map(|&i| {
                    let mu: f64 = (0..k).map(|j| x[(i, j)] * b[j]).sum();
                    (y[i] - mu) * (y[i] - mu)
                })
                .sum();
            let sd = (rss / keep.len().max(1) as f64).sqrt();
            let ls = if sd > 0.0 && sd.is_finite() {
                libm::log(sd)
            } else {
                0.0
            };
            (b, ls)
        }
        None => (vec![0.0; k], 0.0),
    };
    let mut theta0 = beta0;
    theta0.push(log_sigma0);
    let eval = |theta: &[f64]| tobit_eval(x, y, theta);
    let out = maximise(&theta0, &eval)?;
    let se_all = standard_errors(&out.info);
    let sigma = libm::exp(out.params[k]);
    let (se, sigma_se) = match &se_all {
        Some(v) => {
            let s: Vec<Option<f64>> = v[..k].to_vec();
            (s, v[k].map(|v| sigma * v))
        }
        None => (vec![None; k], None),
    };
    Some(TobitFit {
        beta: out.params[..k].to_vec(),
        se,
        sigma,
        sigma_se,
        loglik: out.loglik,
        iterations: out.iterations,
        censored,
    })
}

/// `(statistic, p)` from an estimate/SE pair.
fn z_p(estimate: Option<f64>, se: Option<f64>) -> (Option<f64>, Option<f64>) {
    match (estimate, se) {
        (Some(b), Some(s)) if s > 0.0 => {
            let z = b / s;
            (Some(z), Some(p_z(z)))
        }
        _ => (None, None),
    }
}

struct TobitMethod;

impl Method for TobitMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor("econ.micro.tobit", "Regresi Tobit", "Tobit regression")
            .with_description(
                "Regresi normal tersensor tipe I pada nol: koefisien dengan galat baku informasi teramati dan sigma.",
                "Type-I censored normal regression at zero: coefficients with observed-information standard errors and sigma.",
            )
            .with_slot(crate::reg::response_slot())
            .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
            .with_option(intercept_option_spec())
            .with_verification(
                VerificationLevel::Published,
                &["Direct BFGS likelihood on anchor (n=300): beta 0.99104306, 1.61477355, -0.69422780, sigma 1.26406465, loglik -391.69374100, SE 0.08405068, 0.08938844, 0.08681745, se(sigma) 0.06426068; see docs/literature/econ-micro.md"],
            )
            .with_reference(tobin_1958())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_micro(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::text("statistic", w("Statistik", "Statistic")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            let fit = match &blocked {
                Some(_) => None,
                None => fit_tobit(&data.x, &data.y),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            let terms = data.term_labels.len();
            for j in 0..terms {
                let (beta, se) = match &fit {
                    Some(f) => (Some(f.beta[j]), f.se[j]),
                    None => (None, None),
                };
                let (z, p) = z_p(beta, se);
                coefficients.row(crate::reg::row_of(
                    data,
                    vec![
                        Cell::Words(data.term_labels[j].clone()),
                        opt_cell(beta, &reason),
                        opt_cell(se, &reason_singular()),
                        opt_cell(z, &reason_singular()),
                        opt_cell(p, &reason_singular()),
                    ],
                ));
            }
            let n = data.used();
            let stats: [(&str, Option<f64>); 8] = [
                ("n", Some(n as f64)),
                ("censored", fit.as_ref().map(|f| f.censored as f64)),
                (
                    "censored_share",
                    fit.as_ref().map(|f| f.censored as f64 / n.max(1) as f64),
                ),
                ("loglik", fit.as_ref().map(|f| f.loglik)),
                ("sigma", fit.as_ref().map(|f| f.sigma)),
                ("sigma_se", fit.as_ref().and_then(|f| f.sigma_se)),
                ("parameters", Some((terms + 1) as f64)),
                ("iterations", fit.as_ref().map(|f| f.iterations as f64)),
            ];
            for (key, val) in stats {
                summary.row(crate::reg::row_of(
                    data,
                    vec![Cell::Words(Words::same(key)), opt_cell(val, &reason_df())],
                ));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Full-length numeric column (NaN for missing) of one group.
fn full_column(group: &Group<'_>, name: &str) -> Result<Vec<f64>, EngineError> {
    let column = group.data.column(name).ok_or_else(|| unknown(name))?;
    let numbers = column.numeric().ok_or_else(|| {
        EngineError::new(
            stat_contract::ErrorCode::TypeMismatch,
            format!("Variabel \"{name}\" tidak berisi angka."),
            format!("Variable \"{name}\" does not contain numbers."),
        )
    })?;
    Ok(numbers.into_owned())
}

struct HeckmanMethod;

impl Method for HeckmanMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "econ.micro.heckman_two_step",
            "Seleksi Heckman dua tahap",
            "Heckman two-step selection",
        )
        .with_description(
            "Koreksi seleksi Heckman dua tahap: probit partisipasi, lalu regresi hasil dengan rasio Mills invers pada sampel terpilih.",
            "Heckman two-step selection correction: participation probit, then outcome regression with the inverse Mills ratio on the selected sample.",
        )
        .with_slot(numeric_slot(RESPONSE, "Variabel hasil", "Outcome"))
        .with_slot(numeric_slot(PREDICTORS, "Prediktor hasil", "Outcome predictors"))
        .with_slot(numeric_slot(
            SELECTION,
            "Prediktor seleksi",
            "Selection predictors",
        ))
        .with_option(intercept_option_spec())
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels Probit + manual OLS on anchor (n=300, 183 selected): gamma 0.44898530, 0.87618207, 0.57716921, outcome beta 1.99081029, 1.24068666, lambda 0.50980371, sigma 0.99290200, naive SE 0.17280836, 0.11957255, 0.27228800; see docs/literature/econ-micro.md"],
        )
        .with_reference(heckman_1979())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_heckman(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let outcome_name = request.role(RESPONSE).first().cloned().unwrap_or_default();
        let outcome_preds = request.role(PREDICTORS).to_vec();
        let selection_preds = request.role(SELECTION).to_vec();
        let outcome_intercept = request.option_bool("intercept").unwrap_or(true);
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);

        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("t", w("t", "t"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")));
        let mut selection_tbl = table(
            "selection",
            w("Persamaan seleksi", "Selection equation"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::text("statistic", w("Statistik", "Statistic")))
            .column(Column::num("value", w("Nilai", "Value"), 10));

        for group in &client_groups {
            cx.check_cancelled()?;
            let lead = split_cells(&group.split);
            let y_full = full_column(group, &outcome_name)?;
            let z_cols: Vec<Vec<f64>> = selection_preds
                .iter()
                .map(|name| full_column(group, name))
                .collect::<Result<Vec<_>, _>>()?;
            let w_cols: Vec<Vec<f64>> = outcome_preds
                .iter()
                .map(|name| full_column(group, name))
                .collect::<Result<Vec<_>, _>>()?;

            let sel_complete = group.complete(&selection_preds)?;
            let mut all_names = outcome_preds.clone();
            all_names.extend(selection_preds.iter().cloned());
            let all_complete = group.complete(&all_names)?;
            let sel_rows: Vec<usize> = (0..group.data.n_rows())
                .filter(|&r| sel_complete[r])
                .collect();
            let out_rows: Vec<usize> = (0..group.data.n_rows())
                .filter(|&r| all_complete[r] && !y_full[r].is_nan())
                .collect();
            let n_selected_rows = sel_rows.iter().filter(|&&r| !y_full[r].is_nan()).count();
            let classes_ok = n_selected_rows > 0 && n_selected_rows < sel_rows.len();

            let kz = z_cols.len() + 1;
            let z_design = |rows: &[usize]| -> Matrix {
                Matrix::from_fn(rows.len(), kz, |r, c| {
                    if c == 0 { 1.0 } else { z_cols[c - 1][rows[r]] }
                })
            };
            let y_sel: Vec<f64> = sel_rows
                .iter()
                .map(|&r| if y_full[r].is_nan() { 0.0 } else { 1.0 })
                .collect();
            let probit = if classes_ok {
                probit_fit(&z_design(&sel_rows), &y_sel)
            } else {
                None
            };

            let kw = outcome_preds.len() + usize::from(outcome_intercept);
            let ktot = kw + 1;
            let mut outcome_blocked: Option<Words> = None;
            let mut fit: Option<HeckmanFit> = None;
            if !classes_ok {
                outcome_blocked = Some(reason_selection());
            } else if out_rows.len() <= ktot {
                outcome_blocked = Some(reason_df());
            } else if let Some(p) = &probit {
                let zd = z_design(&out_rows);
                let lambda: Vec<f64> = (0..out_rows.len())
                    .map(|r| {
                        let eta: f64 = (0..p.beta.len()).map(|j| zd[(r, j)] * p.beta[j]).sum();
                        normal_pdf(eta) / normal_cdf(eta).max(1e-300)
                    })
                    .collect();
                let x_out = Matrix::from_fn(out_rows.len(), ktot, |r, c| {
                    if c == ktot - 1 {
                        lambda[r]
                    } else if outcome_intercept {
                        if c == 0 {
                            1.0
                        } else {
                            w_cols[c - 1][out_rows[r]]
                        }
                    } else {
                        w_cols[c][out_rows[r]]
                    }
                });
                let y_out: Vec<f64> = out_rows.iter().map(|&r| y_full[r]).collect();
                match ols(&x_out, &y_out) {
                    Some(f) if f.beta.iter().all(|b| b.is_some()) => {
                        let beta: Vec<Option<f64>> = f.beta.clone();
                        let se: Vec<Option<f64>> = (0..ktot).map(|j| f.se(j)).collect();
                        let lam_coef = beta[ktot - 1].unwrap_or(0.0);
                        let sigma = f.sigma2.map_or(f64::NAN, |s| s.sqrt());
                        let rho = if sigma > 0.0 {
                            lam_coef / sigma
                        } else {
                            f64::NAN
                        };
                        fit = Some((beta, se, sigma, rho));
                    }
                    _ => outcome_blocked = Some(reason_singular()),
                }
            } else {
                outcome_blocked = Some(reason_singular());
            }

            for j in 0..kz {
                let term: Words = if j == 0 {
                    Words::same("(Intercept)")
                } else {
                    Words::same(&selection_preds[j - 1])
                };
                let (est, se) = match &probit {
                    Some(p) => (Some(p.beta[j]), p.se[j]),
                    None => (None, None),
                };
                let (z, pv) = z_p(est, se);
                let mut cells = lead.clone();
                cells.push(Cell::Words(term));
                cells.push(opt_cell(est, &reason_selection()));
                cells.push(opt_cell(se, &reason_singular()));
                cells.push(opt_cell(z, &reason_singular()));
                cells.push(opt_cell(pv, &reason_singular()));
                selection_tbl.row(cells);
            }

            let mut out_terms: Vec<Words> = Vec::new();
            if outcome_intercept {
                out_terms.push(Words::same("(Intercept)"));
            }
            for name in &outcome_preds {
                out_terms.push(Words::same(name));
            }
            out_terms.push(Words::same("lambda"));
            for j in 0..out_terms.len() {
                let (est, se) = match &fit {
                    Some((b, s, _, _)) => (b[j], s[j]),
                    None => (None, None),
                };
                let (z, pv) = z_p(est, se);
                let reason = outcome_blocked.clone().unwrap_or_else(reason_singular);
                let mut cells = lead.clone();
                cells.push(Cell::Words(out_terms[j].clone()));
                cells.push(opt_cell(est, &reason));
                cells.push(opt_cell(se, &reason_singular()));
                cells.push(opt_cell(z, &reason_singular()));
                cells.push(opt_cell(pv, &reason_singular()));
                coefficients.row(cells);
            }

            let stats: [(&str, Option<f64>); 6] = [
                ("n_probit", Some(sel_rows.len() as f64)),
                ("n_selected", Some(out_rows.len() as f64)),
                ("probit_loglik", probit.as_ref().map(|p| p.loglik)),
                (
                    "probit_iterations",
                    probit.as_ref().map(|p| p.iterations as f64),
                ),
                ("sigma", fit.as_ref().map(|f| f.2)),
                ("rho", fit.as_ref().map(|f| f.3)),
            ];
            for (key, val) in stats {
                let mut cells = lead.clone();
                cells.push(Cell::Words(Words::same(key)));
                cells.push(opt_cell(val, &reason_df()));
                summary.row(cells);
            }
        }
        result.push(coefficients.build());
        result.push(selection_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(TobitMethod);
    registry.register(HeckmanMethod);
}
