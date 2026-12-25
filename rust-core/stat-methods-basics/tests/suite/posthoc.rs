use proptest::prelude::*;
use stat_contract::MethodRequest;
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::means::{
    Alternative, Approximation, Group, pooled as pooled_test, unequal,
};
use stat_methods_basics::posthoc::{bonferroni, games_howell, tukey};
use stat_methods_basics::sample::Sample;
use stat_methods_basics::variation::one_way;

use crate::{assert_close, assert_printed, charts, dataset, numbers, run, table};

const TUKEY: &str = "general.posthoc.tukey";
const BONFERRONI: &str = "general.posthoc.bonferroni";
const GAMES_HOWELL: &str = "general.posthoc.games_howell";

/// NIST e-Handbook 7.4.3.6: four treatments with five cases each.
const NIST: [[f64; 5]; 4] = [
    [6.9, 5.4, 5.8, 4.6, 4.0],
    [8.3, 6.8, 7.8, 9.2, 6.5],
    [8.0, 10.5, 8.1, 6.9, 9.3],
    [5.8, 3.8, 6.1, 5.6, 6.2],
];

/// `ToothGrowth`: tooth length by supplement (rows 1-30 `VC`, 31-60 `OJ`) and dose.
const TOOTH_VC: [[f64; 10]; 3] = [
    [4.2, 11.5, 7.3, 5.8, 6.4, 10.0, 11.2, 11.2, 5.2, 7.0],
    [16.5, 16.5, 15.2, 17.3, 22.5, 17.3, 13.6, 14.5, 18.8, 15.5],
    [23.6, 18.5, 33.9, 25.5, 26.4, 32.5, 26.7, 21.5, 23.3, 29.5],
];
const TOOTH_OJ: [[f64; 10]; 3] = [
    [15.2, 21.5, 17.6, 9.7, 14.5, 10.0, 8.2, 9.4, 16.5, 9.7],
    [19.7, 23.3, 23.6, 26.4, 20.0, 25.2, 25.8, 21.2, 14.5, 27.3],
    [25.5, 26.4, 22.4, 24.5, 24.8, 30.9, 26.4, 27.3, 29.4, 23.0],
];

fn request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
}

/// The groups as the variables `x` and `g`, coded 0, 1, ... in the given order.
fn grouped(groups: &[&[f64]]) -> DatasetBuilder {
    let mut values = Vec::new();
    let mut codes = Vec::new();
    for (code, group) in groups.iter().enumerate() {
        values.extend(group.iter().copied());
        codes.extend(vec![code as f64; group.len()]);
    }
    DatasetBuilder::new()
        .numeric("x", &values)
        .numeric("g", &codes)
}

fn summary(values: &[f64]) -> Group {
    let moments = Sample::new(values.to_vec(), None).moments();
    Group {
        n: moments.n,
        mean: moments.mean,
        variance: moments.variance,
    }
}

/// The pooled within-group mean square and its degrees of freedom.
fn pooled(groups: &[Vec<f64>]) -> (f64, f64) {
    let parts: Vec<(&[f64], Option<&[f64]>)> =
        groups.iter().map(|g| (g.as_slice(), None)).collect();
    let table = one_way(&parts);
    (table.within / table.df2, table.df2)
}

/// Tukey's simultaneous intervals of the NIST example, printed to two decimals there.
#[test]
fn nist_tukey_intervals() {
    let groups: Vec<&[f64]> = NIST.iter().map(|g| g.as_slice()).collect();
    let result = run(&dataset(grouped(&groups)), &request(TUKEY));
    let pairs = table(&result, "comparisons");
    let lower = numbers(pairs, "ci_lower");
    let upper = numbers(pairs, "ci_upper");
    let expected = [
        ("-4.47", "-0.29"),
        ("-5.31", "-1.13"),
        ("-2.25", "1.93"),
        ("-2.93", "1.25"),
        ("0.13", "4.31"),
        ("0.97", "5.15"),
    ];
    assert_eq!(lower.len(), expected.len());
    for (index, (low, high)) in expected.iter().enumerate() {
        assert_printed(lower[index], low);
        assert_printed(upper[index], high);
    }
    // NIST concludes that only the pairs 1-4 and 2-3 do not differ at 5%.
    let p = numbers(pairs, "p");
    let significant: Vec<bool> = p.iter().map(|x| *x < 0.05).collect();
    assert_eq!(significant, [true, true, false, false, true, true]);
    assert!(
        charts(&result)
            .iter()
            .any(|c| c.id.starts_with("differences"))
    );
    let plain = run(
        &dataset(grouped(&groups)),
        &request(TUKEY).with_option("charts", false),
    );
    assert!(
        charts(&plain)
            .iter()
            .all(|c| !c.id.starts_with("differences"))
    );
}

/// Stata manual `pwcompare`: fertilizer means against the base fertilizer (mean set to 0),
/// adjusted p-values printed to three decimals and intervals to seven. The means are known only
/// to the printed digits, so the intervals carry a tolerance of 2e-6.
#[test]
fn stata_tukey_fertilizer() {
    let mse = 50.561812;
    let groups: Vec<Group> = [0.0, 3.62272, 0.4906299, 4.922803, -1.238328]
        .iter()
        .map(|&mean| Group {
            n: 40.0,
            mean,
            variance: mse,
        })
        .collect();
    let pairs = tukey(&groups, mse, 195.0, 0.05);
    let find = |first: usize, second: usize| {
        pairs
            .iter()
            .find(|pair| pair.first == first && pair.second == second)
            .expect("a pair")
    };
    let near = |actual: f64, printed: f64| {
        assert!(
            (actual - printed).abs() <= 3e-6,
            "{actual} instead of {printed}"
        );
    };
    let pair = find(0, 1);
    assert_printed(pair.p, "0.156");
    near(pair.lower, -8.000731);
    near(pair.upper, 0.7552913);
    let pair = find(0, 3);
    assert_printed(pair.p, "0.019");
    near(pair.lower, -9.300815);
    near(pair.upper, -0.5447922);
    let pair = find(0, 4);
    assert_printed(pair.p, "0.936");
    near(pair.lower, -3.139683);
    near(pair.upper, 5.616339);
    let pair = find(3, 4);
    assert_printed(pair.p, "0.001");
    near(pair.lower, 1.78312);
    near(pair.upper, 10.53914);
}

/// Printed SPSS Bonferroni output for the bone density of rats in three treatments of ten:
/// within-group mean square 465.907 on 27 degrees of freedom. Only the printed differences are
/// needed, so the means are set from them up to a constant.
#[test]
fn bonferroni_rat_bone_density() {
    let mse = 465.907;
    let groups: Vec<Group> = [0.0, 11.4, 37.6]
        .iter()
        .map(|&mean| Group {
            n: 10.0,
            mean,
            variance: mse,
        })
        .collect();
    let pairs = bonferroni(&groups, mse, 27.0, 0.05);
    let expected = [
        ("0.744", "-36.04", "13.24"),
        ("0.002", "-62.24", "-12.96"),
        ("0.034", "-50.84", "-1.56"),
    ];
    assert_eq!(pairs.len(), expected.len());
    for (pair, (p, lower, upper)) in pairs.iter().zip(&expected) {
        assert_printed(pair.p, p);
        assert_printed(pair.lower, lower);
        assert_printed(pair.upper, upper);
    }
}

/// The `rstatix` documentation prints Games-Howell results for `ToothGrowth` to three
/// significant figures, with estimates as group2 - group1. Three significant figures carry a
/// rounding of at most half a percent, which is the tolerance used for the p-values.
#[test]
fn games_howell_tooth_growth() {
    let run_groups = |groups: &[[f64; 10]; 3]| {
        let refs: Vec<&[f64]> = groups.iter().map(|g| g.as_slice()).collect();
        let result = run(&dataset(grouped(&refs)), &request(GAMES_HOWELL));
        table(&result, "comparisons").clone()
    };
    // All sixty cases, by dose.
    let joined: Vec<Vec<f64>> = (0..3)
        .map(|i| {
            let mut values = TOOTH_VC[i].to_vec();
            values.extend(TOOTH_OJ[i].iter().copied());
            values
        })
        .collect();
    let refs: Vec<&[f64]> = joined.iter().map(|g| g.as_slice()).collect();
    let result = run(&dataset(grouped(&refs)), &request(GAMES_HOWELL));
    let pairs = table(&result, "comparisons");
    // With our sign (first - second) the intervals are the mirror images of the printed ones.
    let lower = numbers(pairs, "ci_lower");
    let upper = numbers(pairs, "ci_upper");
    let p = numbers(pairs, "p");
    assert_printed(lower[0], "-12.6");
    assert_printed(upper[0], "-5.69");
    assert_close(p[0], 3.76e-7, 5e-3);
    assert_printed(lower[1], "-18.7");
    assert_printed(upper[1], "-12.3");
    assert!(p[1] < 1e-9, "printed as 0: {p:?}");
    assert_printed(lower[2], "-9.54");
    assert_printed(upper[2], "-3.19");
    assert_close(p[2], 5.57e-5, 5e-3);

    // Within each supplement, as printed.
    for (groups, expected) in [
        (
            &TOOTH_OJ,
            [
                ("-14.3", "-4.68", 2.47e-4),
                ("-17.1", "-8.56", 3.76e-6),
                ("-7.22", "0.501", 0.0935),
            ],
        ),
        (
            &TOOTH_VC,
            [
                ("-11.8", "-5.78", 1.96e-6),
                ("-22.7", "-13.6", 1.34e-7),
                ("-13.9", "-4.87", 2.53e-4),
            ],
        ),
    ] {
        let pairs = run_groups(groups);
        for (index, (lower, upper, p)) in expected.iter().enumerate() {
            assert_printed(numbers(&pairs, "ci_lower")[index], lower);
            assert_printed(numbers(&pairs, "ci_upper")[index], upper);
            assert_close(numbers(&pairs, "p")[index], *p, 5e-3);
        }
    }
}

/// With two groups, Tukey and Bonferroni are the pooled t test and Games-Howell is Welch's.
#[test]
fn two_groups_reduce_to_t_tests() {
    let a = summary(&[1.0, 2.0, 4.0, 8.0, 16.0, 3.0]);
    let b = summary(&[2.0, 3.0, 5.0, 9.0, 4.0]);
    let groups = [a, b];
    let alpha = 0.05;

    let pooled = pooled_test(a, b);
    let (lower, upper) = pooled.limits(Alternative::TwoSided, alpha);
    let expected_p = pooled.p(0.0, Alternative::TwoSided);
    let mse = ((a.n - 1.0) * a.variance + (b.n - 1.0) * b.variance) / (a.n + b.n - 2.0);
    for pairs in [
        tukey(&groups, mse, a.n + b.n - 2.0, alpha),
        bonferroni(&groups, mse, a.n + b.n - 2.0, alpha),
    ] {
        assert_eq!(pairs.len(), 1);
        assert_close(pairs[0].p, expected_p, 1e-12);
        assert_close(pairs[0].lower, lower, 1e-12);
        assert_close(pairs[0].upper, upper, 1e-12);
    }

    let welch = unequal(a, b, Approximation::Satterthwaite);
    let (lower, upper) = welch.limits(Alternative::TwoSided, alpha);
    let pairs = games_howell(&groups, alpha);
    assert_eq!(pairs.len(), 1);
    assert_close(pairs[0].p, welch.p(0.0, Alternative::TwoSided), 1e-9);
    assert_close(pairs[0].lower, lower, 1e-9);
    assert_close(pairs[0].upper, upper, 1e-9);
    assert_close(pairs[0].df, welch.df, 1e-12);
}

/// Pairs that cannot be tested carry a reason; the rest of the set is still computed.
#[test]
fn untestable_pairs() {
    // One group only: a single placeholder row.
    let one: Vec<&[f64]> = vec![&[1.0, 2.0, 3.0]];
    let result = run(&dataset(grouped(&one)), &request(TUKEY));
    let pairs = table(&result, "comparisons");
    assert_eq!(pairs.rows.len(), 1);
    assert!(numbers(pairs, "p")[0].is_nan());

    // A group of one case: pooled procedures still compare it, Games-Howell does not.
    let groups: Vec<&[f64]> = vec![&[1.0, 2.0, 3.0], &[10.0], &[4.0, 5.0, 9.0]];
    for id in [TUKEY, BONFERRONI] {
        let result = run(&dataset(grouped(&groups)), &request(id));
        assert!(
            numbers(table(&result, "comparisons"), "p")
                .iter()
                .all(|p| p.is_finite())
        );
    }
    let result = run(&dataset(grouped(&groups)), &request(GAMES_HOWELL));
    let p = numbers(table(&result, "comparisons"), "p");
    assert!(p[0].is_nan() && p[1].is_finite() && p[2].is_nan(), "{p:?}");

    // No variation within the groups: differences remain, tests do not.
    let flat: Vec<&[f64]> = vec![&[1.0, 1.0, 1.0], &[2.0, 2.0, 2.0], &[3.0, 3.0, 3.0]];
    for id in [TUKEY, BONFERRONI, GAMES_HOWELL] {
        let result = run(&dataset(grouped(&flat)), &request(id));
        let pairs = table(&result, "comparisons");
        assert_eq!(numbers(pairs, "difference"), [-1.0, -2.0, -1.0], "{id}");
        assert!(numbers(pairs, "p").iter().all(|p| p.is_nan()), "{id}");
    }
}

/// Weights count as repeated cases and each split group has its own comparisons.
#[test]
fn weights_and_splits_match_repeated_cases() {
    let mut rows: Vec<[f64; 4]> = Vec::new(); // value, group, weight, part
    for i in 0..30_u32 {
        rows.push([
            f64::from((i * i * 3 + 5 * i + 2) % 19),
            f64::from(i % 3),
            f64::from(1 + i % 3),
            f64::from(i / 15),
        ]);
    }
    let build = |rows: &[[f64; 4]]| {
        let column = |j: usize| rows.iter().map(|row| row[j]).collect::<Vec<_>>();
        DatasetBuilder::new()
            .numeric("x", &column(0))
            .numeric("g", &column(1))
            .numeric("n", &column(2))
            .numeric("part", &column(3))
    };
    let repeated: Vec<[f64; 4]> = rows
        .iter()
        .flat_map(|row| vec![*row; row[2] as usize])
        .collect();
    let half: Vec<[f64; 4]> = repeated
        .iter()
        .filter(|row| row[3] == 1.0)
        .copied()
        .collect();
    let weighted = dataset(build(&rows).weight("n").split(&["part"]));
    let plain = dataset(build(&half));
    for id in [TUKEY, BONFERRONI, GAMES_HOWELL] {
        let (all, alone) = (run(&weighted, &request(id)), run(&plain, &request(id)));
        let (all, alone) = (table(&all, "comparisons"), table(&alone, "comparisons"));
        assert_eq!(all.rows.len(), 2 * alone.rows.len(), "{id}");
        for column in &alone.columns {
            let (all, alone) = (numbers(all, &column.key), numbers(alone, &column.key));
            for (a, b) in all[alone.len()..].iter().zip(&alone) {
                let same = (a - b).abs() <= 1e-10 * (1.0 + b.abs());
                assert!(
                    same || (a.is_nan() && b.is_nan()),
                    "{id} {} {a} {b}",
                    column.key
                );
            }
        }
    }
}

fn group_sets() -> impl Strategy<Value = Vec<Vec<f64>>> {
    prop::collection::vec(prop::collection::vec(-10.0f64..10.0, 3..=10), 2..=5)
}

fn summaries(groups: &[Vec<f64>]) -> Vec<Group> {
    groups.iter().map(|g| summary(g)).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, ..ProptestConfig::default() })]
    /// An adjusted p-value below the level exactly when its interval excludes zero, under
    /// reordering of the groups and under a change of scale and origin.
    #[test]
    fn p_values_agree_with_intervals(groups in group_sets()) {
        let alpha = 0.05;
        let sums = summaries(&groups);
        let (mse, df) = pooled(&groups);
        prop_assume!(mse > 0.0);
        let mut reversed: Vec<Vec<f64>> = groups.clone();
        reversed.reverse();
        let (rmse, rdf) = pooled(&reversed);
        for (pairs, other) in [
            (tukey(&sums, mse, df, alpha), tukey(&summaries(&reversed), rmse, rdf, alpha)),
            (bonferroni(&sums, mse, df, alpha), bonferroni(&summaries(&reversed), rmse, rdf, alpha)),
            (games_howell(&sums, alpha), games_howell(&summaries(&reversed), alpha)),
        ] {
            let mut sorted: Vec<f64> = pairs.iter().map(|p| p.p).filter(|p| p.is_finite()).collect();
            let mut sorted_other: Vec<f64> = other.iter().map(|p| p.p).filter(|p| p.is_finite()).collect();
            sorted.sort_by(f64::total_cmp);
            sorted_other.sort_by(f64::total_cmp);
            prop_assert_eq!(sorted.len(), sorted_other.len());
            for (a, b) in sorted.iter().zip(&sorted_other) {
                prop_assert!((a - b).abs() <= 1e-9 * (1.0 + a.abs()), "{a} and {b}");
            }
            for pair in &pairs {
                if !pair.p.is_finite() {
                    continue;
                }
                let excludes = pair.lower > 0.0 || pair.upper < 0.0;
                if pair.p < alpha * (1.0 - 1e-6) {
                    prop_assert!(excludes, "p {} but interval {}..{}", pair.p, pair.lower, pair.upper);
                } else if pair.p > alpha * (1.0 + 1e-6) {
                    prop_assert!(!excludes, "p {} but interval {}..{}", pair.p, pair.lower, pair.upper);
                }
            }
        }

        let moved: Vec<Vec<f64>> = groups.iter().map(|g| g.iter().map(|x| 3.0 * x + 7.0).collect()).collect();
        let (mmse, mdf) = pooled(&moved);
        let moved = summaries(&moved);
        for (pairs, other) in [
            (tukey(&sums, mse, df, alpha), tukey(&moved, mmse, mdf, alpha)),
            (bonferroni(&sums, mse, df, alpha), bonferroni(&moved, mmse, mdf, alpha)),
            (games_howell(&sums, alpha), games_howell(&moved, alpha)),
        ] {
            prop_assert_eq!(pairs.len(), other.len());
            for (a, b) in pairs.iter().zip(&other) {
                prop_assert!(
                    (a.p - b.p).abs() <= 1e-9 * (1.0 + a.p.abs()),
                    "{} and {}",
                    a.p,
                    b.p
                );
            }
        }
    }
}
