use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_math::distribution::{Continuous, Normal};
use stat_methods_basics::proportion::{Interval, standard_error};

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table, texts, try_run};

const ID: &str = "general.descriptives.proportion_confidence_intervals";

const ALL: [Interval; 5] = [
    Interval::Wilson,
    Interval::Jeffreys,
    Interval::AgrestiCoull,
    Interval::ClopperPearson,
    Interval::Wald,
];

fn request(variables: &[&str]) -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", variables)
}

/// Stata manual, `ci proportions` and `cii proportions`.
#[test]
fn intervals_of_stata() {
    use Interval::{AgrestiCoull, ClopperPearson, Jeffreys, Wilson};
    for (interval, count, n, outside, lower, upper) in [
        (ClopperPearson, 2.0, 20.0, 0.05, "0.0123485", "0.3169827"),
        (Wilson, 2.0, 20.0, 0.05, "0.0278665", "0.3010336"),
        (AgrestiCoull, 2.0, 20.0, 0.05, "0.0156562", "0.3132439"),
        (Jeffreys, 2.0, 20.0, 0.05, "0.0213725", "0.2838533"),
        (ClopperPearson, 22.0, 74.0, 0.05, "0.196584", "0.4148353"),
        (ClopperPearson, 1.0, 10.0, 0.01, "0.0005011", "0.5442871"),
        // The manual gives the one-sided limit of 97.5 percent, which is the same.
        (ClopperPearson, 0.0, 20.0, 0.05, "0.0000000", "0.1684335"),
    ] {
        let (low, high) = interval.limits(count, n, outside);
        assert_printed(low, lower);
        assert_printed(high, upper);
    }
    assert_printed(standard_error(2.0, 20.0), "0.067082");
    assert_printed(standard_error(22.0, 74.0), "0.0531331");
}

/// Brown, Cai and DasGupta (2001), Table 5: Jeffreys intervals of 95 percent.
///
/// The last digit of some printed limits is wrong; `docs/literature/descriptives.md` lists them. For
/// two of those, the reference is an integration with 40 digits.
#[test]
fn intervals_of_brown_cai_and_dasgupta() {
    for (count, n, lower, upper) in [
        (1.0, 7.0, "0.016", "0.501"),
        (0.0, 10.0, "0.000", "0.217"),
        (2.0, 10.0, "0.044", "0.503"),
        (5.0, 20.0, "0.102", "0.464"),
        (10.0, 20.0, "0.293", "0.707"),
        (1.0, 30.0, "0.004", "0.145"),
        (7.0, 30.0, "0.111", "0.404"),
    ] {
        let (low, high) = Interval::Jeffreys.limits(count, n, 0.05);
        assert_printed(low, lower);
        assert_printed(high, upper);
    }
    let high = |count, n| Interval::Jeffreys.limits(count, n, 0.05).1;
    assert_close(high(3.0, 7.0), 0.765_498_750_748, 1e-11);
    assert_close(high(9.0, 30.0), 0.476_544_202_782, 1e-11);
}

/// NIST handbook 7.2.4.1. It prints 0.401029 for the upper limit of 4 in 20; the exact value is
/// 0.4010281, so only the lower limit is compared.
#[test]
fn intervals_of_nist() {
    let (low, high) = Interval::ClopperPearson.limits(4.0, 20.0, 0.1);
    assert_printed(low, "0.071354");
    assert_close(high, 0.401_028_117_3, 1e-9);
    let outside = 2.0 * Normal::standard().sf(1.645);
    let (low, _) = Interval::Wilson.limits(26.0, 200.0, outside);
    assert_printed(low, "0.09577");
}

#[test]
fn impossible_counts_have_no_interval() {
    for interval in ALL {
        for (count, n, outside) in [
            (1.0, 0.0, 0.05),
            (-1.0, 5.0, 0.05),
            (6.0, 5.0, 0.05),
            (f64::NAN, 5.0, 0.05),
            (1.0, 5.0, 0.0),
        ] {
            assert!(interval.limits(count, n, outside).0.is_nan());
        }
    }
}

proptest! {
    /// The limits are in order, inside 0 to 1, contain the proportion, and swap with the outcome.
    #[test]
    fn limits_enclose_the_proportion(
        n in 1_u32..5000,
        share in 0.0..=1.0_f64,
        outside in 0.0001..0.6_f64,
    ) {
        let count = (f64::from(n) * share).round();
        let n = f64::from(n);
        for interval in ALL {
            let (low, high) = interval.limits(count, n, outside);
            prop_assert!(0.0 <= low && low <= high && high <= 1.0, "{:?} {} {}", interval, low, high);
            // Jeffreys' interval is central in the posterior and can miss the proportion only when
            // the level is low.
            if outside < 0.2 {
                prop_assert!(low <= count / n + 1e-12 && count / n <= high + 1e-12, "{:?}", interval);
            }
            let (other_low, other_high) = interval.limits(n - count, n, outside);
            prop_assert!((low - (1.0 - other_high)).abs() < 1e-14);
            prop_assert!((high - (1.0 - other_low)).abs() < 1e-14);
        }
    }

    /// Both limits of Wilson solve `|x/n - p| = z sqrt(p (1 - p) / n)`, and the interval of Agresti
    /// and Coull is never shorter.
    #[test]
    fn wilson_inverts_the_score_test(n in 1_u32..5000, share in 0.0..=1.0_f64) {
        let count = (f64::from(n) * share).round();
        let n = f64::from(n);
        let z = Normal::standard().upper_quantile(0.025);
        let (low, high) = Interval::Wilson.limits(count, n, 0.05);
        for limit in [low, high] {
            let distance = (count / n - limit).abs();
            let reach = z * (limit * (1.0 - limit) / n).sqrt();
            prop_assert!((distance - reach).abs() < 1e-13);
        }
        let agresti = Interval::AgrestiCoull.limits(count, n, 0.05);
        prop_assert!(agresti.0 <= low + 1e-14 && high <= agresti.1 + 1e-14);
    }
}

#[test]
fn the_profiles_choose_the_interval() {
    let foreign: Vec<Option<bool>> = (0..74).map(|car| Some(car < 22)).collect();
    let data = dataset(DatasetBuilder::new().boolean("foreign", &foreign));
    let stata = run(&data, &request(&["foreign"]).with_profile(Profile::Stata));
    let proportions = table(&stata, "proportions");
    assert_eq!(numbers(proportions, "count"), [22.0]);
    let bounded = proportions.columns.iter().filter(|column| column.bounded);
    let bounded: Vec<&str> = bounded.map(|column| column.key.as_str()).collect();
    assert_eq!(bounded, ["proportion", "se", "ci_lower", "ci_upper"]);
    assert_printed(numbers(proportions, "se")[0], "0.0531331");
    assert_printed(numbers(proportions, "ci_lower")[0], "0.196584");
    let spss = run(&data, &request(&["foreign"]).with_profile(Profile::Spss));
    assert_eq!(table(&spss, "proportions").rows.len(), 5);
    let neutral = run(&data, &request(&["foreign"]));
    assert_eq!(
        texts(table(&neutral, "proportions"), "interval"),
        ["Wilson"]
    );
}

#[test]
fn the_category_can_be_chosen() {
    let values = [Some("no"), Some("yes"), Some("yes"), None, Some("maybe")];
    let builder = DatasetBuilder::new()
        .text("answer", &values)
        .text_labels(&[("yes", "Agrees"), ("never", "Never")]);
    let data = dataset(builder);
    let chosen = |success: &str, value: &str| {
        let request = request(&["answer"])
            .with_option("success", success)
            .with_option("success_value", value);
        let result = run(&data, &request);
        let table = table(&result, "proportions");
        let names: Vec<String> = texts(table, "category")
            .iter()
            .map(|x| x.to_string())
            .collect();
        (
            names.join("+"),
            numbers(table, "count"),
            numbers(table, "n")[0],
        )
    };
    let one = |name: &str, count: f64| (name.to_string(), vec![count], 4.0);
    assert_eq!(chosen("last", ""), one("Agrees", 2.0));
    assert_eq!(chosen("first", ""), one("maybe", 1.0));
    assert_eq!(chosen("value", "no"), one("no", 1.0));
    assert_eq!(chosen("value", " Agrees "), one("Agrees", 2.0));
    assert_eq!(chosen("value", "never"), one("Never", 0.0));
    let each = ("maybe+no+Agrees".to_string(), vec![1.0, 1.0, 2.0], 4.0);
    assert_eq!(chosen("each", ""), each);
    let wrong = request(&["answer"])
        .with_option("success", "value")
        .with_option("success_value", "ja");
    assert_eq!(issues(&data, &wrong), ["E_INVALID_REQUEST"]);
    let error = try_run(&data, &wrong).expect_err("no such value");
    assert!(
        error.message_en.contains("maybe, no, yes"),
        "{}",
        error.message_en
    );
}

#[test]
fn every_split_group_counts_the_same_category() {
    let builder = DatasetBuilder::new()
        .numeric("won", &[0.0, 0.0, 1.0, 0.0, f64::NAN])
        .numeric("w", &[1.0, 2.0, 1.0, 1.0, 5.0])
        .text(
            "g",
            &[Some("a"), Some("a"), Some("b"), Some("b"), Some("c")],
        )
        .weight("w")
        .split(&["g"]);
    let data = dataset(builder);
    let result = run(&data, &request(&["won"]));
    let proportions = table(&result, "proportions");
    assert_eq!(texts(proportions, "category"), ["1", "1", "1"]);
    assert_eq!(numbers(proportions, "count"), [0.0, 1.0, 0.0]);
    assert_eq!(numbers(proportions, "n"), [3.0, 2.0, 0.0]);
    assert_eq!(numbers(proportions, "proportion")[..2], [0.0, 0.5]);
    let notes = proportions.notes.join(" ");
    assert!(notes.contains("survey weights"), "{notes}");
    assert!(notes.contains("there are no values"), "{notes}");
    let constant = dataset(DatasetBuilder::new().numeric("x", &[1.0, 1.0]));
    assert_eq!(issues(&constant, &request(&["x"])), ["W_ONE_CATEGORY"]);
}
