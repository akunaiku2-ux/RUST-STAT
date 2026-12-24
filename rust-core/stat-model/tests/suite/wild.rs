//! The wild cluster bootstrap against samples that are built and fitted one by one.

use proptest::prelude::*;
use stat_linalg::{Matrix, Svd};
use stat_model::{ClusterCorrection, LinearModel, ModelError, WildCluster, WildScores, WildTest};
use stat_resample::{ResampleError, Streams, WildWeights, unobserved};

const ALL: [WildScores; 4] = [
    WildScores {
        restricted: false,
        adjusted: false,
    },
    WildScores {
        restricted: false,
        adjusted: true,
    },
    WildScores {
        restricted: true,
        adjusted: false,
    },
    WildScores {
        restricted: true,
        adjusted: true,
    },
];

#[derive(Debug, Clone)]
struct Case {
    x: Matrix,
    y: Vec<f64>,
    labels: Vec<usize>,
    value: f64,
}

const CLUSTERS: usize = 5;

fn case() -> impl Strategy<Value = Case> {
    (2_usize..=4, 18_usize..=30).prop_flat_map(|(k, n)| {
        (
            prop::collection::vec(-1.0..1.0_f64, n * k),
            prop::collection::vec(-1.0..1.0_f64, n),
            prop::collection::vec(0..CLUSTERS, n),
            -0.5..0.5_f64,
        )
            .prop_map(move |(mut entries, y, mut labels, value)| {
                entries[..n].fill(1.0);
                // No cluster is empty.
                for (g, label) in labels.iter_mut().take(CLUSTERS).enumerate() {
                    *label = g;
                }
                Case {
                    x: Matrix::from_columns(n, k, entries).unwrap(),
                    y,
                    labels,
                    value,
                }
            })
    })
}

fn is_regular(x: &Matrix) -> bool {
    let values = Svd::new(x).unwrap().singular_values;
    values.last().unwrap() / values[0] > 0.05
}

impl Case {
    fn contrast(&self) -> Vec<f64> {
        let mut contrast = vec![0.0; self.x.columns()];
        *contrast.last_mut().unwrap() = 1.0;
        contrast
    }

    fn run(&self, scores: WildScores) -> WildTest {
        let model = LinearModel::ordinary(&self.x, &self.y).unwrap();
        WildCluster::new(&model, &self.labels, &self.contrast(), self.value, scores)
            .unwrap()
            .test(
                WildWeights::Rademacher,
                1 << CLUSTERS,
                &Streams::new(1),
                &unobserved,
            )
            .unwrap()
    }

    /// Coefficients from some rows; the last one is fixed if the fit is restricted.
    fn fit(&self, rows: &[usize], restricted: bool) -> Option<Vec<f64>> {
        let last = self.x.columns() - 1;
        let k = if restricted { last } else { last + 1 };
        let x = Matrix::from_fn(rows.len(), k, |i, j| self.x[(rows[i], j)]);
        if rows.len() <= k || !is_regular(&x) {
            return None;
        }
        let y: Vec<f64> = rows
            .iter()
            .map(|&i| {
                self.y[i]
                    - if restricted {
                        self.value * self.x[(i, last)]
                    } else {
                        0.0
                    }
            })
            .collect();
        let mut coefficients = LinearModel::ordinary(&x, &y)
            .unwrap()
            .coefficients()
            .to_vec();
        if restricted {
            coefficients.push(self.value);
        }
        Some(coefficients)
    }

    /// Fitted values and residuals from which the samples are made.
    fn generator(&self, scores: WildScores) -> Option<(Vec<f64>, Vec<f64>, f64)> {
        let n = self.y.len();
        let all: Vec<usize> = (0..n).collect();
        let coefficients = self.fit(&all, scores.restricted)?;
        let fitted = self.x.multiply_vector(&coefficients).unwrap();
        let mut residuals: Vec<f64> = (0..n).map(|i| self.y[i] - fitted[i]).collect();
        if scores.adjusted {
            for g in 0..CLUSTERS {
                let rest: Vec<usize> = (0..n).filter(|&i| self.labels[i] != g).collect();
                let other = self
                    .x
                    .multiply_vector(&self.fit(&rest, scores.restricted)?)
                    .unwrap();
                for i in (0..n).filter(|&i| self.labels[i] == g) {
                    residuals[i] = self.y[i] - other[i];
                }
            }
        }
        Some((fitted, residuals, *coefficients.last().unwrap()))
    }

    /// t statistic of the last coefficient, and its standard error.
    fn statistic(&self, y: &[f64], value: f64) -> (f64, f64) {
        let last = self.x.columns() - 1;
        let model = LinearModel::ordinary(&self.x, y).unwrap();
        let covariance = model
            .sandwich()
            .unwrap()
            .clustered(&[&self.labels], ClusterCorrection::Cr1)
            .unwrap()
            .matrix;
        let error = covariance[(last, last)].sqrt();
        ((model.coefficients()[last] - value) / error, error)
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 20_000, max_global_rejects: 100_000_000, ..ProptestConfig::default() })]

    #[test]
    fn replicates_equal_fits_of_explicit_samples(case in case()) {
        prop_assume!(is_regular(&case.x));
        for scores in ALL {
            let generator = case.generator(scores);
            prop_assume!(generator.is_some());
            let (fitted, residuals, centre) = generator.unwrap();
            let test = case.run(scores);
            prop_assert!(test.enumerated);
            prop_assert_eq!(test.replicates.len(), 1 << CLUSTERS);
            let (statistic, usual) = case.statistic(&case.y, case.value);
            prop_assert!((test.statistic - statistic).abs() <= 1e-9 * statistic.abs().max(1.0));
            for (pattern, &t) in test.replicates.iter().enumerate() {
                let y: Vec<f64> = (0..case.y.len())
                    .map(|i| {
                        let sign = if (pattern >> case.labels[i]) & 1 == 0 { 1.0 } else { -1.0 };
                        fitted[i] + sign * residuals[i]
                    })
                    .collect();
                let (expected, error) = case.statistic(&y, centre);
                // Nearly vanishing standard errors magnify rounding.
                if error > 1e-3 * usual {
                    prop_assert!(
                        (t - expected).abs() <= 1e-8 * expected.abs().max(1.0),
                        "{scores:?} {pattern}: {t} {expected}"
                    );
                }
            }
        }
    }

    /// Other coordinates for the same model and hypothesis: `X A` with the contrast `A' r`.
    #[test]
    fn the_test_does_not_depend_on_the_parametrisation(
        case in case(),
        a in prop::collection::vec(-1.0..1.0_f64, 6),
        scale in 0.01..100.0_f64,
    ) {
        prop_assume!(is_regular(&case.x));
        let k = case.x.columns();
        let change = Matrix::from_fn(k, k, |i, j| match i.cmp(&j) {
            std::cmp::Ordering::Equal => if i == 0 { scale } else { 1.0 },
            std::cmp::Ordering::Less => a[i + j - 1],
            std::cmp::Ordering::Greater => 0.0,
        });
        let x = case.x.multiply(&change).unwrap();
        let contrast = change.transpose().multiply_vector(&case.contrast()).unwrap();
        let model = LinearModel::ordinary(&x, &case.y).unwrap();
        for scores in ALL {
            // A refusal must also be the same.
            let original = LinearModel::ordinary(&case.x, &case.y).unwrap();
            let first = WildCluster::new(
                &original, &case.labels, &case.contrast(), case.value, scores,
            );
            let second = WildCluster::new(&model, &case.labels, &contrast, case.value, scores);
            prop_assert_eq!(first.is_ok(), second.is_ok());
            let (Ok(first), Ok(second)) = (first, second) else { continue };
            let run = |wild: WildCluster| {
                wild.test(WildWeights::Webb, 50, &Streams::new(3), &unobserved).unwrap()
            };
            let (first, second) = (run(first), run(second));
            prop_assert!((first.statistic - second.statistic).abs() <= 1e-8 * first.statistic.abs().max(1.0));
            prop_assert_eq!(first.replicates.len(), second.replicates.len());
            for (a, b) in first.replicates.iter().zip(&second.replicates) {
                prop_assert!((a - b).abs() <= 1e-7 * a.abs().max(1.0).powi(2), "{a} {b}");
            }
        }
    }
}

fn example() -> Case {
    let n = 30;
    let mut random = Streams::new(12).stream(0);
    let mut draw = || WildWeights::Normal.draw(&mut random);
    Case {
        x: Matrix::from_columns(
            n,
            2,
            (0..2 * n)
                .map(|i| if i < n { 1.0 } else { draw() })
                .collect(),
        )
        .unwrap(),
        y: (0..n).map(|_| draw()).collect(),
        labels: (0..n).map(|i| i % CLUSTERS).collect(),
        value: 0.1,
    }
}

/// The samples with all signs equal repeat the statistic of the data.
#[test]
fn restricted_samples_contain_the_data() {
    let test = example().run(ALL[2]);
    assert!((test.replicates[0] - test.statistic).abs() < 1e-10);
    assert!((test.replicates[31] + test.statistic).abs() < 1e-10);
    assert!(test.ties >= 2);
    assert!(test.p_value_with_ties() >= test.p_value() + 2.0 / 32.0);
}

/// Without its own cluster a fixed effect cannot be estimated, but the other coefficients can. The
/// results are those of the model in which the effects are removed by demeaning.
#[test]
fn fixed_effects_of_clusters_do_no_harm() {
    let case = example();
    let n = case.y.len();
    let dummies = Matrix::from_fn(n, CLUSTERS + 1, |i, j| {
        if j == CLUSTERS {
            case.x[(i, 1)]
        } else {
            f64::from(u8::from(case.labels[i] == j))
        }
    });
    let demean = |v: &[f64]| -> Vec<f64> {
        (0..n)
            .map(|i| {
                let own = (0..n).filter(|&j| case.labels[j] == case.labels[i]);
                v[i] - own.map(|j| v[j]).sum::<f64>() * CLUSTERS as f64 / n as f64
            })
            .collect()
    };
    let x = Matrix::from_columns(n, 1, demean(case.x.column(1))).unwrap();
    let y = demean(&case.y);
    let mut contrast = vec![0.0; CLUSTERS + 1];
    contrast[CLUSTERS] = 1.0;
    // The covariance factors differ, because the second model does not count the effects.
    let factor = ((n - CLUSTERS - 1) as f64 / (n - 1) as f64).sqrt();
    for scores in ALL {
        let run = |x: &Matrix, y: &[f64], contrast: &[f64]| {
            let model = LinearModel::ordinary(x, y).unwrap();
            WildCluster::new(&model, &case.labels, contrast, 0.1, scores)
                .unwrap()
                .test(WildWeights::Rademacher, 32, &Streams::new(1), &unobserved)
                .unwrap()
        };
        let full = run(&dummies, &case.y, &contrast);
        let reduced = run(&x, &y, &[1.0]);
        for (a, b) in full.replicates.iter().zip(&reduced.replicates) {
            assert!((a - b * factor).abs() < 1e-9, "{scores:?}: {a} {b}");
        }
    }
}

#[test]
fn many_clusters_are_simulated() {
    let case = example();
    let model = LinearModel::ordinary(&case.x, &case.y).unwrap();
    let labels: Vec<usize> = (0..30).collect();
    let wild = WildCluster::new(&model, &labels, &[0.0, 1.0], 0.0, ALL[3]).unwrap();
    let run = |seed| {
        wild.test(
            WildWeights::Rademacher,
            999,
            &Streams::new(seed),
            &unobserved,
        )
        .unwrap()
    };
    let test = run(1);
    assert!(!test.enumerated && test.replicates.len() == 999);
    assert_eq!(test, run(1));
    assert_ne!(test.replicates, run(2).replicates);
}

#[test]
fn unusable_input_is_reported() {
    let case = example();
    let model = LinearModel::ordinary(&case.x, &case.y).unwrap();
    let new = |labels: &[usize], contrast: &[f64]| {
        WildCluster::new(&model, labels, contrast, 0.0, ALL[1]).map(|_| ())
    };
    assert_eq!(
        new(&[3; 30], &[0.0, 1.0]),
        Err(ModelError::TooFewClusters { dimension: 0 })
    );
    assert_eq!(
        new(&case.labels, &[0.0, 0.0]),
        Err(ModelError::SingularHypotheses)
    );
    assert!(matches!(
        new(&case.labels, &[1.0]),
        Err(ModelError::Shape(_))
    ));
    assert!(matches!(
        new(&[1, 2], &[0.0, 1.0]),
        Err(ModelError::Shape(_))
    ));

    // Only cluster 2 is treated.
    let treated = Matrix::from_fn(30, 2, |i, j| if j == 0 || i % 5 == 2 { 1.0 } else { 0.0 });
    let one = LinearModel::ordinary(&treated, &case.y).unwrap();
    assert_eq!(
        WildCluster::new(&one, &case.labels, &[0.0, 1.0], 0.0, ALL[1]).map(|_| ()),
        Err(ModelError::DecisiveCluster { label: 2 })
    );

    let wild = WildCluster::new(&model, &case.labels, &[0.0, 1.0], 0.0, ALL[3]).unwrap();
    assert!(
        wild.test(WildWeights::Webb, 0, &Streams::new(1), &unobserved)
            .is_err()
    );
    assert_eq!(
        wild.test(WildWeights::Webb, 99, &Streams::new(1), &|_| false),
        Err(ModelError::Resample(ResampleError::Cancelled))
    );
}
