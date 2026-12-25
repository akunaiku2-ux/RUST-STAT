//! The computations of `general.cluster`: deterministic multi-start k-means and
//! agglomerative hierarchical clustering with Lance-Williams updates.
//! Specification: `docs/literature/cluster.md`.

use crate::reliability::total;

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
