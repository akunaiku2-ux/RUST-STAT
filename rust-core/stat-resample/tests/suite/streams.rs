use std::sync::atomic::{AtomicUsize, Ordering};

use stat_math::random::RandomBits;
use stat_math::summation;
use stat_resample::{
    ResampleError, Scheme, Streams, WildWeights, block_length, replicate, unobserved,
};

/// RFC 8439, appendix A.1, test vector 1: key, nonce and counter are zero.
#[test]
fn the_generator_is_chacha20() {
    let mut stream = Streams::new(0).stream(0);
    assert_eq!(stream.next_u64(), 0x903d_f1a0_ade0_b876);
    assert_eq!(stream.next_u64(), 0x28bd_8653_e56a_5d40);
}

#[test]
fn seeds_steps_and_replicates_have_different_streams() {
    let first = |streams: Streams, replicate| streams.stream(replicate).next_u64();
    let mut values = vec![
        first(Streams::new(1), 0),
        first(Streams::new(2), 0),
        first(Streams::new(1), 1),
        first(Streams::new(1).for_step(1), 0),
        first(Streams::new(1).for_step(2), 0),
    ];
    values.sort_unstable();
    values.dedup();
    assert_eq!(values.len(), 5);
}

#[test]
fn results_do_not_depend_on_the_number_of_threads() {
    let run = |threads| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        pool.install(|| {
            replicate(500, &Streams::new(9), &unobserved, |i, random| {
                random.normal() + i as f64
            })
            .unwrap()
        })
    };
    assert_eq!(run(1), run(7));
}

#[test]
fn a_computation_can_be_observed_and_stopped() {
    let largest = AtomicUsize::new(0);
    let observe = |finished: usize| {
        largest.fetch_max(finished, Ordering::Relaxed);
        true
    };
    replicate(50, &Streams::new(1), &observe, |_, _| ()).unwrap();
    assert_eq!(largest.load(Ordering::Relaxed), 50);

    let computed = AtomicUsize::new(0);
    let result = replicate(
        100_000,
        &Streams::new(1),
        &|finished| finished < 10,
        |_, _| {
            computed.fetch_add(1, Ordering::Relaxed);
        },
    );
    assert_eq!(result, Err(ResampleError::Cancelled));
    assert!(computed.load(Ordering::Relaxed) < 1000);
}

/// Largest deviation of an average over so many draws, in standard errors. The seeds are fixed.
const LIMIT: f64 = 4.5;

#[test]
fn integers_and_orders_are_uniform() {
    let mut random = Streams::new(5).stream(0);
    let mut counts = [0.0_f64; 6];
    let mut orders = [0.0_f64; 27];
    for _ in 0..60_000 {
        counts[random.below(6) as usize] += 1.0;
        let mut order = [0_usize, 1, 2];
        random.shuffle(&mut order);
        orders[order[0] * 9 + order[1] * 3 + order[2]] += 1.0;
    }
    let deviation = LIMIT * (60_000.0_f64 * 5.0 / 36.0).sqrt();
    assert!(
        counts.iter().all(|c| (c - 10_000.0).abs() < deviation),
        "{counts:?}"
    );
    let seen: Vec<f64> = orders.into_iter().filter(|&c| c > 0.0).collect();
    assert_eq!(seen.len(), 6);
    assert!(
        seen.iter().all(|c| (c - 10_000.0).abs() < deviation),
        "{seen:?}"
    );
}

#[test]
fn wild_weights_have_mean_zero_and_variance_one() {
    let count = 200_000;
    for (weights, third, fourth) in [
        (WildWeights::Rademacher, 0.0, 1.0),
        (WildWeights::Mammen, 1.0, 2.0),
        // (1/4 + 1 + 9/4) / 3
        (WildWeights::Webb, 0.0, 7.0 / 6.0),
        (WildWeights::Normal, 0.0, 3.0),
    ] {
        let mut random = Streams::new(3).stream(0);
        let values: Vec<f64> = (0..count).map(|_| weights.draw(&mut random)).collect();
        for (power, expected) in [(1, 0.0), (2, 1.0), (3, third), (4, fourth)] {
            let powers: Vec<f64> = values.iter().map(|v| v.powi(power)).collect();
            let mean = summation::sum(&powers) / f64::from(count);
            let squares: Vec<f64> = powers.iter().map(|p| (p - mean).powi(2)).collect();
            let error = (summation::sum(&squares) / f64::from(count) / f64::from(count)).sqrt();
            assert!(
                (mean - expected).abs() <= LIMIT * error + 1e-12,
                "{weights:?}, moment {power}: {mean}"
            );
        }
    }
}

#[test]
fn rademacher_patterns_are_all_different() {
    assert_eq!(WildWeights::Rademacher.patterns(3), Some(8));
    assert_eq!(WildWeights::Webb.patterns(3), None);
    let mut patterns: Vec<Vec<i32>> = (0..8)
        .map(|p| {
            (0..3)
                .map(|g| WildWeights::pattern_weight(p, g) as i32)
                .collect()
        })
        .collect();
    assert_eq!(patterns[0], [1, 1, 1]);
    patterns.sort();
    patterns.dedup();
    assert_eq!(patterns.len(), 8);
}

#[test]
fn blocks_are_runs_of_the_series() {
    let mut random = Streams::new(11).stream(0);
    for _ in 0..200 {
        let moving = Scheme::MovingBlocks { n: 10, length: 4 }.draw(&mut random);
        assert_eq!(moving.len(), 10);
        for block in moving.chunks(4) {
            assert!(block.windows(2).all(|pair| pair[1] == pair[0] + 1));
        }
        let circular = Scheme::CircularBlocks { n: 10, length: 4 }.draw(&mut random);
        for block in circular.chunks(4) {
            assert!(block.windows(2).all(|pair| pair[1] == (pair[0] + 1) % 10));
        }
    }
}

#[test]
fn stationary_blocks_have_the_requested_mean_length() {
    let n = 200_000;
    let scheme = Scheme::StationaryBlocks {
        n,
        mean_length: 8.0,
    };
    let rows = scheme.draw(&mut Streams::new(2).stream(0));
    let breaks = rows
        .windows(2)
        .filter(|pair| pair[1] != (pair[0] + 1) % n)
        .count() as f64;
    // Binomial with probability 1/8.
    let (mean, deviation) = (n as f64 / 8.0, (n as f64 * 7.0 / 64.0).sqrt());
    assert!((breaks - mean).abs() < LIMIT * deviation, "{breaks}");
}

#[test]
fn block_lengths_of_long_series_approach_the_theory() {
    let n = 100_000;
    let mut random = Streams::new(8).stream(0);
    let mut last = 0.0;
    let series: Vec<f64> = (0..n)
        .map(|_| {
            last = 0.7 * last + random.normal();
            last
        })
        .collect();
    let length = block_length(&series).unwrap();
    // (2 rho / (1 - rho^2))^(2/3) n^(1/3)
    let ratio: f64 = 1.4 / 0.51;
    let expected = libm::cbrt(ratio * ratio * n as f64);
    assert!(
        (length.stationary / expected - 1.0).abs() < 0.15,
        "{length:?}, {expected}"
    );
    assert!((length.circular / length.stationary - libm::cbrt(1.5)).abs() < 1e-12);
}

#[test]
fn unusable_input_is_reported() {
    assert!(Scheme::Independent { n: 0 }.check().is_err());
    assert!(Scheme::MovingBlocks { n: 5, length: 6 }.check().is_err());
    assert!(
        Scheme::StationaryBlocks {
            n: 5,
            mean_length: 0.5
        }
        .check()
        .is_err()
    );
    assert!(Scheme::Clustered(vec![vec![0], vec![]]).check().is_err());
    assert!(
        Scheme::Stratified(vec![vec![0], vec![1, 2]])
            .check()
            .is_ok()
    );
    assert!(block_length(&[1.0; 5]).is_err());
    assert!(matches!(
        block_length(&[3.7; 50]),
        Err(ResampleError::Degenerate(_))
    ));
}
