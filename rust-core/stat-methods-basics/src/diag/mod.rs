//! `general.diag.roc_auc` and `general.diag.confusion_metrics`:
//! diagnostic accuracy on complete cases. Specification:
//! `docs/literature/diag.md`.

mod coefficients;

pub use coefficients::{
    ConfusionCounts, ConfusionMetrics, RocFit, RocPoint, confusion_metrics, roc,
};

use stat_contract::{
    EngineError, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile, Reference, Slot,
    Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::crosstabs::{Categories, check_categories};
use crate::descriptives::table;
use crate::frame::{check_numeric, groups, level_option, numeric_slot, result_of, split_cells, w};
use crate::reg::{normal_crit, opt_cell, reason_no_cases, reason_weighted, reference, scale_lead};

const OUTCOME: &str = "outcome";
const PREDICTOR: &str = "predictor";
const PREDICTED: &str = "predicted";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(RocMethod);
    registry.register(ConfusionMethod);
}

fn hanley_mcneil_1982(id_used: &'static str, en_used: &'static str) -> Reference {
    reference(
        "hanley_mcneil_1982",
        "Hanley, J. A., & McNeil, B. J. (1982). The meaning and use of the \
         area under a receiver operating characteristic (ROC) curve. \
         Radiology, 143, 29-36.",
        "10.1148/radiology.143.1.7063747",
        id_used,
        en_used,
    )
}

fn delong_1988() -> Reference {
    reference(
        "delong_1988",
        "DeLong, E. R., DeLong, D. M., & Clarke-Pearson, D. L. (1988). \
         Comparing the areas under two or more correlated receiver \
         operating characteristic curves: A nonparametric approach. \
         Biometrics, 44, 837-845.",
        "10.2307/2531595",
        "Variansi nonparametrik DeLong dari area di bawah kurva.",
        "The nonparametric DeLong variance of the area under the curve.",
    )
}

/// The undefined reason when a split group holds a single class only.
fn reason_single_class() -> Words {
    w(
        "kedua kelas tidak terwakili di antara kasus lengkap",
        "both classes are not represented among the complete cases",
    )
}

/// The undefined reason for a metric with a zero denominator.
fn reason_zero_denominator() -> Words {
    w("penyebut metrik nol", "the metric denominator is zero")
}

/// The requested data of one split group, ready for fitting.
struct DiagData {
    lead: Vec<Cell>,
    /// Positive-class indicator of each complete case.
    outcome: Vec<bool>,
    /// ROC scores of the complete cases; empty for the confusion method.
    scores: Vec<f64>,
    /// Predicted-positive indicator; empty for the ROC method.
    predicted: Vec<bool>,
    n_total: usize,
    weighted: bool,
}

impl DiagData {
    fn used(&self) -> usize {
        self.outcome.len()
    }

    /// Why no fit exists before estimation.
    fn pre_reason(&self) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.used() == 0 {
            Some(reason_no_cases())
        } else if self
            .outcome
            .iter()
            .all(|&positive| positive == self.outcome[0])
        {
            Some(reason_single_class())
        } else {
            None
        }
    }
}

/// Builds the groups for the diagnostic methods. `with_predictor`
/// selects the ROC score, otherwise the predicted class is read.
fn build_diag(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
    with_predictor: bool,
) -> Result<Vec<DiagData>, EngineError> {
    let client_groups = groups(cx, result);
    let outcome_name = request.role(OUTCOME).first().cloned().unwrap_or_default();
    let outcome_categories = Categories::new(&cx.data, &outcome_name)?;
    let second_name = if with_predictor {
        request.role(PREDICTOR).first().cloned().unwrap_or_default()
    } else {
        request.role(PREDICTED).first().cloned().unwrap_or_default()
    };
    let second_categories = if with_predictor {
        None
    } else {
        Some(Categories::new(&cx.data, &second_name)?)
    };
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let outcome_codes = outcome_categories.codes(group, &outcome_name)?;
        let second_codes: Option<Vec<Option<usize>>> = match &second_categories {
            Some(categories) => Some(categories.codes(group, &second_name)?),
            None => None,
        };
        let complete: Vec<bool> = if with_predictor {
            group.complete(std::slice::from_ref(&second_name))?
        } else {
            vec![true; outcome_codes.len()]
        };
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| {
                complete[row] && group.weight(row) != 0.0 && outcome_codes[row].is_some()
            })
            .filter(|&row| {
                second_codes
                    .as_ref()
                    .is_none_or(|codes| codes[row].is_some())
            })
            .collect();
        let weighted = kept.iter().any(|&row| group.weight(row) != 1.0);
        let mask: Vec<bool> = {
            let mut mask = vec![false; complete.len()];
            for &row in &kept {
                mask[row] = true;
            }
            mask
        };
        let outcome: Vec<bool> = kept
            .iter()
            .map(|&row| outcome_codes[row] == Some(1))
            .collect();
        let (scores, predicted) = if with_predictor {
            let values = group.values(&second_name, |_| true, |row| mask[row])?;
            (values.values, Vec::new())
        } else {
            let codes = second_codes.as_ref().expect("predicted categories");
            (
                Vec::new(),
                kept.iter().map(|&row| codes[row] == Some(1)).collect(),
            )
        };
        found.push(DiagData {
            lead: split_cells(&group.split),
            outcome,
            scores,
            predicted,
            n_total: complete.len(),
            weighted,
        });
    }
    Ok(found)
}

fn lead_row(data: &DiagData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

fn cases_table(cx: &RunCx<'_>, groups_data: &[DiagData]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(lead_row(
            data,
            vec![
                Cell::Number(data.used() as f64),
                Cell::Number((data.n_total - data.used()) as f64),
            ],
        ));
    }
    cases.build()
}

fn validate_diag(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    with_predictor: bool,
) -> ValidationReport {
    let mut report = ValidationReport::new();
    let second_slot = if with_predictor { PREDICTOR } else { PREDICTED };
    let outcome = request.role(OUTCOME);
    match outcome.len() {
        1 => check_categories(&cx.data, OUTCOME, &outcome[0], 2, &mut report),
        _ => {
            report.push(
                Issue::error(
                    stat_contract::ErrorCode::InvalidRequest,
                    "diperlukan satu variabel hasil",
                    "one outcome variable is needed",
                )
                .with_slot(OUTCOME),
            );
        }
    }
    let second = request.role(second_slot);
    match second.len() {
        1 => {
            if with_predictor {
                report
                    .issues
                    .extend(check_numeric(cx, second, PREDICTOR).issues);
            } else {
                check_categories(&cx.data, PREDICTED, &second[0], 2, &mut report);
            }
        }
        _ => {
            let (id, en) = if with_predictor {
                (
                    "diperlukan satu variabel prediktor",
                    "one predictor variable is needed",
                )
            } else {
                (
                    "diperlukan satu variabel prediksi",
                    "one predicted variable is needed",
                )
            };
            report.push(
                Issue::error(stat_contract::ErrorCode::InvalidRequest, id, en)
                    .with_slot(second_slot),
            );
        }
    }
    if outcome.len() == 1 && second.len() == 1 && outcome[0] == second[0] {
        let (id, en) = if with_predictor {
            (
                "Hasil dan prediktor harus variabel yang berbeda.",
                "Outcome and predictor must be different variables.",
            )
        } else {
            (
                "Hasil dan prediksi harus variabel yang berbeda.",
                "Outcome and predicted must be different variables.",
            )
        };
        report.push(
            Issue::error(stat_contract::ErrorCode::InvalidRequest, id, en)
                .with_slot(second_slot)
                .with_column(&second[0]),
        );
    }
    report
}

fn run_roc(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
) -> Result<MethodResult, EngineError> {
    let mut result = result_of(descriptor);
    let groups_data = build_diag(cx, &mut result, request, true)?;
    result.push(cases_table(cx, &groups_data));
    let zcrit = normal_crit(request);
    let mut curve = table("curve", w("Kurva ROC", "ROC curve"), &scale_lead(cx))
        .column(Column::num("threshold", w("Ambang", "Threshold"), 4))
        .column(Column::num(
            "sensitivity",
            w("Sensitivitas", "Sensitivity"),
            4,
        ))
        .column(Column::num(
            "specificity",
            w("Spesifisitas", "Specificity"),
            4,
        ))
        .column(Column::num("youden", w("Youden", "Youden"), 4));
    let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::int("n_positive", w("N positif", "N positive")))
        .column(Column::int("n_negative", w("N negatif", "N negative")))
        .column(Column::num("auc", w("AUC", "AUC"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 4))
        .column(Column::num(
            "best_threshold",
            w("Ambang terbaik", "Best threshold"),
            4,
        ))
        .column(Column::num(
            "best_sensitivity",
            w("Sensitivitas terbaik", "Best sensitivity"),
            4,
        ))
        .column(Column::num(
            "best_specificity",
            w("Spesifisitas terbaik", "Best specificity"),
            4,
        ));
    for data in &groups_data {
        cx.check_cancelled()?;
        let blocked = data.pre_reason();
        let positive: Vec<f64> = data
            .outcome
            .iter()
            .zip(&data.scores)
            .filter(|&(is_positive, _)| *is_positive)
            .map(|(_, &score)| score)
            .collect();
        let negative: Vec<f64> = data
            .outcome
            .iter()
            .zip(&data.scores)
            .filter(|&(is_positive, _)| !*is_positive)
            .map(|(_, &score)| score)
            .collect();
        let fit: Option<RocFit> = match &blocked {
            Some(_) => None,
            None => Some(roc(&positive, &negative, zcrit)),
        };
        match (&fit, &blocked) {
            (Some(fitted), None) => {
                for point in &fitted.points {
                    curve.row(lead_row(
                        data,
                        vec![
                            Cell::Number(point.threshold),
                            Cell::Number(point.sensitivity),
                            Cell::Number(point.specificity),
                            Cell::Number(point.youden),
                        ],
                    ));
                }
            }
            (None, Some(reason)) => {
                let mut thresholds: Vec<f64> = data.scores.clone();
                thresholds.sort_by(|a, b| b.total_cmp(a));
                thresholds.dedup();
                for threshold in thresholds {
                    curve.row(lead_row(
                        data,
                        vec![
                            Cell::Number(threshold),
                            Cell::Undefined(reason.clone()),
                            Cell::Undefined(reason.clone()),
                            Cell::Undefined(reason.clone()),
                        ],
                    ));
                }
            }
            _ => {}
        }
        let reason = blocked.clone().unwrap_or_else(reason_single_class);
        let cell_of = |value: Option<f64>| opt_cell(value, &reason);
        summary.row(lead_row(
            data,
            vec![
                Cell::Number(positive.len() as f64),
                Cell::Number(negative.len() as f64),
                cell_of(fit.as_ref().map(|fitted| fitted.auc)),
                cell_of(fit.as_ref().map(|fitted| fitted.se)),
                cell_of(fit.as_ref().map(|fitted| fitted.lower)),
                cell_of(fit.as_ref().map(|fitted| fitted.upper)),
                cell_of(fit.as_ref().map(|fitted| fitted.best_threshold)),
                cell_of(fit.as_ref().map(|fitted| fitted.best_sensitivity)),
                cell_of(fit.as_ref().map(|fitted| fitted.best_specificity)),
            ],
        ));
    }
    result.push(curve.build());
    result.push(summary.build());
    Ok(result)
}

fn run_confusion(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
) -> Result<MethodResult, EngineError> {
    let mut result = result_of(descriptor);
    let groups_data = build_diag(cx, &mut result, request, false)?;
    result.push(cases_table(cx, &groups_data));
    let mut confusion = table(
        "confusion",
        w("Matriks konfusi", "Confusion matrix"),
        &scale_lead(cx),
    )
    .column(Column::int(
        "true_positive",
        w("Positif benar", "True positive"),
    ))
    .column(Column::int(
        "false_positive",
        w("Positif salah", "False positive"),
    ))
    .column(Column::int(
        "true_negative",
        w("Negatif benar", "True negative"),
    ))
    .column(Column::int(
        "false_negative",
        w("Negatif salah", "False negative"),
    ));
    let mut metrics = table("metrics", w("Metrik", "Metrics"), &scale_lead(cx))
        .column(Column::num(
            "sensitivity",
            w("Sensitivitas", "Sensitivity"),
            4,
        ))
        .column(Column::num(
            "specificity",
            w("Spesifisitas", "Specificity"),
            4,
        ))
        .column(Column::num(
            "positive_predictive_value",
            w("Nilai duga positif", "Positive predictive value"),
            4,
        ))
        .column(Column::num(
            "negative_predictive_value",
            w("Nilai duga negatif", "Negative predictive value"),
            4,
        ))
        .column(Column::num("accuracy", w("Akurasi", "Accuracy"), 4))
        .column(Column::num(
            "balanced_accuracy",
            w("Akurasi seimbang", "Balanced accuracy"),
            4,
        ))
        .column(Column::num("f1", w("F1", "F1"), 4))
        .column(Column::num(
            "matthews_correlation",
            w("Korelasi Matthews", "Matthews correlation"),
            4,
        ))
        .column(Column::num("kappa", w("Kappa Cohen", "Cohen's kappa"), 4));
    for data in &groups_data {
        cx.check_cancelled()?;
        let mut counts = ConfusionCounts {
            true_positive: 0,
            false_positive: 0,
            true_negative: 0,
            false_negative: 0,
        };
        for (&actual, &predicted) in data.outcome.iter().zip(&data.predicted) {
            match (actual, predicted) {
                (true, true) => counts.true_positive += 1,
                (false, true) => counts.false_positive += 1,
                (false, false) => counts.true_negative += 1,
                (true, false) => counts.false_negative += 1,
            }
        }
        confusion.row(lead_row(
            data,
            vec![
                Cell::Number(counts.true_positive as f64),
                Cell::Number(counts.false_positive as f64),
                Cell::Number(counts.true_negative as f64),
                Cell::Number(counts.false_negative as f64),
            ],
        ));
        let blocked = data.pre_reason();
        let fitted = blocked.is_none().then(|| confusion_metrics(&counts));
        let reason = blocked.unwrap_or_else(reason_zero_denominator);
        let metric = |value: Option<f64>| opt_cell(value, &reason);
        metrics.row(lead_row(
            data,
            vec![
                metric(fitted.as_ref().and_then(|m| m.sensitivity)),
                metric(fitted.as_ref().and_then(|m| m.specificity)),
                metric(fitted.as_ref().and_then(|m| m.positive_predictive_value)),
                metric(fitted.as_ref().and_then(|m| m.negative_predictive_value)),
                metric(fitted.as_ref().and_then(|m| m.accuracy)),
                metric(fitted.as_ref().and_then(|m| m.balanced_accuracy)),
                metric(fitted.as_ref().and_then(|m| m.f1)),
                metric(fitted.as_ref().and_then(|m| m.matthews_correlation)),
                metric(fitted.as_ref().and_then(|m| m.kappa)),
            ],
        ));
    }
    result.push(confusion.build());
    result.push(metrics.build());
    Ok(result)
}

struct RocMethod;

impl Method for RocMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.diag.roc_auc",
            "Kurva ROC dan area di bawah kurva",
            "ROC curve and area under the curve",
        )
        .with_description(
            "Kurva karakteristik operasi penerima pada kasus lengkap: \
             sensitivitas dan spesifisitas pada setiap ambang skor \
             teramati, area di bawah kurva dengan galat baku DeLong dan \
             intervalnya, serta titik operasi optimal Youden.",
            "Receiver operating characteristic curve on complete cases: \
             sensitivity and specificity at every observed score threshold, \
             the area under the curve with its DeLong standard error and \
             interval, and the Youden-optimal operating point.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(OUTCOME, "Hasil", "Outcome").with_count(1, Some(1)))
        .with_slot(numeric_slot(PREDICTOR, "Prediktor", "Predictor").with_count(1, Some(1)))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &["pROC on aSAH (outcome Poor against Good, predictor s100b; \
                 41 cases, 72 controls) as printed: area under the curve \
                 0.7314 with DeLong 95% confidence interval 0.6301 to \
                 0.8326; AUC, DeLong interval and Youden point recomputed with scikit-learn 1.9.1 (P-103); see docs/literature/diag.md"],
        )
        .with_reference(hanley_mcneil_1982(
            "Kurva ROC, area di bawahnya, dan nilai tercetak pada data aSAH.",
            "The ROC curve, its area, and printed values on the aSAH data.",
        ))
        .with_reference(delong_1988())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_roc(cx, request, self.descriptor())
    }
}

struct ConfusionMethod;

impl Method for ConfusionMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.diag.confusion_metrics",
            "Metrik matriks konfusi",
            "Confusion matrix metrics",
        )
        .with_description(
            "Metrik klasifikasi dari hitungan konfusi pada kasus lengkap: \
             sensitivitas, spesifisitas, nilai duga, akurasi, akurasi \
             seimbang, F1, korelasi Matthews, dan kappa Cohen.",
            "Classification metrics from the confusion counts on complete \
             cases: sensitivity, specificity, predictive values, accuracy, \
             balanced accuracy, F1, Matthews correlation and Cohen's kappa.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(OUTCOME, "Hasil", "Outcome").with_count(1, Some(1)))
        .with_slot(Slot::new(PREDICTED, "Prediksi", "Predicted").with_count(1, Some(1)))
        .with_verification(
            VerificationLevel::Published,
            &["R caret confusionMatrix on the documented example (231 \
                 true positives, 27 false negatives, 32 false positives, \
                 54 true negatives) as printed: sensitivity 0.8953488, \
                 specificity 0.6279070, positive predictive value \
                 0.8783270, accuracy 0.8284883721, kappa 0.5335968379 and \
                 balanced accuracy 0.7616279; metrics recomputed with scikit-learn 1.9.1 (P-103); see docs/literature/diag.md"],
        )
        .with_reference(hanley_mcneil_1982(
            "Definisi sensitivitas, spesifisitas, dan nilai duga untuk \
             klasifikasi diagnostik biner.",
            "Definitions of sensitivity, specificity and predictive values \
             for a binary diagnostic classification.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_confusion(cx, request, self.descriptor())
    }
}
