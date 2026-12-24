use stat_linalg::Matrix;
use stat_resample::{Observe, Streams, WildWeights, replicate};

use crate::error::ModelError;
use crate::linear::LinearModel;
use crate::sandwich::{Share, dot, groups};

/// Statistics closer than this count as equal; see [`WildTest::ties`].
const TIE: f64 = 1e-10;

/// How the bootstrap samples of [`WildCluster`] are generated (MacKinnon, Nielsen and Webb 2023,
/// doi:10.1002/jae.2969).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WildScores {
    /// The samples satisfy the hypothesis. This is usually more reliable, but the replicates are not
    /// valid for other hypotheses or for a confidence interval.
    pub restricted: bool,
    /// Residuals of a cluster come from a fit without it, which undoes the overfitting of clusters
    /// with much influence. The literature calls these variants WCR-S and WCU-S, and WCR-C and
    /// WCU-C without the adjustment.
    pub adjusted: bool,
}

/// Wild cluster bootstrap test of a single linear hypothesis on the coefficients.
///
/// The t statistic uses the CR1 covariance. The errors of a cluster are multiplied by a common random
/// weight. Few clusters, very unequal ones, or few treated ones make all variants unreliable.
///
/// ```
/// use stat_linalg::Matrix;
/// use stat_model::{LinearModel, WildCluster, WildScores};
/// use stat_resample::{Streams, WildWeights, unobserved};
///
/// let x = Matrix::from_fn(12, 2, |i, j| if j == 0 { 1.0 } else { (i * i % 7) as f64 });
/// let y: Vec<f64> = (0..12).map(|i| (i * 5 % 11) as f64).collect();
/// let clusters: Vec<usize> = (0..12).map(|i| i / 2).collect();
/// let model = LinearModel::ordinary(&x, &y).unwrap();
/// let scores = WildScores { restricted: true, adjusted: true };
/// let wild = WildCluster::new(&model, &clusters, &[0.0, 1.0], 0.0, scores).unwrap();
/// let test = wild.test(WildWeights::Rademacher, 999, &Streams::new(1), &unobserved).unwrap();
/// // All 2^6 patterns of signs.
/// assert!(test.enumerated && test.replicates.len() == 64);
/// ```
#[derive(Debug, Clone)]
pub struct WildCluster {
    statistic: f64,
    /// Correction of the CR1 covariance for small samples.
    factor: f64,
    clusters: Vec<Cluster>,
}

#[derive(Debug, Clone)]
struct Cluster {
    /// Contribution to the estimating equations, in the orthonormal basis of the design.
    score: Vec<f64>,
    /// Contribution to the estimate of the contrast.
    share: f64,
    /// Change of the fitted contribution when the coefficients change.
    slope: Vec<f64>,
}

/// Result of [`WildCluster::test`].
#[derive(Debug, Clone, PartialEq)]
pub struct WildTest {
    /// t statistic of the data.
    pub statistic: f64,
    /// Finite t statistics of the bootstrap samples, not sorted. With unrestricted scores they are
    /// suitable for [`stat_resample::studentized_interval`].
    pub replicates: Vec<f64>,
    /// Replicates with a larger absolute value than the statistic. Undefined ones are included.
    pub extreme: usize,
    /// Replicates with the same absolute value. With restricted, unadjusted scores and few clusters
    /// these are the samples that repeat the data.
    pub ties: usize,
    /// Bootstrap samples whose standard error is zero.
    pub undefined: usize,
    /// All patterns of signs were used, so the p-values have no simulation error.
    pub enumerated: bool,
}

impl WildTest {
    /// Symmetric two-sided p-value as defined in the literature: the share of replicates beyond the
    /// statistic. It can be zero.
    pub fn p_value(&self) -> f64 {
        self.extreme as f64 / self.count() as f64
    }

    /// The same with ties counted as extreme. A large difference to [`Self::p_value`] shows that
    /// there are too few clusters for the test.
    pub fn p_value_with_ties(&self) -> f64 {
        (self.extreme + self.ties) as f64 / self.count() as f64
    }

    fn count(&self) -> usize {
        self.replicates.len() + self.undefined
    }
}

impl WildCluster {
    /// For the hypothesis `contrast * coefficients = value`. `labels` holds the cluster of every
    /// observation.
    pub fn new(
        model: &LinearModel,
        labels: &[usize],
        contrast: &[f64],
        value: f64,
        scores: WildScores,
    ) -> Result<Self, ModelError> {
        if contrast.len() != model.coefficients().len() {
            return Err(ModelError::Shape("there is not one weight per coefficient"));
        }
        if !value.is_finite() || contrast.iter().any(|weight| !weight.is_finite()) {
            return Err(ModelError::Shape("the hypothesis contains a missing value"));
        }
        let sandwich = model.sandwich()?;
        sandwich.check_length(labels.len())?;
        let groups = groups(labels.len(), |i| labels[i]);
        if groups.len() < 2 {
            return Err(ModelError::TooFewClusters { dimension: 0 });
        }
        // The contrast in the orthonormal basis.
        let direction = sandwich.transform.transpose().multiply_vector(contrast)?;
        let length = dot(&direction, &direction);
        if length <= 0.0 {
            return Err(ModelError::SingularHypotheses);
        }
        let difference = dot(contrast, model.coefficients()) - value;
        let count = groups.len() as f64;
        let factor = count / (count - 1.0) * sandwich.degrees_factor();

        let mut squares = 0.0;
        let mut clusters = Vec::with_capacity(groups.len());
        for rows in &groups {
            let mut score = sandwich.total_score(rows);
            squares += dot(&direction, &score).powi(2);
            let within = sandwich.cross_product(rows);
            let slope = within.multiply_vector(&direction)?;
            if scores.restricted {
                // The restricted fit differs from the free one along the contrast only.
                for (score, slope) in score.iter_mut().zip(&slope) {
                    *score += slope * difference / length;
                }
                if scores.adjusted {
                    score = without_cluster(&within, &score, &direction, length)?;
                }
            } else if scores.adjusted {
                let share = Share::new(&within)?;
                if share.determines(&direction) {
                    return Err(ModelError::DecisiveCluster {
                        label: labels[rows[0]],
                    });
                }
                score = share.apply(&score, |kept| 1.0 / kept);
            }
            clusters.push(Cluster {
                share: dot(&direction, &score),
                score,
                slope,
            });
        }
        let error = (factor * squares).sqrt();
        // Without variation between the clusters there is only rounding error left.
        let scale = (length * model.residual_sum_of_squares()).sqrt();
        if error.is_nan() || error <= 1e-13 * scale {
            return Err(ModelError::SingularHypotheses);
        }
        Ok(Self {
            statistic: difference / error,
            factor,
            clusters,
        })
    }

    /// With Rademacher weights and at most `draws` patterns of signs, every pattern is used once.
    /// Otherwise `draws` samples are random; 999 or 9,999 are common, so that `0.05 (draws + 1)` is
    /// an integer.
    pub fn test(
        &self,
        weights: WildWeights,
        draws: usize,
        streams: &Streams,
        observe: &Observe<'_>,
    ) -> Result<WildTest, ModelError> {
        if draws == 0 {
            return Err(ModelError::Shape("there must be at least one draw"));
        }
        let count = self.clusters.len();
        let patterns = weights
            .patterns(count)
            .filter(|&patterns| patterns <= draws as u64);
        let draws = patterns.map_or(draws, |patterns| patterns as usize);
        let mut replicates = replicate(draws, streams, observe, |i, random| {
            let weights: Vec<f64> = (0..count)
                .map(|g| match patterns {
                    Some(_) => WildWeights::pattern_weight(i as u64, g),
                    None => weights.draw(random),
                })
                .collect();
            self.replicate(&weights)
        })?;
        replicates.retain(|t| t.is_finite());
        let undefined = draws - replicates.len();
        let size = self.statistic.abs();
        let tie = TIE * size.max(1.0);
        let count = |holds: &dyn Fn(f64) -> bool| {
            replicates.iter().filter(|t| holds(t.abs() - size)).count()
        };
        Ok(WildTest {
            statistic: self.statistic,
            extreme: count(&|gap| gap > tie) + undefined,
            ties: count(&|gap| gap.abs() <= tie),
            undefined,
            enumerated: patterns.is_some(),
            replicates,
        })
    }

    /// t statistic of one bootstrap sample.
    fn replicate(&self, weights: &[f64]) -> f64 {
        let mut change = vec![0.0; self.clusters[0].score.len()];
        let mut estimate = 0.0;
        for (cluster, weight) in self.clusters.iter().zip(weights) {
            estimate += weight * cluster.share;
            for (change, score) in change.iter_mut().zip(&cluster.score) {
                *change += weight * score;
            }
        }
        let (mut squares, mut size) = (0.0, 0.0);
        for (cluster, weight) in self.clusters.iter().zip(weights) {
            let own = weight * cluster.share;
            let fitted = dot(&cluster.slope, &change);
            squares += (own - fitted).powi(2);
            size += own.powi(2) + fitted.powi(2);
        }
        if squares <= 1e-26 * size {
            f64::NAN
        } else {
            estimate / (self.factor * squares).sqrt()
        }
    }
}

/// Score of a cluster at the restricted fit without this cluster, equation (34) of MacKinnon, Nielsen
/// and Webb. Everything is projected on the complement of the contrast.
fn without_cluster(
    within: &Matrix,
    score: &[f64],
    direction: &[f64],
    length: f64,
) -> Result<Vec<f64>, ModelError> {
    let k = score.len();
    let slope = within.multiply_vector(direction)?;
    let own = dot(direction, &slope) / length;
    let projected = Matrix::from_fn(k, k, |i, j| {
        let (c, d) = (direction[i] / length, direction[j] / length);
        within[(i, j)] - c * slope[j] - slope[i] * d + own * direction[i] * d
    });
    let along = dot(direction, score) / length;
    let inside: Vec<f64> = (score.iter().zip(direction))
        .map(|(s, c)| s - along * c)
        .collect();
    // A cluster may determine a coefficient on its own, such as its fixed effect. That coefficient
    // is orthogonal to the contrast and has no influence on the test.
    let change = Share::new(&projected)?.apply(&inside, |kept| 1.0 / kept);
    let fitted = within.multiply_vector(&change)?;
    Ok(score.iter().zip(&fitted).map(|(s, f)| s + f).collect())
}
