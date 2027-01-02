use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::cluster::{
    Covariance, Distance, Linkage, dbscan, gmm, hierarchical, kmeans, kmedoids_pam, silhouette,
};

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table};

const MURDER: [f64; 50] = [
    13.2, 10.0, 8.1, 8.8, 9.0, 7.9, 3.3, 5.9, 15.4, 17.4, 5.3, 2.6, 10.4, 7.2, 2.2, 6.0, 9.7, 15.4,
    2.1, 11.3, 4.4, 12.1, 2.7, 16.1, 9.0, 6.0, 4.3, 12.2, 2.1, 7.4, 11.4, 11.1, 13.0, 0.8, 7.3,
    6.6, 4.9, 6.3, 3.4, 14.4, 3.8, 13.2, 12.7, 3.2, 2.2, 8.5, 4.0, 5.7, 2.6, 6.8,
];
const ASSAULT: [f64; 50] = [
    236.0, 263.0, 294.0, 190.0, 276.0, 204.0, 110.0, 238.0, 335.0, 211.0, 46.0, 120.0, 249.0,
    113.0, 56.0, 115.0, 109.0, 249.0, 83.0, 300.0, 149.0, 255.0, 72.0, 259.0, 178.0, 109.0, 102.0,
    252.0, 57.0, 159.0, 285.0, 254.0, 337.0, 45.0, 120.0, 151.0, 159.0, 106.0, 174.0, 279.0, 86.0,
    188.0, 201.0, 120.0, 48.0, 156.0, 145.0, 81.0, 53.0, 161.0,
];
const URBANPOP: [f64; 50] = [
    58.0, 48.0, 80.0, 50.0, 91.0, 78.0, 77.0, 72.0, 80.0, 60.0, 83.0, 54.0, 83.0, 65.0, 57.0, 66.0,
    52.0, 66.0, 51.0, 67.0, 85.0, 74.0, 66.0, 44.0, 70.0, 53.0, 62.0, 81.0, 56.0, 89.0, 70.0, 86.0,
    45.0, 44.0, 75.0, 68.0, 67.0, 72.0, 87.0, 48.0, 45.0, 59.0, 80.0, 80.0, 32.0, 63.0, 73.0, 39.0,
    66.0, 60.0,
];
const RAPE: [f64; 50] = [
    21.2, 44.5, 31.0, 19.5, 40.6, 38.7, 11.1, 15.8, 31.9, 25.8, 20.2, 14.2, 24.0, 21.0, 11.3, 18.0,
    16.3, 22.2, 7.8, 27.8, 16.3, 35.1, 14.9, 17.1, 28.2, 16.4, 16.5, 46.0, 9.5, 18.8, 32.1, 26.1,
    16.1, 7.3, 21.4, 20.0, 29.3, 14.9, 8.3, 22.5, 12.8, 26.9, 25.5, 22.9, 11.2, 20.7, 26.2, 9.3,
    10.8, 15.6,
];

const KMEANS: &str = "general.cluster.kmeans";
const HIER: &str = "general.cluster.hierarchical";
const VARIABLES: [&str; 4] = ["Murder", "Assault", "UrbanPop", "Rape"];

fn usarrests() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("Murder", &MURDER)
            .numeric("Assault", &ASSAULT)
            .numeric("UrbanPop", &URBANPOP)
            .numeric("Rape", &RAPE),
    )
}

fn usarrests_columns() -> Vec<&'static [f64]> {
    vec![&MURDER, &ASSAULT, &URBANPOP, &RAPE]
}

fn variables_request(id: &str, variables: &[&str]) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_role("variables", variables)
}

/// R `kmeans(scale(USArrests), centers = 4, nstart = 25)` with seed 123, as printed
/// by Datanovia: sizes 16, 13, 8, 13 and the centres below (7 printed digits).
#[test]
fn kmeans_usarrests_scaled_printed() {
    let found = kmeans(&usarrests_columns(), 4, true);
    assert_eq!(found.centers.len(), 4);
    let mut sizes = found.sizes.clone();
    sizes.sort_unstable();
    assert_eq!(sizes, [8, 13, 13, 16]);
    assert_close(found.tot_withinss, 56.40317345829282, 1e-9);
    let printed: [[&str; 4]; 4] = [
        ["-0.4894375", "-0.3826001", "0.5758298", "-0.26165379"],
        ["0.6950701", "1.0394414", "0.7226370", "1.27693964"],
        ["1.4118898", "0.8743346", "-0.8145211", "0.01927104"],
        ["-0.9615407", "-1.1066010", "-0.9301069", "-0.96676331"],
    ];
    for row in &printed {
        // Match the printed centre to the nearest computed centre.
        let target: Vec<f64> = row
            .iter()
            .map(|s| s.parse::<f64>().expect("digits"))
            .collect();
        let mut best: Option<(usize, f64)> = None;
        for (j, centre) in found.centers.iter().enumerate() {
            let dist: f64 = centre
                .iter()
                .zip(&target)
                .map(|(a, b)| (a - b) * (a - b))
                .sum();
            if best.is_none_or(|(_, d)| dist < d) {
                best = Some((j, dist));
            }
        }
        let (j, _) = best.expect("a centre");
        for (got, text) in found.centers[j].iter().zip(row.iter()) {
            assert_printed(*got, text);
        }
    }
    // First assignments as printed: Alabama 3, Alaska 2, Arizona 2, Arkansas 3,
    // California 2, Colorado 2 (labels up to permutation).
    let a = &found.assignments;
    assert_eq!(a[0], a[3]);
    assert!(a[1] == a[2] && a[2] == a[4] && a[4] == a[5]);
    assert_ne!(a[0], a[1]);

    let data = usarrests();
    let result = run(
        &data,
        &variables_request(KMEANS, &VARIABLES)
            .with_option("clusters", 4)
            .with_option("standardize", true),
    );
    let summary = table(&result, "summary");
    assert_close(numbers(summary, "tot_withinss")[0], 56.40317345829282, 1e-9);
    assert_close(numbers(summary, "totss")[0], 196.0, 1e-9);
    let centers = table(&result, "centers");
    let mut table_sizes = numbers(centers, "size");
    table_sizes.sort_by(|x, y| x.partial_cmp(y).expect("finite"));
    assert_eq!(table_sizes, [8.0, 13.0, 13.0, 16.0]);
    let murder = numbers(centers, "Murder");
    let biggest = murder.iter().copied().fold(f64::MIN, f64::max);
    assert_printed(biggest, "1.4118898");
    let assignments = table(&result, "assignments");
    assert_eq!(numbers(assignments, "case").len(), 50);
}

/// Two separated triples in one dimension: the optimum is exact.
#[test]
fn kmeans_exact_small() {
    let column: &[f64] = &[0.0, 1.0, 2.0, 10.0, 11.0, 12.0];
    let found = kmeans(&[column], 2, false);
    let mut centres: Vec<f64> = found.centers.iter().map(|c| c[0]).collect();
    centres.sort_by(|x, y| x.partial_cmp(y).expect("finite"));
    assert_close(centres[0], 1.0, 1e-12);
    assert_close(centres[1], 11.0, 1e-12);
    assert_eq!(found.sizes, [3, 3]);
    assert_close(found.tot_withinss, 4.0, 1e-12);
    assert_close(found.totss, 154.0, 1e-12);
    assert!(
        found.assignments[..3]
            .iter()
            .all(|&c| c == found.assignments[0])
    );
    assert!(
        found.assignments[3..]
            .iter()
            .all(|&c| c == found.assignments[3])
    );
    assert_ne!(found.assignments[0], found.assignments[3]);

    // One cluster returns the grand mean and totss as withinss.
    let one = kmeans(&[column], 1, false);
    assert_close(one.centers[0][0], 6.0, 1e-12);
    assert_close(one.tot_withinss, 154.0, 1e-12);
}

/// Standardising inside the method equals standardising the columns first.
#[test]
fn kmeans_standardize_equivalence() {
    let columns = usarrests_columns();
    let standardised: Vec<Vec<f64>> = columns
        .iter()
        .map(|column| {
            let n = column.len() as f64;
            let mean: f64 = column.iter().sum::<f64>() / n;
            let sd =
                (column.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (n - 1.0)).sqrt();
            column.iter().map(|v| (v - mean) / sd).collect()
        })
        .collect();
    let refs: Vec<&[f64]> = standardised.iter().map(Vec::as_slice).collect();
    let inside = kmeans(&columns, 3, true);
    let outside = kmeans(&refs, 3, false);
    assert_eq!(inside.assignments.len(), outside.assignments.len());
    for i in 0..inside.assignments.len() {
        for j in 0..inside.assignments.len() {
            assert_eq!(
                inside.assignments[i] == inside.assignments[j],
                outside.assignments[i] == outside.assignments[j],
                "pair {i},{j}"
            );
        }
    }
}

/// Too many clusters, a constant variable under standardisation, weighted cases.
#[test]
fn kmeans_undefined() {
    let column: &[f64] = &[1.0, 2.0, 3.0];
    assert!(kmeans(&[column], 4, false).centers.is_empty());
    let flat: &[f64] = &[2.0, 2.0, 2.0, 2.0];
    assert!(kmeans(&[column, flat], 2, true).centers.is_empty());
    assert!(!kmeans(&[column, flat], 2, false).centers.is_empty());

    let weighted = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0])
            .numeric("w", &[2.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let found = run(&weighted, &variables_request(KMEANS, &["a", "b"]));
    assert!(numbers(table(&found, "summary"), "tot_withinss")[0].is_nan());
    assert!(numbers(table(&found, "centers"), "a")[0].is_nan());
}

/// The six points of the hand-worked Ward example, under the four linkages.
fn six_points() -> Vec<&'static [f64]> {
    vec![
        &[1.0, 2.0, 1.0, 6.0, 7.0, 7.0],
        &[1.0, 1.0, 3.0, 5.0, 5.0, 7.0],
    ]
}

#[test]
fn ward_six_points() {
    let found = hierarchical(&six_points(), Linkage::Ward, Distance::Euclidean, false, 2);
    let want = [
        (1usize, 2usize, 1.0f64, 2usize),
        (4, 5, 1.0, 2),
        (7, 3, 2.3804761428476167, 3),
        (8, 6, 2.3804761428476167, 3),
        (9, 10, 11.547005383792516, 6),
    ];
    assert_eq!(found.merges.len(), want.len());
    for (got, want) in found.merges.iter().zip(&want) {
        assert_eq!((got.left, got.right, got.size), (want.0, want.1, want.3));
        assert_close(got.height, want.2, 1e-12);
    }
    assert_eq!(found.assignments, [0, 0, 0, 1, 1, 1]);

    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", six_points()[0])
            .numeric("y", six_points()[1]),
    );
    let result = run(&data, &variables_request(HIER, &["x", "y"]));
    let merges = table(&result, "merges");
    assert_close(numbers(merges, "height")[2], 2.3804761428476167, 1e-9);
    assert_close(numbers(merges, "height")[4], 11.547005383792516, 1e-12);
    assert_eq!(numbers(merges, "size"), [2.0, 2.0, 3.0, 3.0, 6.0]);
    let assignments = table(&result, "assignments");
    assert_eq!(
        numbers(assignments, "cluster"),
        [1.0, 1.0, 1.0, 2.0, 2.0, 2.0]
    );
}

#[test]
fn other_linkages_six_points() {
    let cols = six_points();
    let single = hierarchical(&cols, Linkage::Single, Distance::Euclidean, false, 2);
    assert_close(single.merges[2].height, 2.0, 1e-12);
    assert_close(single.merges[4].height, 5.385164807134504, 1e-12);
    let complete = hierarchical(&cols, Linkage::Complete, Distance::Euclidean, false, 2);
    assert_close(complete.merges[2].height, 2.23606797749979, 1e-12);
    assert_close(complete.merges[4].height, 8.48528137423857, 1e-12);
    let average = hierarchical(&cols, Linkage::Average, Distance::Euclidean, false, 2);
    assert_close(average.merges[2].height, 2.118033988749895, 1e-12);
    assert_close(average.merges[4].height, 6.76561766709228, 1e-12);
    for found in [&single, &complete, &average] {
        assert_eq!(found.assignments, [0, 0, 0, 1, 1, 1]);
    }
}

/// Manhattan single linkage on four points on a line.
#[test]
fn manhattan_single_linkage() {
    let column: &[f64] = &[0.0, 2.0, 3.0, 10.0];
    let found = hierarchical(&[column], Linkage::Single, Distance::Manhattan, false, 2);
    let want = [(2usize, 3usize, 1.0f64), (1, 5, 2.0), (6, 4, 7.0)];
    assert_eq!(found.merges.len(), 3);
    for (got, want) in found.merges.iter().zip(&want) {
        assert_eq!((got.left, got.right), (want.0, want.1));
        assert_close(got.height, want.2, 1e-12);
    }
    assert_eq!(found.assignments, [0, 0, 0, 1]);
}

/// Ward on unstandardised USArrests: the first merges (algorithm fixture).
#[test]
fn ward_usarrests_first_merges() {
    let found = hierarchical(
        &usarrests_columns(),
        Linkage::Ward,
        Distance::Euclidean,
        false,
        2,
    );
    assert_eq!(found.merges.len(), 49);
    let want = [
        (15usize, 29usize, 2.2912878474779204),
        (17, 26, 3.834057902536162),
        (14, 16, 3.9293765408777004),
    ];
    for (got, want) in found.merges.iter().zip(&want) {
        assert_eq!((got.left, got.right), (want.0, want.1));
        assert_close(got.height, want.2, 1e-9);
    }
    let last = found.merges.last().expect("merges");
    assert_close(last.height, 700.8786019494305, 1e-9);
    assert_eq!(last.size, 50);
    // Heights never decrease for Ward.
    for pair in found.merges.windows(2) {
        assert!(pair[1].height >= pair[0].height - 1e-9);
    }
}

/// Cutting extremes and invalid requests.
#[test]
fn hierarchical_cuts_and_validation() {
    let cols = six_points();
    let each = hierarchical(&cols, Linkage::Ward, Distance::Euclidean, false, 6);
    assert_eq!(each.assignments, [0, 1, 2, 3, 4, 5]);
    let one = hierarchical(&cols, Linkage::Ward, Distance::Euclidean, false, 1);
    assert_eq!(one.assignments, [0, 0, 0, 0, 0, 0]);
    let too_many = hierarchical(&cols, Linkage::Ward, Distance::Euclidean, false, 7);
    assert!(too_many.assignments.is_empty());
    assert_eq!(too_many.merges.len(), 5);

    let data = usarrests();
    let ward_manhattan = variables_request(HIER, &VARIABLES)
        .with_option("linkage", "ward")
        .with_option("distance", "manhattan");
    assert!(!issues(&data, &ward_manhattan).is_empty());
    let zero_clusters = variables_request(HIER, &VARIABLES).with_option("clusters", 0);
    assert!(!issues(&data, &zero_clusters).is_empty());
    let zero_kmeans = variables_request(KMEANS, &VARIABLES).with_option("clusters", 0);
    assert!(!issues(&data, &zero_kmeans).is_empty());
    assert!(!issues(&data, &variables_request(KMEANS, &[])).is_empty());
    assert!(!issues(&data, &variables_request(KMEANS, &["Murder", "Murder"])).is_empty());
}

/// One case has no merges; weighted cases are undefined.
#[test]
fn hierarchical_undefined() {
    let one: &[f64] = &[3.0];
    assert!(
        hierarchical(&[one], Linkage::Ward, Distance::Euclidean, false, 1)
            .merges
            .is_empty()
    );

    let weighted = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0])
            .numeric("w", &[2.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let found = run(&weighted, &variables_request(HIER, &["a", "b"]));
    assert!(numbers(table(&found, "merges"), "height")[0].is_nan());
}

/// All three profiles agree (linkage and distance defaults included) for both.
#[test]
fn profiles_agree() {
    let data = usarrests();
    for id in [KMEANS, HIER] {
        let neutral = run(&data, &variables_request(id, &VARIABLES));
        for profile in [Profile::Spss, Profile::Stata] {
            let other = run(
                &data,
                &variables_request(id, &VARIABLES).with_profile(profile),
            );
            let key = if id == KMEANS {
                "tot_withinss"
            } else {
                "height"
            };
            let table_id = if id == KMEANS { "summary" } else { "merges" };
            let a = numbers(table(&neutral, table_id), key);
            let b = numbers(table(&other, table_id), key);
            assert_eq!(a.len(), b.len());
            for (x, y) in a.iter().zip(&b) {
                assert_close(*y, *x, 1e-12);
            }
        }
    }
}

fn small_columns() -> impl Strategy<Value = Vec<Vec<f64>>> {
    prop::collection::vec((-9_i64..=9, -9_i64..=9, -9_i64..=9, -9_i64..=9), 6..16).prop_map(
        |rows| {
            let mut cols: Vec<Vec<f64>> = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];
            for (a, b, c, d) in rows {
                cols[0].push(a as f64);
                cols[1].push(b as f64);
                cols[2].push(c as f64);
                cols[3].push(d as f64);
            }
            cols
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..ProptestConfig::default() })]

    /// K-means partitions cover every case, centres are the cluster means, and the
    /// within sum of squares never exceeds the total.
    #[test]
    fn kmeans_partition_properties(cols in small_columns()) {
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let found = kmeans(&refs, 3, false);
        if !found.centers.is_empty() {
            prop_assert_eq!(found.assignments.len(), cols[0].len());
            prop_assert_eq!(found.sizes.iter().sum::<usize>(), cols[0].len());
            prop_assert!(found.assignments.iter().all(|&c| c < 3));
            prop_assert!(found.tot_withinss <= found.totss + 1e-9);
            prop_assert!((found.withinss.iter().sum::<f64>() - found.tot_withinss).abs() <= 1e-9);
            for (j, centre) in found.centers.iter().enumerate() {
                let mut members: Vec<usize> = Vec::new();
                for (i, &c) in found.assignments.iter().enumerate() {
                    if c == j {
                        members.push(i);
                    }
                }
                if !members.is_empty() {
                    for (v, col) in cols.iter().enumerate() {
                        let mean: f64 =
                            members.iter().map(|&i| col[i]).sum::<f64>() / members.len() as f64;
                        prop_assert!((centre[v] - mean).abs() <= 1e-9);
                    }
                }
            }
        }
    }

    /// Ward and average heights are nondecreasing and sizes end at n.
    #[test]
    fn hierarchical_monotone_heights(cols in small_columns()) {
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        for linkage in [Linkage::Ward, Linkage::Average, Linkage::Single, Linkage::Complete] {
            let found = hierarchical(&refs, linkage, Distance::Euclidean, false, 2);
            if found.merges.is_empty() {
                continue;
            }
            prop_assert_eq!(found.merges.len() + 1, cols[0].len());
            prop_assert_eq!(found.merges.last().expect("merge").size, cols[0].len());
            for pair in found.merges.windows(2) {
                prop_assert!(pair[1].height >= pair[0].height - 1e-9);
            }
            prop_assert_eq!(found.assignments.len(), cols[0].len());
        }
    }
}

const GMM: &str = "general.cluster.gmm";
const DBSCAN: &str = "general.cluster.dbscan";
const PAM: &str = "general.cluster.kmedoids_pam";
const SILHOUETTE: &str = "general.cluster.silhouette_validation";

const SQUARES_X: [f64; 8] = [0.0, 1.0, 0.0, 1.0, 10.0, 11.0, 10.0, 11.0];
const SQUARES_Y: [f64; 8] = [0.0, 0.0, 1.0, 1.0, 10.0, 10.0, 11.0, 11.0];
const SIX_X: [f64; 6] = [1.0, 2.0, 1.0, 6.0, 7.0, 7.0];
const SIX_Y: [f64; 6] = [1.0, 1.0, 3.0, 5.0, 5.0, 7.0];
const DBSCAN_X: [f64; 7] = [1.0, 2.0, 1.0, 6.0, 7.0, 7.0, 20.0];
const DBSCAN_Y: [f64; 7] = [1.0, 1.0, 3.0, 5.0, 5.0, 7.0, 20.0];
const LINE: [f64; 6] = [1.0, 2.0, 3.0, 10.0, 11.0, 12.0];
const PAIR_X: [f64; 4] = [0.0, 0.0, 10.0, 10.0];
const PAIR_Y: [f64; 4] = [0.0, 2.0, 0.0, 2.0];

/// Two separated four-point squares: the EM solution is exact, with the
/// ridge-regularised log-likelihood and information criteria of the
/// specification (docs/literature/cluster.md).
#[test]
fn gmm_squares_exact() {
    let columns: Vec<&[f64]> = vec![&SQUARES_X, &SQUARES_Y];
    for (kind, bic) in [
        (Covariance::Full, 57.18953513207659),
        (Covariance::Diagonal, 53.03065204871692),
        (Covariance::Spherical, 48.87176896535725),
    ] {
        let found = gmm(&columns, 2, false, kind);
        assert_eq!(found.means.len(), 2);
        assert!(found.converged);
        assert_close(found.log_likelihood, -17.1578390867992, 1e-9);
        assert_close(found.bic, bic, 1e-9);
        let params = if kind == Covariance::Full {
            11.0
        } else if kind == Covariance::Diagonal {
            9.0
        } else {
            7.0
        };
        assert_close(found.aic, -2.0 * found.log_likelihood + 2.0 * params, 1e-12);
        let mut means = found.means.clone();
        means.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_close(means[0][0], 0.5, 1e-9);
        assert_close(means[0][1], 0.5, 1e-9);
        assert_close(means[1][0], 10.5, 1e-9);
        assert_close(means[1][1], 10.5, 1e-9);
        assert_close(found.weights[0], 0.5, 1e-12);
        assert_close(found.weights[1], 0.5, 1e-12);
        let a = &found.assignments;
        assert!(a[0] == a[1] && a[1] == a[2] && a[2] == a[3]);
        assert!(a[4] == a[5] && a[5] == a[6] && a[6] == a[7] && a[7] != a[0]);
        assert!(found.probabilities.iter().all(|&p| p > 0.999999));
    }
}

#[test]
fn gmm_single_and_undefined() {
    let columns: Vec<&[f64]> = vec![&SQUARES_X, &SQUARES_Y];
    let one = gmm(&columns, 1, false, Covariance::Full);
    assert_eq!(one.weights, vec![1.0]);
    assert_close(one.means[0][0], 5.5, 1e-12);
    assert_close(one.means[0][1], 5.5, 1e-12);
    assert!(one.assignments.iter().all(|&c| c == 0));
    assert!(gmm(&columns, 0, false, Covariance::Full).means.is_empty());
    assert!(gmm(&columns, 9, false, Covariance::Full).means.is_empty());
    let flat = [1.0, 1.0, 1.0, 1.0];
    let small_y = [0.0, 0.0, 1.0, 1.0];
    let constant: Vec<&[f64]> = vec![&flat, &small_y];
    assert!(gmm(&constant, 2, true, Covariance::Full)
        .means
        .is_empty());
}

#[test]
fn gmm_method_tables() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &SQUARES_X)
            .numeric("y", &SQUARES_Y),
    );
    let found = run(&data, &variables_request(GMM, &["x", "y"]));
    assert_close(
        numbers(table(&found, "summary"), "log_likelihood")[0],
        -17.1578390867992,
        1e-9,
    );
    assert_eq!(
        numbers(table(&found, "components"), "size"),
        vec![4.0, 4.0]
    );
    let clusters = numbers(table(&found, "assignments"), "cluster");
    assert!(clusters[0] == clusters[3] && clusters[4] == clusters[7]);
    assert_ne!(clusters[0], clusters[4]);
}

/// scikit-learn DBSCAN on the same fixture: clusters {1,2,3} and {4,5,6},
/// case 7 noise (docs/literature/cluster.md).
#[test]
fn dbscan_fixture() {
    let columns: Vec<&[f64]> = vec![&DBSCAN_X, &DBSCAN_Y];
    let found = dbscan(&columns, 2.6, 2, false);
    assert_eq!(found.assignments, vec![0, 0, 0, 1, 1, 1, -1]);
    assert_eq!(found.clusters, 2);
    assert_eq!(found.noise, 1);
    assert_eq!(found.core_count, 6);
    assert_eq!(
        found.core,
        vec![true, true, true, true, true, true, false]
    );
    let sparse = dbscan(&columns, 2.6, 5, false);
    assert_eq!(sparse.clusters, 0);
    assert!(sparse.assignments.iter().all(|&label| label == -1));
    assert!(dbscan(&columns, 0.0, 2, false).assignments.is_empty());
    assert!(dbscan(&columns, 2.6, 0, false).assignments.is_empty());
}

#[test]
fn dbscan_method_tables() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &DBSCAN_X)
            .numeric("y", &DBSCAN_Y),
    );
    let request = variables_request(DBSCAN, &["x", "y"])
        .with_option("epsilon", 2.6)
        .with_option("min_points", 2);
    let found = run(&data, &request);
    assert_eq!(
        numbers(table(&found, "assignments"), "cluster"),
        vec![1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 0.0]
    );
    assert_eq!(numbers(table(&found, "summary"), "noise"), vec![1.0]);
    assert_eq!(numbers(table(&found, "summary"), "clusters"), vec![2.0]);
    let bad = variables_request(DBSCAN, &["x", "y"]).with_option("epsilon", 0.0);
    assert!(!issues(&data, &bad).is_empty());
}

#[test]
fn pam_fixtures() {
    let line: Vec<&[f64]> = vec![&LINE];
    let found = kmedoids_pam(&line, 2, Distance::Euclidean, false);
    assert_eq!(found.medoids, vec![1, 4]);
    assert_eq!(found.sizes, vec![3, 3]);
    assert_close(found.total, 4.0, 1e-12);
    assert_eq!(found.swaps, 1);
    assert_eq!(found.assignments, vec![0, 0, 0, 1, 1, 1]);
    let one = kmedoids_pam(&line, 1, Distance::Euclidean, false);
    assert_eq!(one.medoids, vec![2]);
    assert_close(one.total, 27.0, 1e-12);
    assert_eq!(one.swaps, 0);
    let manhattan_found = kmedoids_pam(&line, 2, Distance::Manhattan, false);
    assert_eq!(manhattan_found.medoids, vec![1, 4]);
    assert_close(manhattan_found.total, 4.0, 1e-12);
    assert!(kmedoids_pam(&line, 0, Distance::Euclidean, false)
        .medoids
        .is_empty());
    assert!(kmedoids_pam(&line, 7, Distance::Euclidean, false)
        .medoids
        .is_empty());
    let six: Vec<&[f64]> = vec![&SIX_X, &SIX_Y];
    let six_found = kmedoids_pam(&six, 2, Distance::Euclidean, false);
    assert_eq!(six_found.medoids, vec![0, 4]);
    assert_close(six_found.total, 6.0, 1e-12);
    assert_eq!(six_found.swaps, 1);
    assert_eq!(six_found.assignments, vec![0, 0, 0, 1, 1, 1]);
}

#[test]
fn pam_method_tables() {
    let data = dataset(DatasetBuilder::new().numeric("x", &LINE));
    let found = run(&data, &variables_request(PAM, &["x"]));
    assert_eq!(numbers(table(&found, "medoids"), "case"), vec![2.0, 5.0]);
    assert_close(
        numbers(table(&found, "summary"), "total")[0],
        4.0,
        1e-12,
    );
    assert_eq!(
        numbers(table(&found, "assignments"), "cluster"),
        vec![1.0, 1.0, 1.0, 2.0, 2.0, 2.0]
    );
}

/// The two symmetric pairs: every silhouette is (3 + sqrt(26)) / (5 + sqrt(26)).
#[test]
fn silhouette_fixtures() {
    let columns: Vec<&[f64]> = vec![&PAIR_X, &PAIR_Y];
    let expected = 0.8019609728144304;
    let found = silhouette(&columns, &[0, 0, 1, 1], Distance::Euclidean, false);
    assert_eq!(found.sizes, vec![2, 2]);
    for value in &found.values {
        assert_close(*value, expected, 1e-12);
    }
    assert_close(found.overall, expected, 1e-12);
    let manhattan_found = silhouette(&columns, &[0, 0, 1, 1], Distance::Manhattan, false);
    for value in &manhattan_found.values {
        assert_close(*value, 0.8181818181818182, 1e-12);
    }
    let single_x = [0.0, 0.0, 10.0];
    let single_y = [0.0, 2.0, 0.0];
    let single_columns: Vec<&[f64]> = vec![&single_x, &single_y];
    let singletons = silhouette(&single_columns, &[0, 0, 1], Distance::Euclidean, false);
    assert_close(singletons.values[2], 0.0, 1e-12);
    assert!(silhouette(&columns, &[0, 0, 0, 0], Distance::Euclidean, false)
        .values
        .is_empty());
    assert!(silhouette(&columns, &[0, 0, 1], Distance::Euclidean, false)
        .values
        .is_empty());
}

#[test]
fn silhouette_method_tables() {
    let groups = [0.0, 0.0, 1.0, 1.0];
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &PAIR_X)
            .numeric("y", &PAIR_Y)
            .numeric("g", &groups),
    );
    let request = variables_request(SILHOUETTE, &["x", "y"]).with_role("partition", &["g"]);
    let found = run(&data, &request);
    assert_close(
        numbers(table(&found, "summary"), "overall")[0],
        0.8019609728144304,
        1e-12,
    );
    assert_eq!(numbers(table(&found, "clusters"), "size"), vec![2.0, 2.0]);
    for value in numbers(table(&found, "assignments"), "silhouette") {
        assert_close(value, 0.8019609728144304, 1e-12);
    }
    let same = variables_request(SILHOUETTE, &["x", "y"]).with_role("partition", &["x"]);
    assert!(!issues(&data, &same).is_empty());
}
