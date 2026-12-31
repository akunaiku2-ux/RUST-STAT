//! `general.glm`: count generalised linear models — Poisson and negative
//! binomial regression with log link. Specification:
//! `docs/literature/glm.md`.

mod coefficients;

pub use coefficients::{NegBin, Poisson, negbin, poisson};

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::descriptives::table;
use crate::frame::{level_option, numeric_slot, result_of, w};
use crate::reg::{
    PREDICTORS, RegData, aic, build_numeric, cases_table, intercept_option_spec,
    nelder_wedderburn_1972, normal_crit, opt_cell, p_z, reason_df, reason_singular, reference,
    response_slot, row_of, scale_lead, validate_regression,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PoissonMethod);
    registry.register(NegBinMethod);
}

fn lawless_1987() -> Reference {
    reference(
        "lawless_1987",
        "Lawless, J. F. (1987). Negative binomial and mixed Poisson regression. \
         Canadian Journal of Statistics, 15, 209-225.",
        "10.2307/3314912",
        "Regresi binomial negatif dengan parameter dispersi theta.",
        "Negative binomial regression with dispersion parameter theta.",
    )
}

/// The reason a response is not a count of non-negative integers.
fn reason_count() -> Words {
    w(
        "variabel terikat harus berupa hitungan bilangan bulat non-negatif",
        "the response must consist of non-negative integer counts",
    )
}

/// Blocks a group before fitting: weights, empty groups or non-count responses.
fn count_reason(data: &RegData) -> Option<Words> {
    if let Some(reason) = data.pre_reason() {
        return Some(reason);
    }
    if data
        .y
        .iter()
        .any(|&v| !v.is_finite() || v < 0.0 || v != v.trunc())
    {
        return Some(reason_count());
    }
    None
}

/// Coefficient cells (estimate, SE, z, p, bounds) of one term.
fn term_cells(estimate: Option<f64>, se: Option<f64>, crit: f64, reason: &Words) -> Vec<Cell> {
    let (z, p_value) = match (estimate, se) {
        (Some(b), Some(s)) if s > 0.0 => {
            let z = b / s;
            (Some(z), Some(p_z(z)))
        }
        _ => (None, None),
    };
    let lower = match (estimate, se) {
        (Some(b), Some(s)) => Some(b - crit * s),
        _ => None,
    };
    let upper = match (estimate, se) {
        (Some(b), Some(s)) => Some(b + crit * s),
        _ => None,
    };
    vec![
        opt_cell(estimate, reason),
        opt_cell(se, reason),
        opt_cell(z, reason),
        opt_cell(p_value, reason),
        opt_cell(lower, reason),
        opt_cell(upper, reason),
    ]
}

fn coefficients_table(cx: &RunCx<'_>) -> TableBuilder {
    table(
        "coefficients",
        w("Koefisien", "Coefficients"),
        &scale_lead(cx),
    )
    .column(Column::text("term", w("Istilah", "Term")))
    .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
    .column(Column::num("se", w("Galat baku", "Std. error"), 4))
    .column(Column::num("z", w("z", "z"), 4))
    .column(Column::p("p", w("p", "p")))
    .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
    .column(Column::num("upper", w("Batas atas", "Upper bound"), 4))
    .column(Column::num("irr", w("IRR", "IRR"), 4))
}

fn cases_rows_table(cx: &RunCx<'_>) -> TableBuilder {
    table("cases_rows", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::num("observed", w("Teramati", "Observed"), 4))
        .column(Column::num("fitted", w("Nilai taksiran", "Fitted"), 4))
}

struct PoissonMethod;

impl Method for PoissonMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.glm.poisson",
            "Regresi Poisson",
            "Poisson regression",
        )
        .with_description(
            "Regresi Poisson dengan tautan log pada kasus lengkap: koefisien \
             dengan galat baku, statistik z, nilai p, interval kepercayaan, \
             rasio laju insidens, deviance, dan nilai taksiran.",
            "Poisson regression with log link on complete cases: coefficients \
             with standard errors, z statistics, p-values, confidence \
             intervals, incidence rate ratios, deviance, and fitted values.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(intercept_option_spec())
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "R glm(count ~ spray, InsectSprays, family = poisson) as printed: \
                 coefficients 2.67415 and 0.05588 with standard errors 0.07581 and \
                 0.10574, null deviance 409.041 on 71 df, residual deviance 98.329 \
                 on 66 df, AIC 376.59; recomputed with statsmodels 0.15.0 (P-102); see docs/literature/glm.md",
            ],
        )
        .with_reference(nelder_wedderburn_1972())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, true, usize::MAX)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));

        let mut coefficients = coefficients_table(cx);
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("df_residual", w("db residual", "Residual df")))
            .column(Column::num(
                "loglik",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::num(
                "null_loglik",
                w("Loglik. nol", "Null log-likelihood"),
                4,
            ))
            .column(Column::num("aic", w("AIC", "AIC"), 4))
            .column(Column::num("deviance", w("Deviance", "Deviance"), 4))
            .column(Column::num(
                "null_deviance",
                w("Deviance nol", "Null deviance"),
                4,
            ))
            .column(Column::num(
                "dispersion",
                w("Dispersi Pearson", "Pearson dispersion"),
                4,
            ));
        let mut cases_rows = cases_rows_table(cx);
        let crit = normal_crit(request);

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = count_reason(data);
            let fit: Option<Poisson> = match &blocked {
                Some(_) => None,
                None => poisson(&data.x, &data.y),
            };
            let reason = blocked.unwrap_or_else(reason_singular);
            let terms = data.x.columns();
            let df_residual = data.used().saturating_sub(terms);
            for (j, label) in data.term_labels.iter().enumerate() {
                let estimate = fit.as_ref().map(|f| f.beta[j]);
                let se = fit.as_ref().and_then(|f| f.se[j]);
                let mut cells = vec![Cell::Words(label.clone())];
                cells.extend(term_cells(estimate, se, crit, &reason));
                cells.push(opt_cell(estimate.map(libm::exp), &reason));
                coefficients.row(row_of(data, cells));
            }
            let dispersion = match &fit {
                Some(f) if df_residual > 0 => Some(f.pearson_chi2 / df_residual as f64),
                _ => None,
            };
            let (loglik, null_loglik, aic_value, deviance, null_deviance) = match &fit {
                Some(f) => (
                    Some(f.loglik),
                    Some(f.null_loglik),
                    Some(aic(f.loglik, terms)),
                    Some(f.deviance),
                    Some(f.null_deviance),
                ),
                None => (None, None, None, None, None),
            };
            summary.row(row_of(
                data,
                vec![
                    Cell::Number(data.used() as f64),
                    Cell::Number(df_residual as f64),
                    opt_cell(loglik, &reason),
                    opt_cell(null_loglik, &reason),
                    opt_cell(aic_value, &reason),
                    opt_cell(deviance, &reason),
                    opt_cell(null_deviance, &reason),
                    opt_cell(dispersion, &reason_df()),
                ],
            ));
            for i in 0..data.used() {
                let fitted_cell = match &fit {
                    Some(f) => Cell::Number(f.fitted[i]),
                    None => Cell::Undefined(reason.clone()),
                };
                cases_rows.row(row_of(
                    data,
                    vec![
                        Cell::Number(data.case_numbers[i] as f64),
                        Cell::Number(data.y[i]),
                        fitted_cell,
                    ],
                ));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        result.push(cases_rows.build());
        Ok(result)
    }
}

struct NegBinMethod;

impl Method for NegBinMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.glm.negbin",
            "Regresi binomial negatif",
            "Negative binomial regression",
        )
        .with_description(
            "Regresi binomial negatif NB2 dengan tautan log pada kasus lengkap: \
             koefisien dengan galat baku, statistik z, nilai p, interval \
             kepercayaan, rasio laju insidens, parameter dispersi theta, \
             deviance, dan nilai taksiran.",
            "Negative binomial (NB2) regression with log link on complete \
             cases: coefficients with standard errors, z statistics, p-values, \
             confidence intervals, incidence rate ratios, the dispersion \
             parameter theta, deviance, and fitted values.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(intercept_option_spec())
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "R glm.nb(count ~ spray, InsectSprays) as printed: intercept \
                 2.67415 with standard error 0.09334, theta 28.0995 with standard \
                 error 17.7, null deviance 313.444, AIC 374.22; see \
                 docs/literature/glm.md",
            ],
        )
        .with_reference(nelder_wedderburn_1972())
        .with_reference(lawless_1987())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, true, usize::MAX)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));

        let mut coefficients = coefficients_table(cx);
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("df_residual", w("db residual", "Residual df")))
            .column(Column::num(
                "loglik",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::num(
                "null_loglik",
                w("Loglik. nol", "Null log-likelihood"),
                4,
            ))
            .column(Column::num("aic", w("AIC", "AIC"), 4))
            .column(Column::num("deviance", w("Deviance", "Deviance"), 4))
            .column(Column::num(
                "null_deviance",
                w("Deviance nol", "Null deviance"),
                4,
            ))
            .column(Column::num(
                "dispersion",
                w("Dispersi Pearson", "Pearson dispersion"),
                4,
            ))
            .column(Column::num("theta", w("Theta", "Theta"), 4))
            .column(Column::num(
                "theta_se",
                w("Galat baku theta", "Theta std. error"),
                4,
            ));
        let mut cases_rows = cases_rows_table(cx);
        let crit = normal_crit(request);

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = count_reason(data);
            let fit: Option<NegBin> = match &blocked {
                Some(_) => None,
                None => negbin(&data.x, &data.y),
            };
            let reason = blocked.unwrap_or_else(reason_singular);
            let terms = data.x.columns();
            let df_residual = data.used().saturating_sub(terms);
            for (j, label) in data.term_labels.iter().enumerate() {
                let estimate = fit.as_ref().map(|f| f.beta[j]);
                let se = fit.as_ref().and_then(|f| f.se[j]);
                let mut cells = vec![Cell::Words(label.clone())];
                cells.extend(term_cells(estimate, se, crit, &reason));
                cells.push(opt_cell(estimate.map(libm::exp), &reason));
                coefficients.row(row_of(data, cells));
            }
            let dispersion = match &fit {
                Some(f) if df_residual > 0 => Some(f.pearson_chi2 / df_residual as f64),
                _ => None,
            };
            let (loglik, null_loglik, aic_value, deviance, null_deviance, theta, theta_se) =
                match &fit {
                    Some(f) => (
                        Some(f.loglik),
                        Some(f.null_loglik),
                        Some(aic(f.loglik, terms + 1)),
                        Some(f.deviance),
                        Some(f.null_deviance),
                        Some(f.theta),
                        f.se_theta,
                    ),
                    None => (None, None, None, None, None, None, None),
                };
            summary.row(row_of(
                data,
                vec![
                    Cell::Number(data.used() as f64),
                    Cell::Number(df_residual as f64),
                    opt_cell(loglik, &reason),
                    opt_cell(null_loglik, &reason),
                    opt_cell(aic_value, &reason),
                    opt_cell(deviance, &reason),
                    opt_cell(null_deviance, &reason),
                    opt_cell(dispersion, &reason_df()),
                    opt_cell(theta, &reason),
                    opt_cell(theta_se, &reason),
                ],
            ));
            for i in 0..data.used() {
                let fitted_cell = match &fit {
                    Some(f) => Cell::Number(f.fitted[i]),
                    None => Cell::Undefined(reason.clone()),
                };
                cases_rows.row(row_of(
                    data,
                    vec![
                        Cell::Number(data.case_numbers[i] as f64),
                        Cell::Number(data.y[i]),
                        fitted_cell,
                    ],
                ));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        result.push(cases_rows.build());
        Ok(result)
    }
}
