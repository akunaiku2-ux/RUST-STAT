//! Diagnostic accuracy cores: the ROC curve with its trapezoidal
//! (Mann-Whitney) area and DeLong standard error, and the confusion
//! count metrics. Specification: `docs/literature/diag.md`.

use crate::reg::coefficients::total;

/// One operating point of an ROC curve.
pub struct RocPoint {
    pub threshold: f64,
    pub sensitivity: f64,
    pub specificity: f64,
    pub youden: f64,
}

/// An ROC fit: the curve points, the area with its DeLong standard
/// error and Wald interval, and the Youden-optimal operating point.
pub struct RocFit {
    pub points: Vec<RocPoint>,
    pub auc: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
    pub best_threshold: f64,
    pub best_sensitivity: f64,
    pub best_specificity: f64,
    pub n_positive: usize,
    pub n_negative: usize,
}

/// The share of `sorted` below `value`, and the share equal to it.
fn below_and_equal(sorted: &[f64], value: f64) -> (usize, usize) {
    let below = sorted.partition_point(|&candidate| candidate < value);
    let through = sorted.partition_point(|&candidate| candidate <= value);
    (below, through - below)
}

/// The sample variance (denominator n - 1); 0 for fewer than two cases.
fn sample_variance(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let mean = total(values.iter().copied()) / values.len() as f64;
    total(values.iter().map(|&value| (value - mean) * (value - mean))) / (values.len() - 1) as f64
}

/// The ROC curve of the positive-class `scores` against the
/// negative-class `scores`. Both slices must be non-empty. A case is
/// predicted positive when its score is at least the threshold.
pub fn roc(positive: &[f64], negative: &[f64], zcrit: f64) -> RocFit {
    let n_positive = positive.len();
    let n_negative = negative.len();
    let mut pos_sorted: Vec<f64> = positive.to_vec();
    let mut neg_sorted: Vec<f64> = negative.to_vec();
    pos_sorted.sort_by(|a, b| a.total_cmp(b));
    neg_sorted.sort_by(|a, b| a.total_cmp(b));

    // DeLong placements and the Mann-Whitney area.
    let v10: Vec<f64> = positive
        .iter()
        .map(|&score| {
            let (below, equal) = below_and_equal(&neg_sorted, score);
            (below as f64 + 0.5 * equal as f64) / n_negative as f64
        })
        .collect();
    let v01: Vec<f64> = negative
        .iter()
        .map(|&score| {
            let (below, equal) = below_and_equal(&pos_sorted, score);
            (n_positive - below - equal) as f64 + 0.5 * equal as f64
        })
        .map(|count| count / n_positive as f64)
        .collect();
    let auc = total(v10.iter().copied()) / n_positive as f64;
    let variance =
        sample_variance(&v10) / n_positive as f64 + sample_variance(&v01) / n_negative as f64;
    let se = variance.max(0.0).sqrt();

    // Operating points at the distinct observed scores, descending.
    let mut thresholds: Vec<f64> = positive.iter().chain(negative.iter()).copied().collect();
    thresholds.sort_by(|a, b| b.total_cmp(a));
    thresholds.dedup();
    let points: Vec<RocPoint> = thresholds
        .iter()
        .map(|&threshold| {
            let (pos_below, _) = below_and_equal(&pos_sorted, threshold);
            let (neg_below, _) = below_and_equal(&neg_sorted, threshold);
            let sensitivity = (n_positive - pos_below) as f64 / n_positive as f64;
            let specificity = neg_below as f64 / n_negative as f64;
            RocPoint {
                threshold,
                sensitivity,
                specificity,
                youden: sensitivity + specificity - 1.0,
            }
        })
        .collect();
    // The smallest threshold attaining the maximal Youden index.
    let mut best = points.last().expect("both classes are non-empty");
    for point in points.iter().rev() {
        if point.youden > best.youden {
            best = point;
        }
    }
    let best_threshold = best.threshold;
    let best_sensitivity = best.sensitivity;
    let best_specificity = best.specificity;
    RocFit {
        lower: (auc - zcrit * se).clamp(0.0, 1.0),
        upper: (auc + zcrit * se).clamp(0.0, 1.0),
        points,
        auc,
        se,
        best_threshold,
        best_sensitivity,
        best_specificity,
        n_positive,
        n_negative,
    }
}

/// The four confusion counts.
pub struct ConfusionCounts {
    pub true_positive: usize,
    pub false_positive: usize,
    pub true_negative: usize,
    pub false_negative: usize,
}

/// Classification metrics derived from the confusion counts; each
/// metric is `None` when its denominator is zero.
pub struct ConfusionMetrics {
    pub sensitivity: Option<f64>,
    pub specificity: Option<f64>,
    pub positive_predictive_value: Option<f64>,
    pub negative_predictive_value: Option<f64>,
    pub accuracy: Option<f64>,
    pub balanced_accuracy: Option<f64>,
    pub f1: Option<f64>,
    pub matthews_correlation: Option<f64>,
    pub kappa: Option<f64>,
}

fn ratio(numerator: usize, denominator: usize) -> Option<f64> {
    (denominator > 0).then(|| numerator as f64 / denominator as f64)
}

/// The confusion metrics of the counts.
pub fn confusion_metrics(counts: &ConfusionCounts) -> ConfusionMetrics {
    let ConfusionCounts {
        true_positive: tp,
        false_positive: fp,
        true_negative: tn,
        false_negative: fn_,
    } = *counts;
    let (tp, fp, tn, fn_) = (tp as f64, fp as f64, tn as f64, fn_ as f64);
    let sensitivity = ratio(
        counts.true_positive,
        counts.true_positive + counts.false_negative,
    );
    let specificity = ratio(
        counts.true_negative,
        counts.true_negative + counts.false_positive,
    );
    let accuracy = ratio(
        counts.true_positive + counts.true_negative,
        counts.true_positive + counts.false_positive + counts.true_negative + counts.false_negative,
    );
    let balanced_accuracy = match (sensitivity, specificity) {
        (Some(sens), Some(spec)) => Some(0.5 * (sens + spec)),
        _ => None,
    };
    let f1 = ratio(
        2 * counts.true_positive,
        2 * counts.true_positive + counts.false_positive + counts.false_negative,
    );
    let mcc_denominator = (tp + fp) * (tp + fn_) * (tn + fp) * (tn + fn_);
    let matthews_correlation =
        (mcc_denominator > 0.0).then(|| (tp * tn - fp * fn_) / mcc_denominator.sqrt());
    let kappa = match accuracy {
        Some(po) => {
            let n = tp + fp + tn + fn_;
            let pe = ((tp + fn_) * (tp + fp) + (tn + fp) * (tn + fn_)) / (n * n);
            (1.0 - pe != 0.0).then(|| (po - pe) / (1.0 - pe))
        }
        None => None,
    };
    ConfusionMetrics {
        sensitivity,
        specificity,
        positive_predictive_value: ratio(
            counts.true_positive,
            counts.true_positive + counts.false_positive,
        ),
        negative_predictive_value: ratio(
            counts.true_negative,
            counts.true_negative + counts.false_negative,
        ),
        accuracy,
        balanced_accuracy,
        f1,
        matthews_correlation,
        kappa,
    }
}
