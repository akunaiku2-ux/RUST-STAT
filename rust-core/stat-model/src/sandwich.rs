use std::collections::{BTreeMap, HashMap};

use stat_linalg::{ColumnSpace, Matrix, SymmetricEigen};

use crate::error::ModelError;
use crate::hac::Hac;

/// Share of its own variance that a residual must keep. Below it, the observation or cluster
/// determines a coefficient on its own, and its residuals carry no information.
const SATURATED: f64 = 1e-10;
/// Relative size of negative eigenvalues that are rounding errors.
const ROUNDING: f64 = 1e-12;

/// Corrections of heteroskedasticity-robust covariances for the shrinkage of residuals.
///
/// `h` is the leverage of an observation, `n` the number of observations, `k` the rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HcCorrection {
    /// None (White 1980).
    Hc0,
    /// `n / (n - k)`
    Hc1,
    /// `1 / (1 - h)`
    Hc2,
    /// `1 / (1 - h)^2`, close to the jackknife; recommended (Long and Ervin 2000).
    Hc3,
    /// `1 / (1 - h)^min(4, n h / k)` (Cribari-Neto 2004).
    Hc4,
}

/// Corrections of cluster-robust covariances.
///
/// `G` is the number of clusters, `n` the number of observations, `k` the rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterCorrection {
    Cr0,
    /// `G / (G - 1) * (n - 1) / (n - k)`, with the smallest `G` of all dimensions.
    Cr1,
    /// The same factor for every term of a multi-way estimator, with the `G` of that term (Cameron,
    /// Gelbach and Miller 2011).
    Cr1EachTerm,
    /// Unbiased for independent errors with equal variance (Bell and McCaffrey 2002).
    Cr2,
    /// Cluster jackknife, `(G - 1) / G` times the sum of squared changes when a cluster is left out;
    /// recommended for few or unequal clusters (MacKinnon, Nielsen and Webb 2023).
    Cr3,
}

#[derive(Debug, Clone)]
pub struct RobustCovariance {
    /// One row per column of the design, with zeros for dropped columns.
    pub matrix: Matrix,
    /// Observations or clusters that determine a coefficient on their own. The variation of their
    /// errors is unknown, and the variances of those coefficients are too small.
    pub saturated: usize,
    /// The multi-way estimator was not positive semidefinite, and its negative part was removed.
    pub truncated: bool,
}

/// Robust covariance estimators of a least squares fit.
///
/// ```
/// use stat_linalg::Matrix;
/// use stat_model::{HcCorrection, LinearModel};
///
/// let x = Matrix::from_rows(4, 2, &[1.0, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0]).unwrap();
/// let model = LinearModel::ordinary(&x, &[1.0, 3.0, 2.0, 4.0]).unwrap();
/// let robust = model.sandwich().unwrap().heteroskedastic(HcCorrection::Hc3).unwrap();
/// assert!(robust.matrix[(1, 1)].sqrt() > 0.0);
/// ```
#[derive(Debug, Clone)]
pub struct Sandwich {
    /// `X = basis * R`, with orthonormal columns. All sums are formed in this basis, where the units
    /// and the collinearity of the predictors do no harm.
    basis: Matrix,
    pub(crate) transform: Matrix,
    residuals: Vec<f64>,
    leverages: Vec<f64>,
}

impl Sandwich {
    /// For the residuals of a least squares fit of the design `x`.
    pub fn new(x: &Matrix, residuals: &[f64]) -> Result<Self, ModelError> {
        if x.rows() != residuals.len() {
            return Err(ModelError::Shape(
                "there is not one residual per observation",
            ));
        }
        let ColumnSpace { basis, transform } = ColumnSpace::new(x)?;
        if basis.columns() >= residuals.len() {
            return Err(ModelError::NoDegreesOfFreedom);
        }
        let mut leverages = vec![0.0; residuals.len()];
        for j in 0..basis.columns() {
            for (leverage, q) in leverages.iter_mut().zip(basis.column(j)) {
                *leverage += q * q;
            }
        }
        Ok(Self {
            basis,
            transform,
            residuals: residuals.to_vec(),
            leverages,
        })
    }

    /// Diagonal of the hat matrix of the transformed model.
    pub fn leverages(&self) -> &[f64] {
        &self.leverages
    }

    fn rank(&self) -> usize {
        self.basis.columns()
    }

    /// `(n - 1) / (n - k)`
    pub(crate) fn degrees_factor(&self) -> f64 {
        let n = self.residuals.len();
        (n - 1) as f64 / (n - self.rank()) as f64
    }

    /// Robust to unequal variances of independent errors.
    pub fn heteroskedastic(&self, kind: HcCorrection) -> Result<RobustCovariance, ModelError> {
        let (n, k) = (self.residuals.len() as f64, self.rank() as f64);
        let mut meat = SquareSum::new(self.rank());
        let mut saturated = 0;
        for i in 0..self.residuals.len() {
            let h = self.leverages[i];
            let kept = 1.0 - h;
            if kept <= SATURATED {
                saturated += 1;
                continue;
            }
            let factor = match kind {
                HcCorrection::Hc0 => 1.0,
                HcCorrection::Hc1 => n / (n - k),
                HcCorrection::Hc2 => 1.0 / kept,
                HcCorrection::Hc3 => 1.0 / (kept * kept),
                HcCorrection::Hc4 => libm::pow(kept, -(n * h / k).min(4.0)),
            };
            meat.add(&self.score(i), factor);
        }
        self.finish(&meat.finish(), saturated, false)
    }

    /// Robust to any dependence within clusters. `dimensions` holds the cluster labels of the
    /// observations for each way of clustering; the labels are arbitrary numbers.
    ///
    /// For several dimensions, observations may depend on each other if they share a cluster in any
    /// of them.
    pub fn clustered(
        &self,
        dimensions: &[&[usize]],
        kind: ClusterCorrection,
    ) -> Result<RobustCovariance, ModelError> {
        let count = dimensions.len();
        let is_adjusted = matches!(kind, ClusterCorrection::Cr2 | ClusterCorrection::Cr3);
        if is_adjusted && count != 1 {
            return Err(ModelError::OneWayOnly);
        }
        if count == 0 || count > 10 {
            return Err(ModelError::Shape(
                "there must be one to ten dimensions of clusters",
            ));
        }
        for labels in dimensions {
            self.check_length(labels.len())?;
        }

        // One term for every set of dimensions; the bits of `set` choose them.
        let mut terms = Vec::new();
        for set in 1_usize..1 << count {
            let chosen: Vec<&[usize]> = (0..count)
                .filter(|d| (set >> d) & 1 == 1)
                .map(|d| dimensions[d])
                .collect();
            let clusters = groups(self.residuals.len(), |i| {
                chosen
                    .iter()
                    .map(|labels| labels[i])
                    .collect::<Vec<usize>>()
            });
            if chosen.len() == 1 && clusters.len() < 2 {
                let dimension = set.trailing_zeros() as usize;
                return Err(ModelError::TooFewClusters { dimension });
            }
            terms.push((chosen.len(), clusters));
        }
        let smallest = terms.iter().map(|(_, clusters)| clusters.len()).min();
        let factor = |clusters: usize| {
            let clusters = clusters as f64;
            clusters / (clusters - 1.0) * self.degrees_factor()
        };

        let mut meat = SquareSum::new(self.rank());
        let mut saturated = 0;
        for (size, clusters) in &terms {
            let factor = match kind {
                ClusterCorrection::Cr0 | ClusterCorrection::Cr2 => 1.0,
                ClusterCorrection::Cr1 => factor(smallest.unwrap_or(clusters.len())),
                ClusterCorrection::Cr1EachTerm => factor(clusters.len()),
                ClusterCorrection::Cr3 => 1.0 - 1.0 / clusters.len() as f64,
            };
            let sign = if size % 2 == 1 { 1.0 } else { -1.0 };
            for rows in clusters {
                let mut score = self.total_score(rows);
                let within = self.cross_product(rows);
                let trace: f64 = (0..self.rank()).map(|j| within[(j, j)]).sum();
                // The largest eigenvalue is at most the trace, so few clusters need the check.
                if is_adjusted || trace >= 1.0 - SATURATED {
                    let share = Share::new(&within)?;
                    if *size == 1 && share.is_saturated() {
                        saturated += 1;
                    }
                    match kind {
                        ClusterCorrection::Cr2 => {
                            score = share.apply(&score, |kept| 1.0 / kept.sqrt())
                        }
                        ClusterCorrection::Cr3 => score = share.apply(&score, |kept| 1.0 / kept),
                        _ => {}
                    }
                }
                meat.add(&score, sign * factor);
            }
        }

        let mut meat = meat.finish();
        let mut truncated = false;
        if count > 1 {
            let eigen = SymmetricEigen::new(&meat)?;
            let largest = eigen.values.iter().fold(0.0_f64, |max, v| max.max(v.abs()));
            truncated = eigen.values.iter().any(|&v| v < -ROUNDING * largest);
            if truncated {
                meat = Matrix::zeros(self.rank(), self.rank());
                for (j, &value) in eigen.values.iter().enumerate() {
                    add_square(&mut meat, eigen.vectors.column(j), value.max(0.0));
                }
            }
        }
        self.finish(&meat, saturated, truncated)
    }

    /// Robust to unequal variances and to autocorrelation within `units`, or within all observations
    /// if there is only one series. The factor for small samples is `n / (n - k)`.
    ///
    /// `time` counts periods. A missing period stays a gap: observations before and after it are two
    /// periods apart.
    pub fn autocorrelated(
        &self,
        time: &[i64],
        units: Option<&[usize]>,
        hac: &Hac,
    ) -> Result<RobustCovariance, ModelError> {
        hac.check()?;
        self.check_length(time.len())?;
        let series = match units {
            Some(units) => {
                self.check_length(units.len())?;
                groups(units.len(), |i| units[i])
            }
            None => vec![(0..time.len()).collect()],
        };
        let mut meat = SquareSum::new(self.rank());
        for rows in series {
            let mut scores = BTreeMap::new();
            for i in rows {
                if scores.insert(time[i], self.score(i)).is_some() {
                    return Err(ModelError::DuplicateTime { time: time[i] });
                }
            }
            add_series(&mut meat, &scores, hac);
        }
        let mut meat = meat.finish();
        if hac.small_sample {
            let n = self.residuals.len() as f64;
            scale(&mut meat, n / (n - self.rank() as f64));
        }
        self.finish(&meat, self.saturated_rows(), false)
    }

    /// Robust to any dependence between units and to autocorrelation (Driscoll and Kraay 1998,
    /// doi:10.1162/003465398557825). It relies on many periods, not on many units. The factor for
    /// small samples is `T / (T - 1) * (n - 1) / (n - k)` for `T` periods.
    pub fn driscoll_kraay(&self, time: &[i64], hac: &Hac) -> Result<RobustCovariance, ModelError> {
        hac.check()?;
        self.check_length(time.len())?;
        let mut scores: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
        for (i, &time) in time.iter().enumerate() {
            let total = scores.entry(time).or_insert_with(|| vec![0.0; self.rank()]);
            for (total, value) in total.iter_mut().zip(self.score(i)) {
                *total += value;
            }
        }
        let periods = scores.len() as f64;
        if periods < 2.0 {
            return Err(ModelError::TooFewClusters { dimension: 0 });
        }
        let mut meat = SquareSum::new(self.rank());
        add_series(&mut meat, &scores, hac);
        let mut meat = meat.finish();
        if hac.small_sample {
            scale(&mut meat, periods / (periods - 1.0) * self.degrees_factor());
        }
        self.finish(&meat, self.saturated_rows(), false)
    }

    /// Degrees of freedom for a t test of `contrast' b` with the HC2 covariance, or with CR2 if
    /// `clusters` are given (Bell and McCaffrey 2002; Imbens and Kolesár 2016,
    /// doi:10.1162/REST_a_00552).
    ///
    /// The t distribution with these degrees of freedom has the first two moments of the variance
    /// estimate if the errors are independent with equal variance. They can be far smaller than the
    /// number of observations or clusters.
    pub fn satterthwaite(
        &self,
        contrast: &[f64],
        clusters: Option<&[usize]>,
    ) -> Result<f64, ModelError> {
        if contrast.len() != self.transform.rows() {
            return Err(ModelError::Shape(
                "the contrast does not have one entry per coefficient",
            ));
        }
        let rank = self.rank();
        let direction: Vec<f64> = (0..rank)
            .map(|j| dot(self.transform.column(j), contrast))
            .collect();
        let clusters = match clusters {
            Some(labels) => {
                self.check_length(labels.len())?;
                groups(labels.len(), |i| labels[i])
            }
            None => (0..self.residuals.len()).map(|i| vec![i]).collect(),
        };
        // The variance estimate is a quadratic form whose matrix has the diagonal a'M_g a and the
        // other elements -w_g'w_h. Its trace is the mean, that of its square half the variance.
        let mut trace = 0.0;
        let mut trace_of_square = 0.0;
        let mut earlier = Matrix::zeros(rank, rank);
        for rows in clusters {
            let within = self.cross_product(&rows);
            let share = Share::new(&within)?;
            let own: f64 = (0..rank)
                .map(|j| {
                    let kept = 1.0 - share.eigen.values[j];
                    let part = dot(share.eigen.vectors.column(j), &direction);
                    if kept <= SATURATED {
                        0.0
                    } else {
                        share.eigen.values[j].max(0.0) * part * part
                    }
                })
                .sum();
            let adjusted = share.apply(&direction, |kept| 1.0 / kept.sqrt());
            let w: Vec<f64> = (0..rank)
                .map(|j| dot(within.column(j), &adjusted))
                .collect();
            trace += own;
            trace_of_square += own * own;
            for j in 0..rank {
                trace_of_square += 2.0 * w[j] * dot(earlier.column(j), &w);
            }
            add_square(&mut earlier, &w, 1.0);
        }
        if trace > 0.0 {
            Ok(trace * trace / trace_of_square)
        } else {
            Err(ModelError::NoDegreesOfFreedom)
        }
    }

    pub(crate) fn check_length(&self, length: usize) -> Result<(), ModelError> {
        if length == self.residuals.len() {
            Ok(())
        } else {
            Err(ModelError::Shape("there is not one label per observation"))
        }
    }

    fn saturated_rows(&self) -> usize {
        self.leverages
            .iter()
            .filter(|&&h| 1.0 - h <= SATURATED)
            .count()
    }

    /// Contribution of an observation to the estimating equations.
    fn score(&self, i: usize) -> Vec<f64> {
        (0..self.rank())
            .map(|j| self.basis[(i, j)] * self.residuals[i])
            .collect()
    }

    pub(crate) fn total_score(&self, rows: &[usize]) -> Vec<f64> {
        (0..self.rank())
            .map(|j| {
                let q = self.basis.column(j);
                sum(rows.iter().map(|&i| q[i] * self.residuals[i]))
            })
            .collect()
    }

    /// `Q_g' Q_g` for the rows of a cluster.
    pub(crate) fn cross_product(&self, rows: &[usize]) -> Matrix {
        let mut product = Matrix::zeros(self.rank(), self.rank());
        for j in 0..self.rank() {
            for k in 0..=j {
                let (a, b) = (self.basis.column(j), self.basis.column(k));
                let value = sum(rows.iter().map(|&i| a[i] * b[i]));
                product[(j, k)] = value;
                product[(k, j)] = value;
            }
        }
        product
    }

    /// Returns from the orthonormal basis to the coefficients.
    fn finish(
        &self,
        meat: &Matrix,
        saturated: usize,
        truncated: bool,
    ) -> Result<RobustCovariance, ModelError> {
        let half = self.transform.multiply(meat)?;
        let product = half.multiply(&self.transform.transpose())?;
        let p = product.rows();
        Ok(RobustCovariance {
            matrix: Matrix::from_fn(p, p, |i, j| 0.5 * (product[(i, j)] + product[(j, i)])),
            saturated,
            truncated,
        })
    }
}

/// Eigenvalues of `Q_g' Q_g`: the shares of the information about the coefficients that a cluster
/// holds. For any function `f`, `Q_g' f(I - Q_g Q_g') = f(I - Q_g' Q_g) Q_g'`, so the corrections
/// need no matrix with the size of the cluster.
pub(crate) struct Share {
    eigen: SymmetricEigen,
}

impl Share {
    pub(crate) fn new(within: &Matrix) -> Result<Self, ModelError> {
        Ok(Self {
            eigen: SymmetricEigen::new(within)?,
        })
    }

    fn is_saturated(&self) -> bool {
        self.eigen.values.iter().any(|v| 1.0 - v <= SATURATED)
    }

    /// Whether the contrast is not estimable without the cluster.
    pub(crate) fn determines(&self, contrast: &[f64]) -> bool {
        let length = dot(contrast, contrast).sqrt();
        (self.eigen.values.iter().enumerate()).any(|(j, value)| {
            1.0 - value <= SATURATED
                && dot(self.eigen.vectors.column(j), contrast).abs() > 1e-7 * length
        })
    }

    /// `f(I - Q_g' Q_g) x`, without the directions in which nothing is kept.
    pub(crate) fn apply(&self, x: &[f64], f: impl Fn(f64) -> f64) -> Vec<f64> {
        let mut result = vec![0.0; x.len()];
        for (j, value) in self.eigen.values.iter().enumerate() {
            let kept = 1.0 - value;
            if kept > SATURATED {
                let vector = self.eigen.vectors.column(j);
                let factor = f(kept) * dot(vector, x);
                for (result, v) in result.iter_mut().zip(vector) {
                    *result += factor * v;
                }
            }
        }
        result
    }
}

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Terms that are summed before they are added to the total. Rounding errors of equal terms all point
/// in the same direction; blocks keep them negligible for millions of observations.
const BLOCK: usize = 1024;

fn sum(values: impl Iterator<Item = f64>) -> f64 {
    let (mut total, mut block, mut count) = (0.0, 0.0, 0);
    for value in values {
        block += value;
        count += 1;
        if count == BLOCK {
            total += block;
            (block, count) = (0.0, 0);
        }
    }
    total + block
}

/// Sum of many matrices of the form `factor * v v'`.
struct SquareSum {
    total: Matrix,
    block: Matrix,
    count: usize,
}

impl SquareSum {
    fn new(order: usize) -> Self {
        Self {
            total: Matrix::zeros(order, order),
            block: Matrix::zeros(order, order),
            count: 0,
        }
    }

    fn add(&mut self, v: &[f64], factor: f64) {
        add_square(&mut self.block, v, factor);
        self.count += 1;
        if self.count == BLOCK {
            self.flush();
        }
    }

    /// Adds `u v' + v u'`.
    fn add_symmetric(&mut self, u: &[f64], v: &[f64]) {
        for j in 0..u.len() {
            for (k, target) in self.block.column_mut(j).iter_mut().enumerate() {
                *target += u[j] * v[k] + v[j] * u[k];
            }
        }
        self.count += 1;
        if self.count == BLOCK {
            self.flush();
        }
    }

    fn flush(&mut self) {
        for j in 0..self.total.columns() {
            for (total, block) in
                (self.total.column_mut(j).iter_mut()).zip(self.block.column_mut(j))
            {
                *total += *block;
                *block = 0.0;
            }
        }
        self.count = 0;
    }

    fn finish(mut self) -> Matrix {
        self.flush();
        self.total
    }
}

/// Adds `factor * v v'`.
fn add_square(target: &mut Matrix, v: &[f64], factor: f64) {
    for (j, value) in v.iter().enumerate() {
        for (target, other) in target.column_mut(j).iter_mut().zip(v) {
            *target += factor * (value * other);
        }
    }
}

fn scale(target: &mut Matrix, factor: f64) {
    for j in 0..target.columns() {
        target.column_mut(j).iter_mut().for_each(|v| *v *= factor);
    }
}

/// Adds the weighted products of all pairs of periods of one series.
fn add_series(target: &mut SquareSum, scores: &BTreeMap<i64, Vec<f64>>, hac: &Hac) {
    let scores: Vec<(i64, &Vec<f64>)> = scores.iter().map(|(&time, score)| (time, score)).collect();
    for (i, &(time, score)) in scores.iter().enumerate() {
        let mut earlier = vec![0.0; score.len()];
        for &(other_time, other) in scores[..i].iter().rev() {
            let distance = time.abs_diff(other_time) as f64;
            if hac.ends_before(distance) {
                break;
            }
            let weight = hac.weight(distance);
            for (sum, value) in earlier.iter_mut().zip(other) {
                *sum += weight * value;
            }
        }
        // s s' + s w' + w s' for the weighted sum w of the earlier scores.
        let half: Vec<f64> = score
            .iter()
            .zip(&earlier)
            .map(|(s, w)| 0.5 * s + w)
            .collect();
        target.add_symmetric(score, &half);
    }
}

/// Rows with equal labels, in the order in which the labels first appear.
pub(crate) fn groups<L: std::hash::Hash + Eq>(
    count: usize,
    label: impl Fn(usize) -> L,
) -> Vec<Vec<usize>> {
    let mut index = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in 0..count {
        let group = *index.entry(label(i)).or_insert(groups.len());
        if group == groups.len() {
            groups.push(Vec::new());
        }
        groups[group].push(i);
    }
    groups
}
