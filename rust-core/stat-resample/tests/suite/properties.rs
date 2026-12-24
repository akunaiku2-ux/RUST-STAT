use proptest::prelude::*;
use stat_resample::{
    Arrangements, Bootstrap, Interval, Jackknife, Scheme, Streams, acceleration, block_length,
};

fn close(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= 1e-10 * scale
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]

    #[test]
    fn arrangements_are_numbered_completely(labels in prop::collection::vec(0_usize..3, 1..8)) {
        let arrangements = Arrangements::new(&labels, None).unwrap();
        let count = arrangements.count().unwrap();
        let mut sorted = labels.clone();
        sorted.sort_unstable();
        let mut all = Vec::new();
        for number in 0..count {
            let arrangement = arrangements.arrangement(number);
            let mut values = arrangement.clone();
            values.sort_unstable();
            prop_assert_eq!(&values, &sorted);
            all.push(arrangement);
        }
        // In lexicographic order and all different.
        prop_assert!(all.windows(2).all(|pair| pair[0] < pair[1]));
        prop_assert!(all.contains(&labels));
    }

    #[test]
    fn samples_have_the_right_rows(n in 1_usize..40, share in 0.0..1.0_f64, seed in any::<u64>()) {
        let length = 1 + (share * (n - 1) as f64) as usize;
        let odd = (0..n).filter(|i| i % 2 == 1).collect::<Vec<_>>();
        let even = (0..n).filter(|i| i % 2 == 0).collect::<Vec<_>>();
        let mut groups = vec![even.clone()];
        if !odd.is_empty() {
            groups.push(odd);
        }
        let mut random = Streams::new(seed).stream(0);
        for scheme in [
            Scheme::Independent { n },
            Scheme::Stratified(groups.clone()),
            Scheme::MovingBlocks { n, length },
            Scheme::CircularBlocks { n, length },
            Scheme::StationaryBlocks { n, mean_length: length as f64 },
        ] {
            prop_assert!(scheme.check().is_ok());
            let rows = scheme.draw(&mut random);
            prop_assert_eq!(rows.len(), n);
            prop_assert!(rows.iter().all(|&row| row < n));
            if matches!(scheme, Scheme::Stratified(_)) {
                prop_assert_eq!(rows.iter().filter(|&row| row % 2 == 0).count(), even.len());
            }
        }
        let rows = Scheme::Clustered(groups.clone()).draw(&mut random);
        let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
        prop_assert!(rows.len() >= groups.len() * sizes.iter().min().unwrap());
    }

    /// Intervals follow a change of location and scale.
    #[test]
    fn intervals_are_equivariant(
        values in prop::collection::vec(-10.0..10.0_f64, 30..80),
        shift in -100.0..100.0_f64,
        scale in 0.01..100.0_f64,
    ) {
        let estimate = values[0];
        let moved = values.iter().map(|v| shift + scale * v).collect();
        let first = Bootstrap::new(estimate, values).unwrap();
        let second = Bootstrap::new(shift + scale * estimate, moved).unwrap();
        for kind in [
            Interval::Normal { bias_corrected: true },
            Interval::Basic,
            Interval::Percentile,
            Interval::Bca { acceleration: 0.02 },
        ] {
            let (Ok(a), Ok(b)) = (first.interval(kind, 0.9), second.interval(kind, 0.9)) else {
                prop_assert_eq!(first.interval(kind, 0.9).is_err(), second.interval(kind, 0.9).is_err());
                continue;
            };
            prop_assert!(a.lower <= a.upper);
            let size = shift.abs() + 100.0 * scale;
            prop_assert!(close(shift + scale * a.lower, b.lower, size));
            prop_assert!(close(shift + scale * a.upper, b.upper, size));
        }
    }

    #[test]
    fn acceleration_ignores_location_and_scale(
        values in prop::collection::vec(-10.0..10.0_f64, 3..30),
        scale in 1e-3..1e3_f64,
    ) {
        let a = acceleration(&[&values]).unwrap();
        let moved: Vec<f64> = values.iter().map(|v| 5.0 * scale + scale * v).collect();
        let mirrored: Vec<f64> = values.iter().map(|v| -v).collect();
        prop_assert!((a - acceleration(&[&moved]).unwrap()).abs() < 1e-6);
        prop_assert!((a + acceleration(&[&mirrored]).unwrap()).abs() < 1e-12);
        // |sum u^3| <= (sum u^2)^(3/2)
        prop_assert!(a.abs() <= 1.0 / 6.0 + 1e-12);
        prop_assert!(Jackknife::new(0.0, values).unwrap().standard_error() >= 0.0);
    }

    #[test]
    fn block_lengths_are_possible(
        series in prop::collection::vec(-5.0..5.0_f64, 8..120),
        scale in 1e-3..1e3_f64,
    ) {
        let n = series.len() as f64;
        let length = block_length(&series).unwrap();
        for b in [length.stationary, length.circular] {
            prop_assert!(b >= 1.0 && b <= (n / 3.0).ceil());
        }
        // A power of two changes no digits.
        let factor = libm::exp2(libm::log2(scale).round());
        let scaled: Vec<f64> = series.iter().map(|x| x * factor).collect();
        prop_assert_eq!(length, block_length(&scaled).unwrap());
    }
}
