//! Agreement with direct definitions, which use `n x n` matrices or repeated fits.

use proptest::prelude::*;
use stat_linalg::{Cholesky, Matrix, Svd, SymmetricEigen};
use stat_model::{
    ClusterCorrection, Hac, HcCorrection, Kernel, LinearModel, PolynomialFit, RobustCovariance,
};

const TOLERANCE: f64 = 1e-10;

#[derive(Debug, Clone)]
struct Case {
    x: Matrix,
    y: Vec<f64>,
    labels: [Vec<usize>; 3],
}

impl Case {
    fn model(&self) -> LinearModel {
        LinearModel::ordinary(&self.x, &self.y).unwrap()
    }

    /// Well conditioned, so that the direct definitions are accurate themselves.
    fn is_regular(&self) -> bool {
        let values = Svd::new(&self.x).unwrap().singular_values;
        values.last().unwrap() / values[0] > 0.02
    }

    fn inverse(&self) -> Matrix {
        let product = self.x.transpose().multiply(&self.x).unwrap();
        Cholesky::new(&product).unwrap().inverse().unwrap()
    }

    /// `(X'X)^-1 X' S X (X'X)^-1` with `S_ij = weight(i, j) e_i e_j`.
    fn pairwise(&self, weight: impl Fn(usize, usize) -> f64) -> Matrix {
        let n = self.y.len();
        let e = self.model().residuals().to_vec();
        let middle = Matrix::from_fn(n, n, |i, j| weight(i, j) * e[i] * e[j]);
        let half = self.x.multiply(&self.inverse()).unwrap();
        sandwich(&half, &middle)
    }

    fn residual_maker(&self) -> Matrix {
        let half = self.x.multiply(&self.inverse()).unwrap();
        let hat = half.multiply(&self.x.transpose()).unwrap();
        Matrix::from_fn(self.y.len(), self.y.len(), |i, j| {
            f64::from(u8::from(i == j)) - 0.5 * (hat[(i, j)] + hat[(j, i)])
        })
    }

    /// Without the rows for which `out` holds.
    fn without(&self, out: impl Fn(usize) -> bool) -> Option<Vec<f64>> {
        let rows: Vec<usize> = (0..self.y.len()).filter(|&i| !out(i)).collect();
        let x = Matrix::from_fn(rows.len(), self.x.columns(), |i, j| self.x[(rows[i], j)]);
        let y: Vec<f64> = rows.iter().map(|&i| self.y[i]).collect();
        let model = LinearModel::ordinary(&x, &y).unwrap();
        (model.rank() == self.x.columns()).then(|| model.coefficients().to_vec())
    }
}

/// `half' middle half`
fn sandwich(half: &Matrix, middle: &Matrix) -> Matrix {
    half.transpose()
        .multiply(middle)
        .unwrap()
        .multiply(half)
        .unwrap()
}

fn case() -> impl Strategy<Value = Case> {
    (1_usize..=4, 10_usize..=24).prop_flat_map(|(k, n)| {
        let entries = prop::collection::vec(-1.0..1.0_f64, n * k);
        let labels = || prop::collection::vec(0_usize..5, n);
        (
            entries,
            prop::collection::vec(-1.0..1.0_f64, n),
            labels(),
            labels(),
            labels(),
        )
            .prop_map(move |(mut entries, y, a, b, c)| {
                entries[..n].fill(1.0);
                Case {
                    x: Matrix::from_columns(n, k, entries).unwrap(),
                    y,
                    labels: [a, b, c],
                }
            })
    })
}

fn several(labels: &[usize]) -> bool {
    labels.iter().any(|label| *label != labels[0])
}

/// Compares in units of standard errors.
fn agrees(case: &Case, actual: &Matrix, expected: &Matrix) -> Result<(), TestCaseError> {
    let classical = case.model().covariance().unwrap();
    let k = actual.rows();
    let size: Vec<f64> = (0..k)
        .map(|j| (classical[(j, j)] + expected[(j, j)].abs()).sqrt())
        .collect();
    for i in 0..k {
        for j in 0..k {
            let difference = (actual[(i, j)] - expected[(i, j)]).abs();
            prop_assert!(
                difference <= TOLERANCE * size[i] * size[j],
                "{actual:?} {expected:?}"
            );
        }
    }
    Ok(())
}

fn has_no_negative_variance(robust: &RobustCovariance) -> bool {
    let values = SymmetricEigen::new(&robust.matrix).unwrap().values;
    let largest = values.iter().fold(0.0_f64, |max, v| max.max(v.abs()));
    values.iter().all(|v| *v >= -1e-11 * largest)
}

/// Rows of every cluster.
fn members(labels: &[usize]) -> Vec<Vec<usize>> {
    (0..5)
        .map(|g| (0..labels.len()).filter(|&i| labels[i] == g).collect())
        .filter(|rows: &Vec<usize>| !rows.is_empty())
        .collect()
}

/// `(I - H_gg)^(-1/2)`, or `None` if it is badly conditioned.
fn inverse_root(maker: &Matrix, rows: &[usize]) -> Option<Matrix> {
    let m = rows.len();
    let block = Matrix::from_fn(m, m, |i, j| maker[(rows[i], rows[j])]);
    let eigen = SymmetricEigen::new(&block).unwrap();
    if eigen.values.iter().any(|v| *v < 0.05) {
        return None;
    }
    Some(Matrix::from_fn(m, m, |i, j| {
        (0..m)
            .map(|l| eigen.vectors[(i, l)] * eigen.vectors[(j, l)] / eigen.values[l].sqrt())
            .sum()
    }))
}

proptest! {
    #![proptest_config(ProptestConfig { max_global_rejects: 100_000_000, cases: 20_000, ..ProptestConfig::default() })]

    /// Leaving out one observation at a time changes the coefficients by `(X'X)^-1 x e / (1 - h)`.
    #[test]
    fn hc3_is_the_jackknife(case in case()) {
        prop_assume!(case.is_regular());
        let sandwich = case.model().sandwich().unwrap();
        prop_assume!(sandwich.leverages().iter().all(|h| *h < 0.95));
        let full = case.model().coefficients().to_vec();
        let k = full.len();
        let mut expected = Matrix::zeros(k, k);
        for i in 0..case.y.len() {
            let b = case.without(|row| row == i).unwrap();
            for a in 0..k {
                for c in 0..k {
                    expected[(a, c)] += (b[a] - full[a]) * (b[c] - full[c]);
                }
            }
        }
        let robust = sandwich.heteroskedastic(HcCorrection::Hc3).unwrap();
        agrees(&case, &robust.matrix, &expected)?;
    }

    #[test]
    fn other_corrections_follow_their_definition(case in case()) {
        prop_assume!(case.is_regular());
        let sandwich = case.model().sandwich().unwrap();
        prop_assume!(sandwich.leverages().iter().all(|h| *h < 0.95));
        let maker = case.residual_maker();
        let (n, k) = (case.y.len() as f64, case.x.columns() as f64);
        for kind in [HcCorrection::Hc0, HcCorrection::Hc1, HcCorrection::Hc2, HcCorrection::Hc4] {
            let expected = case.pairwise(|i, j| {
                let kept = maker[(i, i)];
                match kind {
                    _ if i != j => 0.0,
                    HcCorrection::Hc1 => n / (n - k),
                    HcCorrection::Hc2 => 1.0 / kept,
                    HcCorrection::Hc4 => libm::pow(kept, -(n * (1.0 - kept) / k).min(4.0)),
                    _ => 1.0,
                }
            });
            let robust = sandwich.heteroskedastic(kind).unwrap();
            agrees(&case, &robust.matrix, &expected)?;
        }
    }

    #[test]
    fn cr3_is_the_cluster_jackknife(case in case()) {
        prop_assume!(case.is_regular() && several(&case.labels[0]));
        let clusters = members(&case.labels[0]);
        let maker = case.residual_maker();
        prop_assume!(clusters.iter().all(|rows| inverse_root(&maker, rows).is_some()));
        let full = case.model().coefficients().to_vec();
        let k = full.len();
        let factor = 1.0 - 1.0 / clusters.len() as f64;
        let mut expected = Matrix::zeros(k, k);
        for rows in &clusters {
            let b = case.without(|row| rows.contains(&row)).unwrap();
            for a in 0..k {
                for c in 0..k {
                    expected[(a, c)] += factor * (b[a] - full[a]) * (b[c] - full[c]);
                }
            }
        }
        let sandwich = case.model().sandwich().unwrap();
        let robust = sandwich.clustered(&[&case.labels[0]], ClusterCorrection::Cr3).unwrap();
        agrees(&case, &robust.matrix, &expected)?;
    }

    /// CR2 and its degrees of freedom from the full projection matrix.
    #[test]
    fn cr2_follows_its_definition(case in case(), direction in prop::collection::vec(-1.0..1.0_f64, 4)) {
        prop_assume!(case.is_regular() && several(&case.labels[0]));
        let clusters = members(&case.labels[0]);
        let maker = case.residual_maker();
        let roots: Option<Vec<Matrix>> =
            clusters.iter().map(|rows| inverse_root(&maker, rows)).collect();
        prop_assume!(roots.is_some());
        let roots = roots.unwrap();
        let (n, k) = (case.y.len(), case.x.columns());
        let half = case.x.multiply(&case.inverse()).unwrap();
        // Column g, for coefficient j: the weights of the errors in the adjusted sum of cluster g.
        let adjusted = |g: usize, j: usize| -> Vec<f64> {
            let rows = &clusters[g];
            let own: Vec<f64> = rows.iter().map(|&i| half[(i, j)]).collect();
            let own = roots[g].multiply_vector(&own).unwrap();
            (0..n)
                .map(|i| rows.iter().zip(&own).map(|(&r, w)| maker[(i, r)] * w).sum())
                .collect()
        };
        let inner = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let weights: Vec<Vec<Vec<f64>>> = (0..clusters.len())
            .map(|g| (0..k).map(|j| adjusted(g, j)).collect())
            .collect();
        let expected = Matrix::from_fn(k, k, |a, b| {
            weights.iter().map(|w| inner(&w[a], &case.y) * inner(&w[b], &case.y)).sum()
        });
        let sandwich = case.model().sandwich().unwrap();
        let robust = sandwich.clustered(&[&case.labels[0]], ClusterCorrection::Cr2).unwrap();
        agrees(&case, &robust.matrix, &expected)?;

        let contrast = &direction[..k];
        prop_assume!(inner(contrast, contrast) > 0.01);
        let combined: Vec<Vec<f64>> = weights
            .iter()
            .map(|w| (0..n).map(|i| (0..k).map(|j| contrast[j] * w[j][i]).sum()).collect())
            .collect();
        let trace: f64 = combined.iter().map(|w| inner(w, w)).sum();
        let square: f64 = (combined.iter())
            .flat_map(|a| combined.iter().map(move |b| inner(a, b)))
            .map(|v| v * v)
            .sum();
        let df = sandwich.satterthwaite(contrast, Some(&case.labels[0])).unwrap();
        prop_assert!((df * square / (trace * trace) - 1.0).abs() < 1e-9, "{df}");
        prop_assert!(df <= clusters.len() as f64 * (1.0 + 1e-9));
    }

    /// The multi-way estimator without corrections counts every pair that shares a cluster once.
    #[test]
    fn multi_way_clusters_count_every_pair_once(case in case()) {
        prop_assume!(case.is_regular() && case.labels.iter().all(|labels| several(labels)));
        let sandwich = case.model().sandwich().unwrap();
        for count in 1..=3 {
            let labels: Vec<&[usize]> = case.labels[..count].iter().map(Vec::as_slice).collect();
            let robust = sandwich.clustered(&labels, ClusterCorrection::Cr0).unwrap();
            prop_assert!(has_no_negative_variance(&robust));
            if !robust.truncated {
                let expected = case.pairwise(|i, j| {
                    f64::from(u8::from(labels.iter().any(|labels| labels[i] == labels[j])))
                });
                agrees(&case, &robust.matrix, &expected)?;
            }
        }
    }

    #[test]
    fn autocorrelation_follows_its_definition(case in case(), bandwidth in 0.5..12.0_f64, gap in 1_usize..5) {
        prop_assume!(case.is_regular());
        let n = case.y.len();
        let units: Vec<usize> = (0..n).map(|i| i % 3).collect();
        // A gap in time, and rows in an order that is not that of time.
        let times: Vec<i64> = (0..n).rev().map(|i| (i / 3 + if i > n / 2 { gap } else { 0 }) as i64).collect();
        let units: Vec<usize> = units.into_iter().rev().collect();
        let sandwich = case.model().sandwich().unwrap();
        for kernel in [Kernel::Bartlett, Kernel::Parzen, Kernel::QuadraticSpectral] {
            let hac = Hac { kernel, bandwidth, small_sample: false };
            let weight = |i: usize, j: usize| {
                let x = (times[i] - times[j]).abs() as f64 / bandwidth;
                match kernel {
                    _ if times[i] == times[j] => 1.0,
                    Kernel::Bartlett if x < 1.0 => 1.0 - x,
                    Kernel::Parzen if x < 0.5 => 1.0 - 6.0 * x.powi(2) + 6.0 * x.powi(3),
                    Kernel::Parzen if x < 1.0 => 2.0 * (1.0 - x).powi(3),
                    Kernel::QuadraticSpectral => {
                        let z = 6.0 * std::f64::consts::PI * x / 5.0;
                        3.0 / z.powi(2) * (libm::sin(z) / z - libm::cos(z))
                    }
                    _ => 0.0,
                }
            };
            let robust = sandwich.autocorrelated(&times, Some(&units), &hac).unwrap();
            let own = |i: usize, j: usize| f64::from(u8::from(units[i] == units[j]));
            agrees(&case, &robust.matrix, &case.pairwise(|i, j| own(i, j) * weight(i, j)))?;
            prop_assert!(has_no_negative_variance(&robust));
            let robust = sandwich.driscoll_kraay(&times, &hac).unwrap();
            agrees(&case, &robust.matrix, &case.pairwise(weight))?;
        }
    }

    /// Clusters of one observation are no clusters.
    #[test]
    fn single_observations_as_clusters(case in case()) {
        let sandwich = case.model().sandwich().unwrap();
        prop_assume!(case.is_regular() && sandwich.leverages().iter().all(|h| *h < 0.95));
        let n = case.y.len();
        let own: Vec<usize> = (0..n).collect();
        for (cluster, single, factor) in [
            (ClusterCorrection::Cr0, HcCorrection::Hc0, 1.0),
            (ClusterCorrection::Cr1, HcCorrection::Hc1, 1.0),
            (ClusterCorrection::Cr1EachTerm, HcCorrection::Hc1, 1.0),
            (ClusterCorrection::Cr2, HcCorrection::Hc2, 1.0),
            (ClusterCorrection::Cr3, HcCorrection::Hc3, 1.0 - 1.0 / n as f64),
        ] {
            let robust = sandwich.clustered(&[&own], cluster).unwrap();
            let single = sandwich.heteroskedastic(single).unwrap().matrix;
            let expected = Matrix::from_fn(single.rows(), single.rows(), |i, j| factor * single[(i, j)]);
            agrees(&case, &robust.matrix, &expected)?;
        }
    }

    /// Units of measurement and the numbering of clusters do not matter.
    #[test]
    fn units_and_labels_do_not_matter(case in case(), exponents in prop::collection::vec(-20_i32..20, 5)) {
        prop_assume!(case.labels.iter().all(|labels| several(labels)));
        let k = case.x.columns();
        let units: Vec<f64> = exponents.iter().map(|&e| 10.0_f64.powi(e)).collect();
        let other = Case {
            x: Matrix::from_fn(case.y.len(), k, |i, j| units[j] * case.x[(i, j)]),
            y: case.y.iter().map(|y| units[4] * y).collect(),
            labels: case.labels.clone().map(|labels| labels.iter().map(|g| 1000 - 7 * g).collect()),
        };
        prop_assume!(case.is_regular());
        let covariance = |case: &Case| {
            let labels: [&[usize]; 2] = [&case.labels[0], &case.labels[1]];
            let sandwich = case.model().sandwich().unwrap();
            sandwich.clustered(&labels, ClusterCorrection::Cr1EachTerm).unwrap().matrix
        };
        let changed = covariance(&other);
        let back = Matrix::from_fn(k, k, |i, j| {
            changed[(i, j)] * units[i] / units[4] * units[j] / units[4]
        });
        agrees(&case, &back, &covariance(&case))?;
    }

    #[test]
    fn weights_are_a_diagonal_covariance(case in case(), exponents in prop::collection::vec(-3.0..3.0_f64, 24)) {
        prop_assume!(case.is_regular());
        let n = case.y.len();
        let weights: Vec<f64> = exponents[..n].iter().map(|e| libm::exp2(*e)).collect();
        let variances = Matrix::from_fn(n, n, |i, j| if i == j { 1.0 / weights[i] } else { 0.0 });
        let weighted = LinearModel::weighted(&case.x, &case.y, &weights).unwrap();
        let general = LinearModel::generalised(&case.x, &case.y, &variances).unwrap();
        for (a, b) in weighted.coefficients().iter().zip(general.coefficients()) {
            prop_assert!((a - b).abs() < 1e-11);
        }
        for (a, b) in weighted.residuals().iter().zip(general.residuals()) {
            prop_assert!((a - b).abs() < 1e-11);
        }
        agrees(&case, &weighted.covariance().unwrap(), &general.covariance().unwrap())?;
        let (a, b) = (weighted.total_sum_of_squares(true), general.total_sum_of_squares(true));
        prop_assert!((a - b).abs() <= 1e-11 * a);
        prop_assert!(weighted.residual_sum_of_squares() <= a * (1.0 + 1e-12));
    }

    /// A quadratic polynomial agrees with the plain regression on powers.
    #[test]
    fn polynomials_agree_with_powers(case in case(), shift in -3.0..3.0_f64) {
        let n = case.y.len();
        let x: Vec<f64> = (0..n).map(|i| i as f64 / n as f64 + shift).collect();
        let weights: Vec<f64> = case.y.iter().map(|y| 1.5 + y).collect();
        let powers = Matrix::from_fn(n, 3, |i, j| x[i].powi(j as i32));
        let plain = LinearModel::weighted(&powers, &case.y, &weights).unwrap();
        let fit = PolynomialFit::new(&x, &case.y, 2, Some(&weights)).unwrap();
        let expected = plain.covariance().unwrap();
        let actual = fit.covariance(&fit.model().covariance().unwrap()).unwrap();
        for j in 0..3 {
            let error = expected[(j, j)].sqrt();
            prop_assert!((plain.coefficients()[j] - fit.coefficients()[j]).abs() < 1e-9 * error);
            prop_assert!((actual[(j, j)].sqrt() / error - 1.0).abs() < 1e-9);
        }
    }
}
