//! The computations of `general.cluster`: deterministic multi-start k-means and
//! agglomerative hierarchical clustering with Lance-Williams updates.
//! Specification: `docs/literature/cluster.md`.

use crate::reliability::total;

use stat_linalg::{Cholesky, Matrix};

/// Lloyd rounds before giving up on one start.
const MAX_ROUNDS: usize = 300;

/// Complete-case rows: one point per case, one coordinate per column.
fn points_of(columns: &[&[f64]]) -> Vec<Vec<f64>> {
    let n = columns.first().map_or(0, |column| column.len());
    (0..n)
        .map(|i| columns.iter().map(|column| column[i]).collect())
        .collect()
}

/// Z-scores of the points (sample standard deviation), or `None` when fewer
/// than two cases are present or a variable is constant.
fn standardised(points: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = points.len();
    if n < 2 {
        return None;
    }
    let width = points.first().map_or(0, Vec::len);
    let mut means = vec![0.0; width];
    let mut scales = vec![0.0; width];
    for point in points {
        for (j, value) in point.iter().enumerate() {
            means[j] += value / n as f64;
        }
    }
    for point in points {
        for (j, value) in point.iter().enumerate() {
            scales[j] += (value - means[j]) * (value - means[j]);
        }
    }
    for scale in &mut scales {
        let scaled = (*scale / (n - 1) as f64).sqrt();
        *scale = scaled;
        if scaled.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
    }
    Some(
        points
            .iter()
            .map(|point| {
                point
                    .iter()
                    .zip(&means)
                    .zip(&scales)
                    .map(|((value, mean), scale)| (value - mean) / scale)
                    .collect()
            })
            .collect(),
    )
}

fn squared_distance(a: &[f64], b: &[f64]) -> f64 {
    total(a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)))
}

fn mean_point(points: &[Vec<f64>]) -> Vec<f64> {
    let width = points.first().map_or(0, Vec::len);
    let mut mean = vec![0.0; width];
    for point in points {
        for (j, value) in point.iter().enumerate() {
            mean[j] += value / points.len() as f64;
        }
    }
    mean
}

/// One k-means solution, clusters in printed order (descending size, ties by
/// smallest member case, empty clusters last).
#[derive(Debug, Clone, PartialEq)]
pub struct Kmeans {
    /// Cluster centres in the analysed scale, one row per cluster.
    pub centers: Vec<Vec<f64>>,
    /// Cluster index (0-based) of every case.
    pub assignments: Vec<usize>,
    /// Cases per cluster.
    pub sizes: Vec<usize>,
    /// Within-cluster sum of squares per cluster.
    pub withinss: Vec<f64>,
    /// Total within-cluster sum of squares.
    pub tot_withinss: f64,
    /// Total sum of squares about the grand mean.
    pub totss: f64,
    /// Lloyd rounds of the winning start.
    pub iterations: usize,
}

impl Kmeans {
    fn empty() -> Self {
        Self {
            centers: Vec::new(),
            assignments: Vec::new(),
            sizes: Vec::new(),
            withinss: Vec::new(),
            tot_withinss: f64::NAN,
            totss: f64::NAN,
            iterations: 0,
        }
    }
}

/// Nearest centre of every point; ties go to the lowest centre index.
fn assign(points: &[Vec<f64>], centers: &[Vec<f64>]) -> Vec<usize> {
    points
        .iter()
        .map(|point| {
            let mut best = 0;
            let mut best_distance = f64::INFINITY;
            for (j, centre) in centers.iter().enumerate() {
                let distance = squared_distance(point, centre);
                if distance < best_distance {
                    best_distance = distance;
                    best = j;
                }
            }
            best
        })
        .collect()
}

/// Lloyd's iteration from the given initial centres. An empty cluster's centre
/// moves to the case farthest from its own centre.
fn lloyd(points: &[Vec<f64>], init: &[Vec<f64>]) -> (Vec<usize>, Vec<Vec<f64>>, usize) {
    let k = init.len();
    let mut centers = init.to_vec();
    let mut assignments = vec![0; points.len()];
    let mut previous: Vec<usize> = Vec::new();
    let mut iterations = 0;
    for _ in 0..MAX_ROUNDS {
        iterations += 1;
        assignments = assign(points, &centers);
        for j in 0..k {
            if !assignments.contains(&j) {
                let mut farthest = 0;
                let mut largest = -1.0;
                for (i, point) in points.iter().enumerate() {
                    let distance = squared_distance(point, &centers[assignments[i]]);
                    if distance > largest {
                        largest = distance;
                        farthest = i;
                    }
                }
                centers[j] = points[farthest].clone();
            }
        }
        for (j, centre) in centers.iter_mut().enumerate() {
            let members: Vec<&Vec<f64>> = points
                .iter()
                .zip(&assignments)
                .filter(|pair| *pair.1 == j)
                .map(|(point, _)| point)
                .collect();
            if !members.is_empty() {
                let width = members[0].len();
                *centre = (0..width)
                    .map(|v| total(members.iter().map(|point| point[v])) / members.len() as f64)
                    .collect();
            }
        }
        if assignments == previous {
            break;
        }
        previous = assignments.clone();
    }
    assignments = assign(points, &centers);
    (assignments, centers, iterations)
}

/// Farthest-point traversal of case indices, seeded at `seed`.
fn farthest_point(points: &[Vec<f64>], clusters: usize, seed: usize) -> Vec<usize> {
    let mut chosen = vec![seed];
    let mut nearest: Vec<f64> = points
        .iter()
        .map(|point| squared_distance(point, &points[seed]))
        .collect();
    while chosen.len() < clusters {
        let mut next = 0;
        let mut largest = -1.0;
        for (i, value) in nearest.iter().enumerate() {
            if *value > largest {
                largest = *value;
                next = i;
            }
        }
        chosen.push(next);
        for (i, point) in points.iter().enumerate() {
            let distance = squared_distance(point, &points[next]);
            if distance < nearest[i] {
                nearest[i] = distance;
            }
        }
    }
    chosen
}

/// Deterministic starting index sets (duplicates removed, order kept).
fn start_sets(points: &[Vec<f64>], clusters: usize) -> Vec<Vec<usize>> {
    let n = points.len();
    let grand = mean_point(points);
    let far_from_mean = points
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| {
            squared_distance(a, &grand)
                .partial_cmp(&squared_distance(b, &grand))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map_or(0, |(i, _)| i);
    let spaced: Vec<usize> = (0..clusters)
        .map(|i| (((i as f64 + 0.5) * n as f64 / clusters as f64) as usize).min(n - 1))
        .collect();
    let candidates = [
        (0..clusters).collect::<Vec<usize>>(),
        farthest_point(points, clusters, 0),
        farthest_point(points, clusters, far_from_mean),
        spaced,
        farthest_point(points, clusters, n / 4),
        farthest_point(points, clusters, n / 2),
        farthest_point(points, clusters, (3 * n) / 4),
    ];
    let mut starts: Vec<Vec<usize>> = Vec::new();
    for candidate in candidates {
        if !starts.contains(&candidate) {
            starts.push(candidate);
        }
    }
    starts
}

/// One finished Lloyd run competing across starts.
struct StartSolution {
    within: f64,
    assignments: Vec<usize>,
    centers: Vec<Vec<f64>>,
    iterations: usize,
}

/// K-means clustering of complete-case columns into `clusters` groups.
///
/// Deterministic multi-start Lloyd iteration (see the specification);
/// `standardize` z-scores the variables first. The result is empty when there
/// are no variables, no cases, `clusters` is 0 or exceeds the cases, or
/// standardisation meets a constant variable.
pub fn kmeans(columns: &[&[f64]], clusters: usize, standardize: bool) -> Kmeans {
    let n = columns.first().map_or(0, |column| column.len());
    if columns.is_empty() || clusters == 0 || clusters > n {
        return Kmeans::empty();
    }
    let points = points_of(columns);
    let points = if standardize {
        match standardised(&points) {
            Some(points) => points,
            None => return Kmeans::empty(),
        }
    } else {
        points
    };
    let grand = mean_point(&points);
    let totss = total(points.iter().map(|point| squared_distance(point, &grand)));
    if clusters == 1 {
        return Kmeans {
            centers: vec![grand],
            assignments: vec![0; n],
            sizes: vec![n],
            withinss: vec![totss],
            tot_withinss: totss,
            totss,
            iterations: 1,
        };
    }
    let mut best: Option<StartSolution> = None;
    for start in start_sets(&points, clusters) {
        let init: Vec<Vec<f64>> = start.iter().map(|&i| points[i].clone()).collect();
        let (assignments, centers, iterations) = lloyd(&points, &init);
        let within = total(
            points
                .iter()
                .zip(&assignments)
                .map(|(point, &c)| squared_distance(point, &centers[c])),
        );
        if best.as_ref().is_none_or(|current| within < current.within) {
            best = Some(StartSolution {
                within,
                assignments,
                centers,
                iterations,
            });
        }
    }
    let StartSolution {
        within: tot_withinss,
        assignments,
        centers,
        iterations,
    } = best.expect("starts exist");
    let k = clusters;
    let mut sizes = vec![0usize; k];
    let mut withinss = vec![0.0; k];
    for (point, &c) in points.iter().zip(&assignments) {
        sizes[c] += 1;
        withinss[c] += squared_distance(point, &centers[c]);
    }
    // Printed order: descending size, then smallest member case, empty last.
    let mut smallest = vec![usize::MAX; k];
    for (i, &c) in assignments.iter().enumerate() {
        smallest[c] = smallest[c].min(i);
    }
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&a, &b| {
        sizes[b]
            .cmp(&sizes[a])
            .then_with(|| smallest[a].cmp(&smallest[b]))
            .then_with(|| a.cmp(&b))
    });
    let mut relabel = vec![0usize; k];
    for (position, &old) in order.iter().enumerate() {
        relabel[old] = position;
    }
    Kmeans {
        centers: order.iter().map(|&old| centers[old].clone()).collect(),
        assignments: assignments.iter().map(|&c| relabel[c]).collect(),
        sizes: order.iter().map(|&old| sizes[old]).collect(),
        withinss: order.iter().map(|&old| withinss[old]).collect(),
        tot_withinss,
        totss,
        iterations,
    }
}

/// Agglomeration rule of the hierarchical clustering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linkage {
    /// Ward's minimum-variance criterion (squared Euclidean, square-root heights).
    Ward,
    /// Maximum pairwise dissimilarity.
    Complete,
    /// Minimum pairwise dissimilarity.
    Single,
    /// Size-weighted mean dissimilarity (UPGMA).
    Average,
}

/// Dissimilarity measure of the hierarchical clustering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distance {
    /// Euclidean distance.
    Euclidean,
    /// Manhattan (city-block) distance.
    Manhattan,
}

/// One merge of the dendrogram.
#[derive(Debug, Clone, PartialEq)]
pub struct Merge {
    /// Id of the left child cluster (smaller minimum case).
    pub left: usize,
    /// Id of the right child cluster.
    pub right: usize,
    /// Height at which the merge happens.
    pub height: f64,
    /// Cases in the merged cluster.
    pub size: usize,
}

/// A hierarchical clustering: the merge sequence and a flat cut.
#[derive(Debug, Clone, PartialEq)]
pub struct Hier {
    /// Merges in order; step `s` (1-based) forms cluster `n + s`.
    pub merges: Vec<Merge>,
    /// Cluster index (0-based) of every case in the cut, empty when the cut
    /// request is out of range.
    pub assignments: Vec<usize>,
}

impl Hier {
    fn empty() -> Self {
        Self {
            merges: Vec::new(),
            assignments: Vec::new(),
        }
    }
}

fn dissimilarity(a: &[f64], b: &[f64], distance: Distance, ward: bool) -> f64 {
    match distance {
        Distance::Euclidean => {
            let squared = squared_distance(a, b);
            if ward { squared } else { squared.sqrt() }
        }
        Distance::Manhattan => total(a.iter().zip(b).map(|(x, y)| (x - y).abs())),
    }
}

/// Agglomerative hierarchical clustering of complete-case columns.
///
/// Lance-Williams updates with deterministic tie-breaking by smallest member
/// indices; `standardize` z-scores the variables first. `clusters` cuts the
/// tree into that many flat clusters (labels by smallest member case). The
/// result is empty when there are no variables, fewer than two cases, Ward is
/// combined with Manhattan distance, or standardisation meets a constant
/// variable; `assignments` alone is empty when `clusters` is 0 or exceeds the
/// cases.
pub fn hierarchical(
    columns: &[&[f64]],
    linkage: Linkage,
    distance: Distance,
    standardize: bool,
    clusters: usize,
) -> Hier {
    let n = columns.first().map_or(0, |column| column.len());
    if columns.is_empty() || n < 2 || (linkage == Linkage::Ward && distance == Distance::Manhattan)
    {
        return Hier::empty();
    }
    let points = points_of(columns);
    let points = if standardize {
        match standardised(&points) {
            Some(points) => points,
            None => return Hier::empty(),
        }
    } else {
        points
    };
    let ward = linkage == Linkage::Ward;
    let width = 2 * n + 1;
    let mut dissimilarities = vec![vec![0.0; width]; width];
    for i in 1..=n {
        for j in (i + 1)..=n {
            let d = dissimilarity(&points[i - 1], &points[j - 1], distance, ward);
            dissimilarities[i][j] = d;
            dissimilarities[j][i] = d;
        }
    }
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); width];
    let mut sizes = vec![0usize; width];
    for i in 1..=n {
        members[i] = vec![i - 1];
        sizes[i] = 1;
    }
    let mut active: Vec<usize> = (1..=n).collect();
    let mut merges: Vec<Merge> = Vec::new();
    while active.len() > 1 {
        // Smallest (dissimilarity, smaller minimum member, larger minimum member).
        let mut best: Option<(f64, usize, usize, usize, usize)> = None;
        for (x, &a) in active.iter().enumerate() {
            for &b in &active[x + 1..] {
                let (lo, hi) = (
                    members[a][0].min(members[b][0]),
                    members[a][0].max(members[b][0]),
                );
                let key = (dissimilarities[a][b], lo, hi, a, b);
                if best.is_none_or(|current| key < current) {
                    best = Some(key);
                }
            }
        }
        let (dab, _, _, a, b) = best.expect("pairs exist");
        let height = if ward { dab.max(0.0).sqrt() } else { dab };
        let (left, right) = if members[a][0] < members[b][0] {
            (a, b)
        } else {
            (b, a)
        };
        let new_id = n + merges.len() + 1;
        merges.push(Merge {
            left,
            right,
            height,
            size: sizes[a] + sizes[b],
        });
        let (na, nb) = (sizes[a] as f64, sizes[b] as f64);
        for &c in &active {
            if c == a || c == b {
                continue;
            }
            let (dac, dbc) = (dissimilarities[a][c], dissimilarities[b][c]);
            let nc = sizes[c] as f64;
            let updated = match linkage {
                Linkage::Single => dac.min(dbc),
                Linkage::Complete => dac.max(dbc),
                Linkage::Average => (na * dac + nb * dbc) / (na + nb),
                Linkage::Ward => ((na + nc) * dac + (nb + nc) * dbc - nc * dab) / (na + nb + nc),
            };
            dissimilarities[new_id][c] = updated;
            dissimilarities[c][new_id] = updated;
        }
        let mut joined = members[a].clone();
        joined.extend_from_slice(&members[b]);
        joined.sort_unstable();
        members[new_id] = joined;
        sizes[new_id] = sizes[a] + sizes[b];
        active.retain(|&c| c != a && c != b);
        active.push(new_id);
    }
    let assignments = cut(&merges, n, clusters);
    Hier {
        merges,
        assignments,
    }
}

/// Replay merges until `clusters` clusters remain; label by smallest member.
fn cut(merges: &[Merge], n: usize, clusters: usize) -> Vec<usize> {
    if clusters == 0 || clusters > n {
        return Vec::new();
    }
    let width = 2 * n + 1;
    let mut groups: Vec<Option<Vec<usize>>> = (0..width).map(|_| None).collect();
    for (i, group) in groups.iter_mut().enumerate().skip(1).take(n) {
        *group = Some(vec![i - 1]);
    }
    let mut remaining = n;
    for (step, merge) in merges.iter().enumerate() {
        if remaining == clusters {
            break;
        }
        let new_id = n + step + 1;
        let mut joined = groups[merge.left].take().expect("left group");
        joined.extend(groups[merge.right].take().expect("right group"));
        joined.sort_unstable();
        groups[new_id] = Some(joined);
        remaining -= 1;
    }
    let mut finals: Vec<Vec<usize>> = groups.into_iter().flatten().collect();
    finals.sort_by_key(|group| group[0]);
    let mut assignments = vec![0; n];
    for (label, group) in finals.iter().enumerate() {
        for &case in group {
            assignments[case] = label;
        }
    }
    assignments
}

// ---------------------------------------------------------------------------
// Gaussian mixtures, DBSCAN, PAM medoids, and silhouettes (C-213).

/// Covariance structure fitted by the Gaussian mixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Covariance {
    /// One unrestricted covariance matrix per component.
    Full,
    /// Diagonal covariance matrices (uncorrelated within a component).
    Diagonal,
    /// One spherical variance per component (`sigma^2 I`).
    Spherical,
}

/// One Gaussian mixture fit, components in printed order.
#[derive(Debug, Clone, PartialEq)]
pub struct Gmm {
    /// Mixing weights in printed order.
    pub weights: Vec<f64>,
    /// Component means in the analysed scale, printed order.
    pub means: Vec<Vec<f64>>,
    /// Hard assignment (0-based) of every case, printed order.
    pub assignments: Vec<usize>,
    /// Largest responsibility of every case.
    pub probabilities: Vec<f64>,
    /// Total log-likelihood at the solution.
    pub log_likelihood: f64,
    /// Bayesian information criterion.
    pub bic: f64,
    /// Akaike information criterion.
    pub aic: f64,
    /// Expectation-maximisation cycles run.
    pub iterations: usize,
    /// Whether the log-likelihood change met the tolerance.
    pub converged: bool,
}

impl Gmm {
    pub(crate) fn empty() -> Self {
        Self {
            weights: Vec::new(),
            means: Vec::new(),
            assignments: Vec::new(),
            probabilities: Vec::new(),
            log_likelihood: f64::NAN,
            bic: f64::NAN,
            aic: f64::NAN,
            iterations: 0,
            converged: false,
        }
    }
}

/// Rows-to-columns transpose of the point rows.
fn transpose(points: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let width = points.first().map_or(0, Vec::len);
    (0..width)
        .map(|j| points.iter().map(|point| point[j]).collect())
        .collect()
}

/// Cholesky factor and log-determinant of a covariance matrix, adding a
/// ridge (relative to the mean diagonal) until the factorisation succeeds.
fn covariance_factor(covariance: &[Vec<f64>]) -> Option<(Cholesky, f64)> {
    let width = covariance.len();
    if width == 0 {
        return None;
    }
    let trace: f64 = covariance.iter().enumerate().map(|(j, row)| row[j]).sum();
    let scale = trace / width as f64;
    for multiplier in [1e-6, 1e-4, 1e-2, 1.0] {
        let ridge = multiplier * if scale > 0.0 { scale } else { 1e-6 };
        let flat: Vec<f64> = covariance
            .iter()
            .enumerate()
            .flat_map(|(a, row)| {
                row.iter().enumerate().map(move |(b, value)| {
                    if a == b {
                        value + ridge
                    } else {
                        *value
                    }
                })
            })
            .collect();
        if let Ok(matrix) = Matrix::from_rows(width, width, &flat) {
            if let Ok(factor) = Cholesky::new(&matrix) {
                let lower = factor.l();
                let logdet = 2.0
                    * (0..width)
                        .map(|j| lower[(j, j)].ln())
                        .sum::<f64>();
                return Some((factor, logdet));
            }
        }
    }
    None
}

/// Log density of one point under one Gaussian component.
fn log_density(point: &[f64], mean: &[f64], factor: &Cholesky, logdet: f64) -> f64 {
    let diff: Vec<f64> = point
        .iter()
        .zip(mean)
        .map(|(value, centre)| value - centre)
        .collect();
    let solved = match factor.solve(&diff) {
        Ok(solved) => solved,
        Err(_) => return f64::NEG_INFINITY,
    };
    let mahalanobis: f64 = diff
        .iter()
        .zip(&solved)
        .map(|(value, solution)| value * solution)
        .sum();
    let width = diff.len() as f64;
    -0.5 * (width * (2.0 * std::f64::consts::PI).ln() + logdet + mahalanobis)
}

/// Component covariance from responsibility weights.
fn fitted_covariance(
    points: &[Vec<f64>],
    resp: &[Vec<f64>],
    component: usize,
    mean: &[f64],
    kind: Covariance,
) -> Vec<Vec<f64>> {
    let width = mean.len();
    let mut cov = vec![vec![0.0; width]; width];
    let mut weight_sum = 0.0;
    let mut squared_sum = 0.0;
    for (point, responsibilities) in points.iter().zip(resp) {
        let weight = responsibilities[component];
        weight_sum += weight;
        if weight == 0.0 {
            continue;
        }
        let diff: Vec<f64> = point
            .iter()
            .zip(mean)
            .map(|(value, centre)| value - centre)
            .collect();
        match kind {
            Covariance::Full => {
                for (a, da) in diff.iter().enumerate() {
                    for (b, db) in diff.iter().enumerate().skip(a) {
                        cov[a][b] += weight * da * db;
                    }
                }
            }
            Covariance::Diagonal => {
                for (a, da) in diff.iter().enumerate() {
                    cov[a][a] += weight * da * da;
                }
            }
            Covariance::Spherical => {
                squared_sum += weight * diff.iter().map(|value| value * value).sum::<f64>();
            }
        }
    }
    if weight_sum <= 0.0 {
        return cov;
    }
    match kind {
        Covariance::Full => {
            for a in 0..width {
                for b in a..width {
                    cov[a][b] /= weight_sum;
                    cov[b][a] = cov[a][b];
                }
            }
        }
        Covariance::Diagonal => {
            for a in 0..width {
                cov[a][a] /= weight_sum;
            }
        }
        Covariance::Spherical => {
            let variance = squared_sum / weight_sum / width.max(1) as f64;
            for a in 0..width {
                cov[a][a] = variance;
            }
        }
    }
    cov
}

/// Maximisation step: weights, means, and covariances from responsibilities.
/// A component with no responsibility keeps its previous mean and covariance.
fn m_step(
    points: &[Vec<f64>],
    resp: &[Vec<f64>],
    kind: Covariance,
    prev_means: &[Vec<f64>],
    prev_covs: &[Vec<Vec<f64>>],
) -> (Vec<f64>, Vec<Vec<f64>>, Vec<Vec<Vec<f64>>>) {
    let n = points.len();
    let clusters = prev_means.len();
    let mut weights = vec![0.0; clusters];
    let mut means = vec![vec![0.0; prev_means.first().map_or(0, Vec::len)]; clusters];
    for (point, responsibilities) in points.iter().zip(resp) {
        for (j, weight) in responsibilities.iter().copied().enumerate() {
            weights[j] += weight;
            if weight > 0.0 {
                for (v, value) in point.iter().enumerate() {
                    means[j][v] += weight * value;
                }
            }
        }
    }
    weights = weights.iter().map(|sum| sum / n as f64).collect();
    let mut covs = Vec::with_capacity(clusters);
    for j in 0..clusters {
        let responsible = resp.iter().map(|row| row[j]).sum::<f64>();
        if responsible > 1e-10 {
            for value in &mut means[j] {
                *value /= responsible;
            }
            covs.push(fitted_covariance(points, resp, j, &means[j], kind));
        } else {
            means[j] = prev_means[j].clone();
            covs.push(prev_covs[j].clone());
        }
    }
    (weights, means, covs)
}

/// Expectation step: responsibilities and total log-likelihood.
fn e_step(
    points: &[Vec<f64>],
    weights: &[f64],
    means: &[Vec<f64>],
    covs: &[Vec<Vec<f64>>],
) -> (Vec<Vec<f64>>, f64) {
    let clusters = means.len();
    let factors: Vec<Option<(Cholesky, f64)>> =
        covs.iter().map(|cov| covariance_factor(cov)).collect();
    let mut resp = Vec::with_capacity(points.len());
    let mut log_likelihood = 0.0;
    for point in points {
        let logs: Vec<f64> = (0..clusters)
            .map(|j| match &factors[j] {
                Some((factor, logdet)) if weights[j] > 0.0 => {
                    weights[j].ln() + log_density(point, &means[j], factor, *logdet)
                }
                _ => f64::NEG_INFINITY,
            })
            .collect();
        let peak = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if !peak.is_finite() {
            resp.push(vec![1.0 / clusters as f64; clusters]);
            log_likelihood = f64::NEG_INFINITY;
            continue;
        }
        let scaled: Vec<f64> = logs.iter().map(|log| (log - peak).exp()).collect();
        let total: f64 = scaled.iter().sum();
        log_likelihood += peak + total.ln();
        resp.push(scaled.iter().map(|value| value / total).collect());
    }
    (resp, log_likelihood)
}

/// Gaussian mixture clustering of complete-case columns into `clusters`
/// components by expectation-maximisation from the deterministic k-means
/// solution; `standardize` z-scores the variables first. The result is empty
/// when there are no variables, no cases, `clusters` is 0 or exceeds the
/// cases, or standardisation meets a constant variable.
pub fn gmm(
    columns: &[&[f64]],
    clusters: usize,
    standardize: bool,
    kind: Covariance,
) -> Gmm {
    let n = columns.first().map_or(0, |column| column.len());
    if columns.is_empty() || n == 0 || clusters == 0 || clusters > n {
        return Gmm::empty();
    }
    let points = points_of(columns);
    let points = if standardize {
        match standardised(&points) {
            Some(points) => points,
            None => return Gmm::empty(),
        }
    } else {
        points
    };
    let width = points.first().map_or(0, Vec::len);
    let transposed = transpose(&points);
    let refs: Vec<&[f64]> = transposed.iter().map(Vec::as_slice).collect();
    let start = kmeans(&refs, clusters, false);
    if start.centers.is_empty() {
        return Gmm::empty();
    }
    let mut resp: Vec<Vec<f64>> = vec![vec![0.0; clusters]; n];
    for (row, &assignment) in resp.iter_mut().zip(&start.assignments) {
        row[assignment] = 1.0;
    }
    let means_init = start.centers.clone();
    let covs_init: Vec<Vec<Vec<f64>>> = (0..clusters)
        .map(|j| fitted_covariance(&points, &resp, j, &means_init[j], kind))
        .collect();
    let (mut weights, mut means, mut covs) = m_step(&points, &resp, kind, &means_init, &covs_init);
    let mut iterations = 0;
    let mut converged = false;
    let mut log_likelihood = f64::NEG_INFINITY;
    let mut previous: Option<f64> = None;
    for _ in 0..500 {
        let (next_resp, next_ll) = e_step(&points, &weights, &means, &covs);
        resp = next_resp;
        iterations += 1;
        let change = previous.map_or(f64::INFINITY, |old| (next_ll - old).abs());
        log_likelihood = next_ll;
        previous = Some(next_ll);
        if change <= 1e-10 * (1.0 + next_ll.abs()) {
            converged = true;
            break;
        }
        let (next_weights, next_means, next_covs) = m_step(&points, &resp, kind, &means, &covs);
        weights = next_weights;
        means = next_means;
        covs = next_covs;
    }
    if !log_likelihood.is_finite() {
        return Gmm::empty();
    }
    let mut assignments = vec![0usize; n];
    let mut probabilities = vec![0.0; n];
    for (i, row) in resp.iter().enumerate() {
        let mut best = 0;
        for (j, value) in row.iter().enumerate() {
            if *value > row[best] {
                best = j;
            }
        }
        assignments[i] = best;
        probabilities[i] = row[best];
    }
    // Printed order: descending weight, then smallest assigned case.
    let mut smallest = vec![usize::MAX; clusters];
    for (i, &c) in assignments.iter().enumerate() {
        smallest[c] = smallest[c].min(i);
    }
    let mut order: Vec<usize> = (0..clusters).collect();
    order.sort_by(|&a, &b| {
        weights[b]
            .partial_cmp(&weights[a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| smallest[a].cmp(&smallest[b]))
            .then_with(|| a.cmp(&b))
    });
    let mut relabel = vec![0usize; clusters];
    for (position, &old) in order.iter().enumerate() {
        relabel[old] = position;
    }
    let per_component = match kind {
        Covariance::Full => width * (width + 1) / 2,
        Covariance::Diagonal => width,
        Covariance::Spherical => 1,
    };
    let parameters = (clusters - 1 + clusters * width + clusters * per_component) as f64;
    Gmm {
        weights: order.iter().map(|&old| weights[old]).collect(),
        means: order.iter().map(|&old| means[old].clone()).collect(),
        assignments: assignments.iter().map(|&c| relabel[c]).collect(),
        probabilities,
        log_likelihood,
        bic: -2.0 * log_likelihood + parameters * (n as f64).ln(),
        aic: -2.0 * log_likelihood + 2.0 * parameters,
        iterations,
        converged,
    }
}

/// One DBSCAN clustering: labels `-1` for noise, else 0-based cluster ids in
/// order of first core point.
#[derive(Debug, Clone, PartialEq)]
pub struct Dbscan {
    /// Cluster of every case (`-1` is noise).
    pub assignments: Vec<i64>,
    /// Whether the case is a core point.
    pub core: Vec<bool>,
    /// Number of clusters (noise excluded).
    pub clusters: usize,
    /// Number of noise cases.
    pub noise: usize,
    /// Number of core points.
    pub core_count: usize,
}

impl Dbscan {
    pub(crate) fn empty() -> Self {
        Self {
            assignments: Vec::new(),
            core: Vec::new(),
            clusters: 0,
            noise: 0,
            core_count: 0,
        }
    }
}

/// Density-based clustering (DBSCAN) of complete-case columns: a case is a
/// core point when at least `min_points` cases (itself included) lie within
/// Euclidean distance `epsilon`; `standardize` z-scores the variables first.
/// The result is empty when there are no variables, no cases, the radius is
/// not positive and finite, `min_points` is 0, or standardisation meets a
/// constant variable.
pub fn dbscan(
    columns: &[&[f64]],
    epsilon: f64,
    min_points: usize,
    standardize: bool,
) -> Dbscan {
    let n = columns.first().map_or(0, |column| column.len());
    if columns.is_empty()
        || n == 0
        || min_points == 0
        || !epsilon.is_finite()
        || epsilon <= 0.0
    {
        return Dbscan::empty();
    }
    let points = points_of(columns);
    let points = if standardize {
        match standardised(&points) {
            Some(points) => points,
            None => return Dbscan::empty(),
        }
    } else {
        points
    };
    let limit = epsilon * epsilon;
    let neighbours: Vec<Vec<usize>> = points
        .iter()
        .enumerate()
        .map(|(i, point)| {
            points
                .iter()
                .enumerate()
                .filter(|(j, other)| {
                    *j == i || squared_distance(point, other) <= limit
                })
                .map(|(j, _)| j)
                .collect()
        })
        .collect();
    let core: Vec<bool> = neighbours.iter().map(|set| set.len() >= min_points).collect();
    let core_count = core.iter().filter(|&&value| value).count();
    let mut labels: Vec<Option<i64>> = vec![None; n];
    let mut expanded = vec![false; n];
    let mut next_id: i64 = 0;
    for start in 0..n {
        if labels[start].is_some() || !core[start] {
            continue;
        }
        let id = next_id;
        next_id += 1;
        labels[start] = Some(id);
        expanded[start] = true;
        let mut queue: std::collections::VecDeque<usize> =
            neighbours[start].iter().copied().collect();
        while let Some(j) = queue.pop_front() {
            if labels[j].is_none() {
                labels[j] = Some(id);
            }
            if expanded[j] {
                continue;
            }
            expanded[j] = true;
            if core[j] {
                queue.extend(neighbours[j].iter().copied());
            }
        }
    }
    let assignments: Vec<i64> = labels.iter().map(|label| label.unwrap_or(-1)).collect();
    let noise = assignments.iter().filter(|&&label| label < 0).count();
    Dbscan {
        assignments,
        core,
        clusters: next_id as usize,
        noise,
        core_count,
    }
}

/// One PAM (partitioning around medoids) solution, medoids in printed order.
#[derive(Debug, Clone, PartialEq)]
pub struct Pam {
    /// Medoid case index per cluster, printed order.
    pub medoids: Vec<usize>,
    /// Cluster index (0-based) of every case.
    pub assignments: Vec<usize>,
    /// Cases per cluster.
    pub sizes: Vec<usize>,
    /// Total dissimilarity to the assigned medoids.
    pub total: f64,
    /// Improving swaps applied after BUILD.
    pub swaps: usize,
}

impl Pam {
    pub(crate) fn empty() -> Self {
        Self {
            medoids: Vec::new(),
            assignments: Vec::new(),
            sizes: Vec::new(),
            total: f64::NAN,
            swaps: 0,
        }
    }
}

/// Total dissimilarity of every case to its nearest medoid.
fn medoid_cost(dissimilarities: &[Vec<f64>], medoids: &[usize]) -> f64 {
    dissimilarities
        .iter()
        .map(|row| {
            medoids
                .iter()
                .map(|&m| row[m])
                .fold(f64::INFINITY, f64::min)
        })
        .sum()
}

/// PAM k-medoids clustering of complete-case columns: Kaufman-Rousseeuw
/// BUILD followed by improving SWAP exchanges under the chosen dissimilarity;
/// `standardize` z-scores the variables first. The result is empty when
/// there are no variables, no cases, `clusters` is 0 or exceeds the cases, or
/// standardisation meets a constant variable.
pub fn kmedoids_pam(
    columns: &[&[f64]],
    clusters: usize,
    distance: Distance,
    standardize: bool,
) -> Pam {
    let n = columns.first().map_or(0, |column| column.len());
    if columns.is_empty() || n == 0 || clusters == 0 || clusters > n {
        return Pam::empty();
    }
    let points = points_of(columns);
    let points = if standardize {
        match standardised(&points) {
            Some(points) => points,
            None => return Pam::empty(),
        }
    } else {
        points
    };
    let dissimilarities: Vec<Vec<f64>> = points
        .iter()
        .map(|a| {
            points
                .iter()
                .map(|b| dissimilarity(a, b, distance, false))
                .collect()
        })
        .collect();
    // BUILD: first medoid minimises the row total, then greedy additions.
    let mut medoids: Vec<usize> = Vec::with_capacity(clusters);
    {
        let mut best: Option<(f64, usize)> = None;
        for (i, row) in dissimilarities.iter().enumerate() {
            let total: f64 = row.iter().sum();
            if best.is_none_or(|(current, _)| total < current) {
                best = Some((total, i));
            }
        }
        medoids.push(best.expect("cases exist").1);
        while medoids.len() < clusters {
            let mut best: Option<(f64, usize)> = None;
            for candidate in 0..n {
                if medoids.contains(&candidate) {
                    continue;
                }
                let mut trial = medoids.clone();
                trial.push(candidate);
                let total = medoid_cost(&dissimilarities, &trial);
                if best.is_none_or(|(current, _)| total < current) {
                    best = Some((total, candidate));
                }
            }
            medoids.push(best.expect("a candidate exists").1);
        }
    }
    // SWAP: exchange the medoid position for the best improving candidate.
    let mut current = medoid_cost(&dissimilarities, &medoids);
    let mut swaps = 0;
    loop {
        let mut best: Option<(f64, usize, usize)> = None;
        for position in 0..medoids.len() {
            for candidate in 0..n {
                if medoids.contains(&candidate) {
                    continue;
                }
                let mut trial = medoids.clone();
                trial[position] = candidate;
                let total = medoid_cost(&dissimilarities, &trial);
                if best.is_none_or(|(best_total, _, _)| total < best_total) {
                    best = Some((total, position, candidate));
                }
            }
        }
        match best {
            Some((total, position, candidate)) if total < current - 1e-12 * (1.0 + current) => {
                medoids[position] = candidate;
                current = total;
                swaps += 1;
                if swaps >= 1000 {
                    break;
                }
            }
            _ => break,
        }
    }
    let mut assignments = vec![0usize; n];
    for (i, row) in dissimilarities.iter().enumerate() {
        let mut best_position = 0;
        let mut best_distance = f64::INFINITY;
        for (position, &m) in medoids.iter().enumerate() {
            if row[m] < best_distance {
                best_distance = row[m];
                best_position = position;
            }
        }
        assignments[i] = best_position;
    }
    // Printed order: descending size, then smallest member case.
    let mut sizes = vec![0usize; clusters];
    let mut smallest = vec![usize::MAX; clusters];
    for (i, &c) in assignments.iter().enumerate() {
        sizes[c] += 1;
        smallest[c] = smallest[c].min(i);
    }
    let mut order: Vec<usize> = (0..clusters).collect();
    order.sort_by(|&a, &b| {
        sizes[b]
            .cmp(&sizes[a])
            .then_with(|| smallest[a].cmp(&smallest[b]))
            .then_with(|| a.cmp(&b))
    });
    let mut relabel = vec![0usize; clusters];
    for (position, &old) in order.iter().enumerate() {
        relabel[old] = position;
    }
    Pam {
        medoids: order.iter().map(|&old| medoids[old]).collect(),
        assignments: assignments.iter().map(|&c| relabel[c]).collect(),
        sizes: order.iter().map(|&old| sizes[old]).collect(),
        total: current,
        swaps,
    }
}

/// Silhouette widths of a given partition of the complete cases.
#[derive(Debug, Clone, PartialEq)]
pub struct Silhouette {
    /// Distinct labels present, ascending.
    pub labels: Vec<usize>,
    /// Cases per label, aligned with `labels`.
    pub sizes: Vec<usize>,
    /// Mean silhouette per label, aligned with `labels`.
    pub means: Vec<f64>,
    /// Silhouette of every case (singletons score 0).
    pub values: Vec<f64>,
    /// Mean silhouette over all cases.
    pub overall: f64,
}

impl Silhouette {
    pub(crate) fn empty() -> Self {
        Self {
            labels: Vec::new(),
            sizes: Vec::new(),
            means: Vec::new(),
            values: Vec::new(),
            overall: f64::NAN,
        }
    }
}

/// Silhouette widths of `labels` over complete-case columns under the chosen
/// dissimilarity; `standardize` z-scores the variables first. The result is
/// empty when there are no variables, fewer than two cases, the labels do not
/// match the cases, fewer than two labels are present, or standardisation
/// meets a constant variable.
pub fn silhouette(
    columns: &[&[f64]],
    labels: &[usize],
    distance: Distance,
    standardize: bool,
) -> Silhouette {
    let n = columns.first().map_or(0, |column| column.len());
    if columns.is_empty() || n < 2 || labels.len() != n {
        return Silhouette::empty();
    }
    let points = points_of(columns);
    let points = if standardize {
        match standardised(&points) {
            Some(points) => points,
            None => return Silhouette::empty(),
        }
    } else {
        points
    };
    let mut distinct: Vec<usize> = labels.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    if distinct.len() < 2 {
        return Silhouette::empty();
    }
    let dissimilarities: Vec<Vec<f64>> = points
        .iter()
        .map(|a| {
            points
                .iter()
                .map(|b| dissimilarity(a, b, distance, false))
                .collect()
        })
        .collect();
    let position_of = |label: usize| {
        distinct
            .iter()
            .position(|value| *value == label)
            .expect("label is distinct")
    };
    let mut values = vec![0.0; n];
    for i in 0..n {
        let own = position_of(labels[i]);
        let mut own_total = 0.0;
        let mut own_count = 0usize;
        let mut other_totals = vec![0.0; distinct.len()];
        let mut other_counts = vec![0usize; distinct.len()];
        for (j, &label) in labels.iter().enumerate() {
            if j == i {
                continue;
            }
            let group = position_of(label);
            if group == own {
                own_total += dissimilarities[i][j];
                own_count += 1;
            } else {
                other_totals[group] += dissimilarities[i][j];
                other_counts[group] += 1;
            }
        }
        if own_count == 0 {
            values[i] = 0.0;
            continue;
        }
        let a = own_total / own_count as f64;
        let mut b = f64::INFINITY;
        for group in 0..distinct.len() {
            if group != own && other_counts[group] > 0 {
                b = b.min(other_totals[group] / other_counts[group] as f64);
            }
        }
        let scale = a.max(b);
        values[i] = if scale > 0.0 { (b - a) / scale } else { 0.0 };
    }
    let mut sizes = vec![0usize; distinct.len()];
    let mut sums = vec![0.0; distinct.len()];
    for (i, &label) in labels.iter().enumerate() {
        let group = position_of(label);
        sizes[group] += 1;
        sums[group] += values[i];
    }
    let means: Vec<f64> = sums
        .iter()
        .zip(&sizes)
        .map(|(sum, size)| sum / *size as f64)
        .collect();
    let overall = values.iter().sum::<f64>() / n as f64;
    Silhouette {
        labels: distinct,
        sizes,
        means,
        values,
        overall,
    }
}
