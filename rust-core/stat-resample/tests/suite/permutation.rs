use stat_resample::{
    Arrangements, PermutationTest, ResampleError, Streams, Tail, permutation_test, unobserved,
};

fn test(
    labels: &[usize],
    strata: Option<&[usize]>,
    draws: usize,
    tail: Tail,
    statistic: impl Fn(&[usize]) -> f64 + Sync,
) -> PermutationTest {
    let arrangements = Arrangements::new(labels, strata).unwrap();
    permutation_test(
        &arrangements,
        statistic,
        draws,
        tail,
        &Streams::new(4),
        &unobserved,
    )
    .unwrap()
}

/// Fisher's lady tasting tea: eight cups, four with milk first.
#[test]
fn lady_tasting_tea() {
    let truth = [1, 1, 1, 1, 0, 0, 0, 0];
    let correct = |labels: &[usize]| {
        labels
            .iter()
            .zip(truth)
            .filter(|(a, b)| **a == 1 && *b == 1)
            .count() as f64
    };
    let all = test(&truth, None, 70, Tail::Upper, correct);
    assert_eq!(
        (all.p_value, all.arrangements, all.exact),
        (1.0 / 70.0, 70, true)
    );
    let three = test(&[1, 1, 1, 0, 1, 0, 0, 0], None, 70, Tail::Upper, correct);
    assert_eq!(three.p_value, 17.0 / 70.0);
    let two_sided = test(&[1, 1, 1, 0, 1, 0, 0, 0], None, 70, Tail::TwoSided, correct);
    assert_eq!(two_sided.p_value, 34.0 / 70.0);
}

#[test]
fn a_simulation_approaches_the_exact_p_value() {
    let x = [0.3, 1.9, 0.8, 2.4, 1.1, 3.0, 2.2, 0.5, 2.7, 1.6];
    let labels = [0, 0, 0, 1, 0, 1, 1, 0, 1, 1];
    let sum = |labels: &[usize]| {
        x.iter()
            .zip(labels)
            .map(|(x, g)| x * *g as f64)
            .sum::<f64>()
    };
    let exact = test(&labels, None, 252, Tail::Upper, sum);
    let draws = 200;
    let simulated = test(&labels, None, draws, Tail::Upper, sum);
    assert!(exact.exact && !simulated.exact);
    let p = exact.p_value;
    let error = (p * (1.0 - p) / draws as f64).sqrt();
    assert!((simulated.p_value - p).abs() < 4.5 * error + 1.0 / draws as f64);
    // The observed arrangement keeps the p-value above zero.
    assert!(simulated.p_value >= 1.0 / 201.0);
}

/// 0.1 + 0.2 + 0.3 depends on the order of summation, but the arrangements are ties.
#[test]
fn rounding_errors_do_not_split_ties() {
    let x = [0.1, 0.2, 0.3, 0.3, 0.2, 0.1];
    let sum = |labels: &[usize]| {
        x.iter()
            .zip(labels)
            .map(|(x, g)| x * *g as f64)
            .sum::<f64>()
    };
    let result = test(&[1, 1, 1, 0, 0, 0], None, 20, Tail::Upper, sum);
    // The same sums with integers.
    let whole = [1, 2, 3, 3, 2, 1];
    let count = (0_u32..64)
        .filter(|s| s.count_ones() == 3)
        .filter(|s| {
            (0..6)
                .filter(|i| s >> i & 1 == 1)
                .map(|i| whole[i])
                .sum::<i32>()
                >= 6
        })
        .count();
    assert_eq!(result.p_value, count as f64 / 20.0);
}

#[test]
fn strata_restrict_the_arrangements() {
    let labels = [0, 1, 0, 1, 1];
    let strata = [7, 7, 9, 9, 9];
    let arrangements = Arrangements::new(&labels, Some(&strata)).unwrap();
    assert_eq!(arrangements.count(), Some(6));
    let mut all: Vec<Vec<usize>> = (0..6).map(|i| arrangements.arrangement(i)).collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), 6);
    let mut random = Streams::new(1).stream(0);
    for _ in 0..50 {
        assert!(all.contains(&arrangements.draw(&mut random)));
    }
}

#[test]
fn undefined_statistics_never_lower_the_p_value() {
    let statistic = |labels: &[usize]| if labels[0] == 1 { f64::NAN } else { 0.0 };
    let result = test(&[0, 0, 1, 1], None, 6, Tail::Upper, statistic);
    assert_eq!((result.undefined, result.p_value), (3, 1.0));
}

#[test]
fn large_numbers_of_arrangements_do_not_overflow() {
    let labels: Vec<usize> = (0..60).collect();
    assert_eq!(Arrangements::new(&labels, None).unwrap().count(), None);
    let labels: Vec<usize> = (0..20).collect();
    let arrangements = Arrangements::new(&labels, None).unwrap();
    // 20!
    assert_eq!(arrangements.count(), Some(2_432_902_008_176_640_000));
    let last = arrangements.arrangement(2_432_902_008_176_639_999);
    assert_eq!(last, (0..20).rev().collect::<Vec<usize>>());
}

#[test]
fn unusable_input_is_reported() {
    assert!(Arrangements::new(&[], None).is_err());
    assert!(Arrangements::new(&[0, 1], Some(&[0])).is_err());
    let arrangements = Arrangements::new(&[0, 1], None).unwrap();
    let run = |draws, value: f64, observe: &(dyn Fn(usize) -> bool + Sync)| {
        permutation_test(
            &arrangements,
            |_| value,
            draws,
            Tail::Upper,
            &Streams::new(1),
            observe,
        )
    };
    assert!(run(0, 1.0, &unobserved).is_err());
    assert!(matches!(
        run(9, f64::NAN, &unobserved),
        Err(ResampleError::Degenerate(_))
    ));
    assert_eq!(run(9, 1.0, &|_| false), Err(ResampleError::Cancelled));
}
