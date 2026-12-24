use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_methods_basics::effects::{DifferenceInterval, OddsInterval, RatioInterval, TwoGroups};

use crate::{assert_close, assert_printed, crosstab, dataset, issues, numbers, run, table, texts};

const ID: &str = "general.crosstabs.risk_odds_ratio";

fn two(events1: u32, cases1: u32, events2: u32, cases2: u32) -> TwoGroups {
    TwoGroups {
        events1: events1.into(),
        cases1: cases1.into(),
        events2: events2.into(),
        cases2: cases2.into(),
    }
}

#[track_caller]
fn assert_limits((low, high): (f64, f64), lower: &str, upper: &str) {
    assert_printed(low, lower);
    assert_printed(high, upper);
}

/// Newcombe (1998), Table II.
#[test]
fn intervals_of_the_difference() {
    use DifferenceInterval::{AgrestiCaffo, MiettinenNurminen, Newcombe, Wald};
    for (groups, interval, lower, upper) in [
        (two(56, 70, 48, 80), Wald, "0.0575", "0.3425"),
        (two(56, 70, 48, 80), MiettinenNurminen, "0.0528", "0.3382"),
        (two(56, 70, 48, 80), Newcombe, "0.0524", "0.3339"),
        (two(56, 70, 48, 80), AgrestiCaffo, "0.0525", "0.3358"),
        (two(9, 10, 3, 10), Wald, "0.2605", "0.9395"),
        (two(9, 10, 3, 10), MiettinenNurminen, "0.1700", "0.8406"),
        (two(9, 10, 3, 10), Newcombe, "0.1705", "0.8090"),
        (two(9, 10, 3, 10), AgrestiCaffo, "0.1600", "0.8400"),
        (two(6, 7, 2, 7), MiettinenNurminen, "0.0342", "0.8534"),
        (two(5, 56, 0, 29), MiettinenNurminen, "-0.0326", "0.1933"),
        (two(0, 10, 0, 20), MiettinenNurminen, "-0.1658", "0.2844"),
        (two(0, 10, 0, 10), MiettinenNurminen, "-0.2879", "0.2879"),
        (two(10, 10, 0, 20), MiettinenNurminen, "0.7156", "1.0000"),
        (two(10, 10, 0, 10), MiettinenNurminen, "0.6636", "1.0000"),
    ] {
        assert_limits(interval.limits(groups, 0.05), lower, upper);
    }
}

#[test]
fn intervals_of_the_ratios() {
    // Stata, `csi 7 12 9 2`.
    let groups = two(7, 16, 12, 14);
    assert_printed(groups.difference(), "-0.4196429");
    assert_printed(groups.ratio(), "0.5104167");
    assert_printed(groups.odds_ratio(), "0.1296296");
    let difference = DifferenceInterval::Wald.limits(groups, 0.05);
    assert_limits(difference, "-0.7240828", "-0.1152029");
    assert_limits(
        RatioInterval::Katz.limits(groups, 0.05),
        "0.2814332",
        "0.9257086",
    );
    assert_limits(
        OddsInterval::Woolf.limits(groups, 0.05),
        "0.0215685",
        "0.779093",
    );
    // Stata, `cci 4 386 4 1250, level(90)`.
    let groups = two(4, 390, 4, 1254);
    assert_printed(groups.odds_ratio(), "3.238342");
    // Stata prints 0.7698467 and 13.59664 for the exact limits. Exact rational arithmetic puts a tail of
    // 0.05000042 and 0.05001265 there instead of 0.05, so its iteration stops early.
    let (low, high) = OddsInterval::Exact.limits(groups, 0.1);
    assert_close(low, 0.769_844_286_662_351_2, 1e-10);
    assert_close(high, 13.597_937_971_540_454, 1e-10);
    assert_limits(OddsInterval::Woolf.limits(groups, 0.1), "1.01", "10.40");
    assert_limits(OddsInterval::Cornfield.limits(groups, 0.1), "1.07", "9.83");
    // Stata, FAQ on continuity corrections, `cci 11 3 106 223`.
    let cornfield = OddsInterval::Cornfield.limits(two(11, 14, 106, 329), 0.05);
    assert_printed(cornfield.0, "2.26");
    // Stata prints 26.20: its iteration alternates around the solution and stops before it.
    assert_close(cornfield.1, 26.191_588_901_017_42, 1e-10);
    // SAS FREQ, high-cholesterol diet.
    let groups = two(11, 15, 2, 8);
    assert_limits(
        OddsInterval::Woolf.limits(groups, 0.05),
        "1.1535",
        "59.0029",
    );
    assert_limits(
        OddsInterval::Exact.limits(groups, 0.05),
        "0.8677",
        "105.5488",
    );
    assert_limits(
        RatioInterval::Katz.limits(groups, 0.05),
        "0.8502",
        "10.1204",
    );
    // Fagerland (2012) and Fagerland, Lydersen and Laake (2015).
    let groups = two(7, 34, 1, 34);
    assert_printed(groups.odds_ratio(), "8.556");
    let mid_p = OddsInterval::BaptistaPikeMidP.limits(groups, 0.05);
    // The article prints 98.838; the companion documentation of the authors' book has these limits.
    assert_limits(mid_p, "1.3277", "98.8359");
    let tea = OddsInterval::BaptistaPikeMidP.limits(two(3, 4, 1, 4), 0.05);
    assert_limits(tea, "0.3969", "148.6162");
    let exact = OddsInterval::BaptistaPike.limits(groups, 0.05);
    assert_printed(exact.0, "1.000");
    // The article prints 195.495. Adding up all tables puts the limit 1.5e-5 below that.
    assert_close(exact.1, 195.492_113_954_643, 1e-10);
    assert_limits(OddsInterval::Exact.limits(groups, 0.05), "0.97", "397");
    assert_limits(RatioInterval::Katz.limits(groups, 0.05), "0.91", "54");
    // The article prints 1.21 for Koopman, the companion documentation 1.2209.
    let koopman = RatioInterval::Koopman.limits(groups, 0.05);
    assert_limits(koopman, "1.2209", "42.5757");
    let corrected = RatioInterval::MiettinenNurminen.limits(groups, 0.05);
    assert_limits(corrected, "1.2086", "43.0330");
    // Koopman (1984).
    let koopman = RatioInterval::Koopman.limits(two(36, 40, 16, 80), 0.05);
    assert_limits(koopman, "2.94", "7.15");
    assert_limits(
        OddsInterval::Exact.limits(two(0, 10, 5, 10), 0.05),
        "0.000",
        "0.837",
    );
}

const EXACT: [OddsInterval; 4] = [
    OddsInterval::BaptistaPikeMidP,
    OddsInterval::BaptistaPike,
    OddsInterval::MidP,
    OddsInterval::Exact,
];

const SCORE: [OddsInterval; 2] = [OddsInterval::Cornfield, OddsInterval::MiettinenNurminen];

/// The p-value of an odds ratio, by adding all tables.
fn exact_p(groups: TwoGroups, odds: f64, interval: OddsInterval) -> f64 {
    let TwoGroups {
        events1,
        cases1,
        events2,
        cases2,
    } = groups;
    let events = events1 + events2;
    let ln_choose =
        |n: f64, k: f64| libm::lgamma(n + 1.0) - libm::lgamma(k + 1.0) - libm::lgamma(n - k + 1.0);
    let weight = |x: f64| {
        libm::exp(ln_choose(cases1, x) + ln_choose(cases2, events - x) + x * libm::log(odds))
    };
    let mut x = (events - cases2).max(0.0);
    let (mut all, mut lower, mut upper, mut unlikely) = (0.0, 0.0, 0.0, 0.0);
    let own = weight(events1);
    while x <= events.min(cases1) {
        let this = weight(x);
        all += this;
        if x < events1 {
            lower += this;
        } else if x > events1 {
            upper += this;
        }
        if x != events1 && this <= own * (1.0 + 1e-10) {
            unlikely += this;
        }
        x += 1.0;
    }
    let share = match interval {
        OddsInterval::BaptistaPikeMidP | OddsInterval::MidP => 0.5,
        _ => 1.0,
    };
    match interval {
        OddsInterval::BaptistaPikeMidP | OddsInterval::BaptistaPike => {
            (unlikely + share * own) / all
        }
        _ => 2.0 * (lower.min(upper) + share * own) / all,
    }
}

proptest! {
    /// Outside the limits the test rejects, just inside it does not.
    #[test]
    fn exact_limits_invert_their_tests(
        n1 in 1_u32..25, n2 in 1_u32..25, a in 0.0..=1.0_f64, b in 0.0..=1.0_f64,
        outside in 0.005..0.3_f64,
    ) {
        let share = |n: u32, x: f64| (f64::from(n) * x).round() as u32;
        let groups = two(share(n1, a), n1, share(n2, b), n2);
        let events = groups.events1 + groups.events2;
        prop_assume!(events > 0.0 && events < groups.cases1 + groups.cases2);
        for interval in EXACT {
            let (low, high) = interval.limits(groups, outside);
            prop_assert!(low < high, "{:?} {} {}", interval, low, high);
            let p = |odds: f64| exact_p(groups, odds, interval);
            if low > 0.0 {
                prop_assert!(p(low * (1.0 + 1e-7)) > outside * (1.0 - 1e-9), "{:?} {}", interval, low);
                for factor in [1e-7, 1e-3, 0.03, 0.2, 0.5, 0.9] {
                    prop_assert!(p(low * (1.0 - factor)) <= outside * (1.0 + 1e-9), "{:?} {}", interval, low);
                }
            }
            if high.is_finite() {
                prop_assert!(p(high * (1.0 - 1e-7)) > outside * (1.0 - 1e-9), "{:?} {}", interval, high);
                for factor in [1e-7, 1e-3, 0.03, 0.3, 1.0, 9.0] {
                    prop_assert!(p(high * (1.0 + factor)) <= outside * (1.0 + 1e-9), "{:?} {}", interval, high);
                }
            }
        }
    }

    /// Exchanging the groups inverts the ratios and changes the sign of the difference; exchanging
    /// the outcomes does the same for the odds ratio and the difference.
    #[test]
    fn limits_follow_exchanges(
        n1 in 1_u32..200, n2 in 1_u32..200, a in 0.0..=1.0_f64, b in 0.0..=1.0_f64,
        outside in 0.001..0.5_f64,
    ) {
        let share = |n: u32, x: f64| (f64::from(n) * x).round() as u32;
        let (x1, x2) = (share(n1, a), share(n2, b));
        let groups = two(x1, n1, x2, n2);
        let exchanged = two(x2, n2, x1, n1);
        let opposite = two(n1 - x1, n1, n2 - x2, n2);
        let same = |a: f64, b: f64| {
            a == b || (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * (1e-3 + b.abs())
        };
        for interval in [
            DifferenceInterval::Newcombe,
            DifferenceInterval::MiettinenNurminen,
            DifferenceInterval::AgrestiCaffo,
            DifferenceInterval::Wald,
        ] {
            let (low, high) = interval.limits(groups, outside);
            prop_assert!(-1.0 - 1e-12 <= low && low <= high && high <= 1.0 + 1e-12);
            for other in [exchanged, opposite] {
                let (other_low, other_high) = interval.limits(other, outside);
                prop_assert!(same(low, -other_high) && same(high, -other_low), "{:?}", interval);
            }
        }
        for interval in EXACT.iter().chain(&SCORE).chain(&[OddsInterval::Gart, OddsInterval::Woolf]) {
            let (low, high) = interval.limits(groups, outside);
            for other in [exchanged, opposite] {
                let (other_low, other_high) = interval.limits(other, outside);
                prop_assert!(
                    same(low, 1.0 / other_high) && same(1.0 / high, other_low),
                    "{:?}: {} {}, {} {}", interval, low, high, other_low, other_high
                );
            }
        }
        for interval in [RatioInterval::Koopman, RatioInterval::MiettinenNurminen, RatioInterval::Katz] {
            let (low, high) = interval.limits(groups, outside);
            prop_assert!(low.is_nan() || low <= high);
            let (other_low, other_high) = interval.limits(exchanged, outside);
            prop_assert!(same(low, 1.0 / other_high) && same(1.0 / high, other_low), "{:?}", interval);
        }
    }

    /// The score intervals agree with the chi-squared test: at the level of its p-value, a limit is
    /// the value for no effect.
    #[test]
    fn score_limits_agree_with_the_chi_squared_test(
        n1 in 2_u32..300, n2 in 2_u32..300, a in 0.01..0.99_f64, b in 0.01..0.99_f64,
    ) {
        let share = |n: u32, x: f64| ((f64::from(n) * x).round() as u32).clamp(1, n - 1);
        let groups = two(share(n1, a), n1, share(n2, b), n2);
        let n = groups.cases1 + groups.cases2;
        let pooled = (groups.events1 + groups.events2) / n;
        let variance = pooled * (1.0 - pooled) * (1.0 / groups.cases1 + 1.0 / groups.cases2);
        let statistic = groups.difference() * groups.difference() / variance;
        prop_assume!(statistic > 0.01 && statistic < 100.0);
        let p = |statistic: f64| ChiSquared::new(1.0).unwrap().sf(statistic);
        let nearest = |(low, high): (f64, f64)| if groups.difference() > 0.0 { low } else { high };
        let ratio = nearest(RatioInterval::Koopman.limits(groups, p(statistic)));
        prop_assert!((ratio - 1.0).abs() < 1e-9, "{}", ratio);
        let odds = nearest(OddsInterval::Cornfield.limits(groups, p(statistic)));
        prop_assert!((odds - 1.0).abs() < 1e-9, "{}", odds);
        let corrected = p(statistic * (n - 1.0) / n);
        let ratio = nearest(RatioInterval::MiettinenNurminen.limits(groups, corrected));
        prop_assert!((ratio - 1.0).abs() < 1e-9, "{}", ratio);
        let odds = nearest(OddsInterval::MiettinenNurminen.limits(groups, corrected));
        prop_assert!((odds - 1.0).abs() < 1e-9, "{}", odds);
        let difference = nearest(DifferenceInterval::MiettinenNurminen.limits(groups, corrected));
        prop_assert!(difference.abs() < 1e-9, "{}", difference);
    }
}

#[test]
fn empty_cells_give_open_limits() {
    let none = two(0, 20, 5, 20);
    for interval in EXACT.iter().chain(&SCORE) {
        let (low, high) = interval.limits(none, 0.05);
        assert!(
            low == 0.0 && high > 0.0 && high < 2.0,
            "{interval:?} {high}"
        );
        let (low, high) = interval.limits(two(5, 20, 0, 20), 0.05);
        assert!(high == f64::INFINITY && low > 0.5, "{interval:?} {low}");
        let (low, high) = interval.limits(two(0, 5, 0, 5), 0.05);
        assert!(low.is_nan() && high.is_nan(), "{interval:?}");
    }
    let (low, high) = RatioInterval::Koopman.limits(none, 0.05);
    assert!(low == 0.0 && high < 1.0, "{high}");
    assert!(OddsInterval::Woolf.limits(none, 0.05).0.is_nan());
    assert!(RatioInterval::Katz.limits(none, 0.05).1.is_nan());
    assert!(OddsInterval::Gart.limits(none, 0.05).0 > 0.0);
    let impossible = TwoGroups {
        events1: 3.0,
        cases1: 2.0,
        events2: 1.0,
        cases2: 2.0,
    };
    assert!(OddsInterval::Exact.limits(impossible, 0.05).0.is_nan());
    // Large tables take a moment only.
    let large = two(40_000, 1_000_000, 41_000, 1_000_000);
    let (low, high) = OddsInterval::BaptistaPikeMidP.limits(large, 0.05);
    let (wald_low, wald_high) = OddsInterval::Woolf.limits(large, 0.05);
    assert_close(low, wald_low, 1e-4);
    assert_close(high, wald_high, 1e-4);
}

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1")
        .with_role("group", &["row"])
        .with_role("outcome", &["column"])
}

#[test]
fn categories_and_profiles() {
    // Rows: unexposed, exposed. Columns: no event, event.
    let data = dataset(crosstab(&[&[2.0, 12.0], &[9.0, 7.0]]));
    let stata = run(&data, &request().with_profile(Profile::Stata));
    let effects = table(&stata, "effects");
    assert_eq!(
        texts(effects, "measure"),
        ["Risk difference", "Risk ratio", "Odds ratio"]
    );
    let estimates = numbers(effects, "estimate");
    assert_printed(estimates[1], "0.5104167");
    assert_printed(numbers(effects, "ci_lower")[0], "-0.7240828");
    assert_printed(numbers(effects, "ci_upper")[1], "0.9257086");
    let risks = table(&stata, "risks");
    assert_eq!(numbers(risks, "events"), [7.0, 12.0]);
    assert_eq!(numbers(risks, "cases"), [16.0, 14.0]);
    // SPSS compares the first row with the second and reports the first column.
    let spss = run(&data, &request().with_profile(Profile::Spss));
    let effects = table(&spss, "effects");
    assert_close(
        numbers(effects, "estimate")[1],
        (2.0 / 14.0) / (9.0 / 16.0),
        1e-14,
    );
    assert_close(numbers(effects, "estimate")[2], estimates[2], 1e-14);
    let all = request()
        .with_option("difference_interval", "all")
        .with_option("ratio_interval", "all")
        .with_option("odds_interval", "all");
    let all = run(&data, &all);
    let lines = texts(table(&all, "effects"), "interval");
    assert_eq!(lines.len(), 15);
}

#[test]
fn undefined_measures_have_a_reason() {
    let data = dataset(crosstab(&[&[2.0, 12.0], &[9.0, 0.0], &[1.0, 1.0]]));
    assert_eq!(issues(&data, &request()), ["E_INVALID_REQUEST"]);
    let same = MethodRequest::new(ID, "ds-1")
        .with_role("group", &["column"])
        .with_role("outcome", &["column"]);
    assert_eq!(issues(&data, &same), ["E_INVALID_REQUEST"]);
    let data = dataset(crosstab(&[&[2.0, 0.0], &[9.0, 7.0]]));
    let result = run(&data, &request());
    let effects = table(&result, "effects");
    // No events among the unexposed: both ratios are infinite, with a finite lower limit.
    assert!(numbers(effects, "estimate")[1].is_nan());
    assert!(numbers(effects, "ci_lower")[2] >= 0.0);
    assert!(numbers(effects, "ci_upper")[2].is_nan());
    let notes = effects.notes.join(" ");
    assert!(notes.contains("infinite"), "{notes}");
}
