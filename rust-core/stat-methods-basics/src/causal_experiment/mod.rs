//! `causal.experiment`: difference-in-means for completely
//! randomised experiments. Specification:
//! `docs/literature/causal-experiment.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::causal_did::{push_summary_row, summary_table, z_p};
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, w};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];
const RESPONSE: &str = "response";
const TREATMENT: &str = "treatment";

fn err_invalid(en: &str, id: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, en.to_string(), id.to_string())
}

struct DimFrame {
    y: Vec<f64>,
    treat: Vec<bool>,
    n: usize,
}

fn dim_frame(
    group: &crate::frame::Group<'_>,
    request: &MethodRequest,
) -> Result<DimFrame, EngineError> {
    let names = vec![
        request.role(RESPONSE).first().cloned().unwrap_or_default(),
        request.role(TREATMENT).first().cloned().unwrap_or_default(),
    ];
    let raw = crate::econ_ts::series(group, &names)?;
    let (y, tvals) = (&raw[0], &raw[1]);
    if tvals.iter().any(|&v| v != 0.0 && v != 1.0) {
        return Err(err_invalid(
            "Kolom perlakuan harus berisi 0 dan 1.",
            "The treatment column must contain only 0 and 1.",
        ));
    }
    let treat: Vec<bool> = tvals.iter().map(|&v| v == 1.0).collect();
    if !treat.iter().any(|&b| b) || treat.iter().all(|&b| b) {
        return Err(err_invalid(
            "Kedua kelompok perlakuan dan kontrol harus ada.",
            "Both treated and control units are required.",
        ));
    }
    Ok(DimFrame {
        y: y.clone(),
        treat,
        n: y.len(),
    })
}

fn validate_dim(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report.merge(check_numeric(cx, request.role(TREATMENT), TREATMENT));
    report
}

fn arm_stats(values: &[f64]) -> (Option<f64>, Option<f64>) {
    if values.is_empty() {
        return (None, None);
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    if !mean.is_finite() {
        return (None, None);
    }
    let var = if values.len() >= 2 {
        let v =
            values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (values.len() - 1) as f64;
        if v.is_finite() && v >= 0.0 {
            Some(v)
        } else {
            None
        }
    } else {
        None
    };
    (Some(mean), var)
}

fn effect_table(lead: &[Column]) -> stat_report::TableBuilder {
    table("effect", w("Efek", "Effect"), lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
}

fn num_cell(v: Option<f64>, reason: &Words) -> Cell {
    match v {
        Some(x) if x.is_finite() => Cell::Number(x),
        _ => Cell::Undefined(reason.clone()),
    }
}

fn push_effect_row(
    builder: &mut stat_report::TableBuilder,
    split: &[Words],
    term: &str,
    estimate: Option<f64>,
    se: Option<f64>,
) {
    let (z, p) = z_p(estimate, se);
    let reason = reason_absorbed();
    let mut row = split_cells(split);
    row.push(Cell::Words(Words::same(term)));
    row.push(num_cell(estimate, &reason));
    row.push(num_cell(se, &reason));
    row.push(num_cell(z, &reason));
    row.push(num_cell(p, &reason));
    builder.row(row);
}

fn ref_imbens_rubin() -> stat_contract::Reference {
    crate::reg::reference(
        "imbens_rubin_2015",
        "Imbens, G. W., & Rubin, D. B. (2015). Causal inference for statistics, social, and biomedical sciences: An introduction. Cambridge University Press.",
        "10.1017/CBO9781139025751",
        "Eksperimen teracak lengkap dan penaksir selisih rerata.",
        "Completely randomised experiments and the difference-in-means estimator.",
    )
}

// ---------------------------------------------------------------------
// difference_in_means
// ---------------------------------------------------------------------

struct DimMethod;

impl Method for DimMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "causal.experiment.difference_in_means",
            "Selisih rerata (eksperimen teracak)",
            "Difference-in-means (randomised experiment)",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(RESPONSE, "Respons", "Response").with_count(1, Some(1)))
        .with_slot(numeric_slot(TREATMENT, "Perlakuan", "Treatment").with_count(1, Some(1)))
        .with_description(
            "Selisih rerata hasil antara kelompok perlakuan dan kontrol beserta galat baku Neyman.",
            "Difference in means between treated and control groups with the Neyman standard error.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct numpy implementation on synthetic randomised experiment (n=200): ATE 0.61769226 (SE 0.15895714); recomputed with numpy 2.4.6 (P-105); see docs/literature/causal-experiment.md"],
        )
        .with_reference(ref_imbens_rubin())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_dim(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut effect_tbl = effect_table(&lead);
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = dim_frame(group, request)?;
            let y1: Vec<f64> = frame
                .y
                .iter()
                .zip(frame.treat.iter())
                .filter(|pair| *pair.1)
                .map(|pair| *pair.0)
                .collect();
            let y0: Vec<f64> = frame
                .y
                .iter()
                .zip(frame.treat.iter())
                .filter(|pair| !*pair.1)
                .map(|pair| *pair.0)
                .collect();
            let (mean1, var1) = arm_stats(&y1);
            let (mean0, var0) = arm_stats(&y0);
            let est = match (mean1, mean0) {
                (Some(m1), Some(m0)) => Some(m1 - m0),
                _ => None,
            };
            let se = match (var1, var0) {
                (Some(v1), Some(v0)) => {
                    let v = v1 / y1.len() as f64 + v0 / y0.len() as f64;
                    if v.is_finite() && v >= 0.0 {
                        Some(v.sqrt())
                    } else {
                        None
                    }
                }
                _ => None,
            };
            push_effect_row(&mut effect_tbl, &group.split, "ATE", est, se);
            let reason = reason_absorbed();
            for (key, val) in [
                ("n", Some(frame.n as f64)),
                ("treated", Some(y1.len() as f64)),
                ("controls", Some(y0.len() as f64)),
                ("mean_treated", mean1),
                ("mean_control", mean0),
            ] {
                push_summary_row(&mut summary, &group.split, key, val, &reason);
            }
        }
        result.push(effect_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(DimMethod);
}
