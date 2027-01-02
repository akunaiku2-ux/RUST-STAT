//! Tests for latent class analysis (C-215 follow-up C-216): EM from
//! seeded multi-starts on categorical item responses.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use stat_methods_basics::lca::latent_class;

use crate::{assert_close, dataset, issues, numbers, run, table};

const LCA_URI: &str = "general.lca.latent_class";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

/// Simulated fixture: 200 persons, four binary items, two latent classes
/// (generator seed 7 in the specification). Pattern counts, sorted.
fn fixture_rows() -> Vec<Vec<f64>> {
    let patterns: &[([f64; 4], usize)] = &[
        ([0.0, 0.0, 0.0, 0.0], 5),
        ([0.0, 0.0, 0.0, 1.0], 15),
        ([0.0, 0.0, 1.0, 0.0], 10),
        ([0.0, 0.0, 1.0, 1.0], 42),
        ([0.0, 1.0, 0.0, 0.0], 11),
        ([0.0, 1.0, 0.0, 1.0], 10),
        ([0.0, 1.0, 1.0, 0.0], 10),
        ([0.0, 1.0, 1.0, 1.0], 11),
        ([1.0, 0.0, 0.0, 0.0], 12),
        ([1.0, 0.0, 0.0, 1.0], 7),
        ([1.0, 0.0, 1.0, 0.0], 8),
        ([1.0, 0.0, 1.0, 1.0], 7),
        ([1.0, 1.0, 0.0, 0.0], 22),
        ([1.0, 1.0, 0.0, 1.0], 12),
        ([1.0, 1.0, 1.0, 0.0], 11),
        ([1.0, 1.0, 1.0, 1.0], 7),
    ];
    let mut rows = Vec::new();
    for (pattern, count) in patterns {
        for _ in 0..*count {
            rows.push(pattern.to_vec());
        }
    }
    rows
}

fn fixture_dataset() -> stat_data::Dataset {
    let rows = fixture_rows();
    let a: Vec<f64> = rows.iter().map(|row| row[0]).collect();
    let b: Vec<f64> = rows.iter().map(|row| row[1]).collect();
    let c: Vec<f64> = rows.iter().map(|row| row[2]).collect();
    let d: Vec<f64> = rows.iter().map(|row| row[3]).collect();
    dataset(
        DatasetBuilder::new()
            .numeric("a", &a)
            .numeric("b", &b)
            .numeric("c", &c)
            .numeric("d", &d),
    )
}

fn lca_request() -> MethodRequest {
    MethodRequest::new(LCA_URI, "ds-1").with_role("items", &["a", "b", "c", "d"])
}

#[test]
fn kernel_two_class_simulated() {
    let rows = fixture_rows();
    assert_eq!(rows.len(), 200);
    let fit = latent_class(&rows, 2).expect("the fixture fits");
    assert!(fit.converged);
    assert_close(fit.log_likelihood, -521.8439628226902, 1e-9);
    assert!(fit.prevalence[0] > fit.prevalence[1]);
    assert!((fit.prevalence[0] - 0.6136745351618265).abs() < 1e-5);
    assert!((fit.prevalence[1] - 0.3863254648381736).abs() < 1e-5);
    let anchor_theta = [
        [0.6521845455191614, 0.6603247324362602, 0.37391163043057696, 0.358725510861815],
        [0.07706184266489449, 0.167670869932051, 0.7779449747890865, 0.8667802652135679],
    ];
    for (class_theta, class_anchor) in fit.theta.iter().zip(&anchor_theta) {
        for (item_theta, expected) in class_theta.iter().zip(class_anchor) {
            assert!((item_theta[1] - expected).abs() < 1e-5, "{item_theta:?}");
            assert!((item_theta[0] + item_theta[1] - 1.0).abs() < 1e-9);
        }
    }
    // Rows come in sorted-pattern blocks: row 0 is (0,0,0,0), row 148 is
    // (1,1,0,0), row 193 is (1,1,1,1).
    assert!((fit.posteriors[0][0] - 0.768289957980927).abs() < 1e-5);
    assert!((fit.posteriors[148][0] - 0.9986102721102668).abs() < 1e-5);
    assert!((fit.posteriors[193][0] - 0.9132808190143058).abs() < 1e-5);
}

#[test]
fn kernel_one_class_is_marginals() {
    let fit = latent_class(&fixture_rows(), 1).expect("one class fits");
    assert!(fit.converged);
    assert_close(fit.log_likelihood, -550.6184063733067, 1e-9);
    assert_eq!(fit.prevalence, vec![1.0]);
    // Item a is 1 in 86 of 200 rows; item d in 111 of 200.
    assert!((fit.theta[0][0][1] - 0.43).abs() < 1e-12);
    assert!((fit.theta[0][3][1] - 0.555).abs() < 1e-12);
}

#[test]
fn kernel_rejects_bad_rows() {
    let rows = fixture_rows();
    assert!(latent_class(&rows, 0).is_none());
    assert!(latent_class(&[], 2).is_none());
    // A constant item carries no class information.
    assert!(latent_class(&[vec![0.0, 1.0], vec![1.0, 1.0]], 2).is_none());
    // A missing intermediate category leaves a probability unidentified.
    assert!(latent_class(&[vec![0.0, 0.0], vec![2.0, 1.0], vec![0.0, 2.0]], 2).is_none());
    // Codes must be non-negative integers.
    assert!(latent_class(&[vec![0.5, 0.0], vec![1.0, 1.0]], 2).is_none());
    assert!(latent_class(&[vec![-1.0, 0.0], vec![1.0, 1.0]], 2).is_none());
}

#[test]
fn method_two_class_simulated() {
    let output = run(&fixture_dataset(), &lca_request());
    assert_eq!(cell(&output, "cases", "n", 0), 200.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 0.0);
    assert_eq!(cell(&output, "summary", "persons", 0), 200.0);
    assert_eq!(cell(&output, "summary", "items", 0), 4.0);
    assert_eq!(cell(&output, "summary", "classes", 0), 2.0);
    assert_close(
        cell(&output, "summary", "log_likelihood", 0),
        -521.8439628226902,
        1e-9,
    );
    let proportions = numbers(table(&output, "prevalence"), "proportion");
    assert_eq!(proportions.len(), 2);
    assert!((proportions[0] - 0.6136745351618265).abs() < 1e-5);
    assert!((proportions[1] - 0.3863254648381736).abs() < 1e-5);
    assert!((proportions.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let probabilities = numbers(table(&output, "item_probabilities"), "probability");
    assert_eq!(probabilities.len(), 32);
    for pair in probabilities.as_chunks::<2>().0 {
        assert!((pair[0] + pair[1] - 1.0).abs() < 1e-9);
    }
    // Person rows follow sorted-pattern blocks of the fixture.
    assert_eq!(cell(&output, "persons", "class", 0), 1.0);
    assert!((cell(&output, "persons", "posterior", 0) - 0.768289957980927).abs() < 1e-5);
    assert_eq!(cell(&output, "persons", "class", 148), 1.0);
    assert!((cell(&output, "persons", "posterior", 148) - 0.9986102721102668).abs() < 1e-5);
}

#[test]
fn method_one_class_option() {
    let request = lca_request().with_option("classes", 1);
    let output = run(&fixture_dataset(), &request);
    assert_eq!(cell(&output, "summary", "classes", 0), 1.0);
    assert_close(
        cell(&output, "summary", "log_likelihood", 0),
        -550.6184063733067,
        1e-9,
    );
    assert_eq!(numbers(table(&output, "prevalence"), "proportion"), vec![1.0]);
}

#[test]
fn method_undefined_constant_item() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[0.0, 1.0, 0.0, 1.0, 1.0, 0.0])
            .numeric("b", &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
    );
    let request = MethodRequest::new(LCA_URI, "ds-1").with_role("items", &["a", "b"]);
    let output = run(&data, &request);
    assert_eq!(cell(&output, "cases", "n", 0), 6.0);
    assert!(cell(&output, "summary", "log_likelihood", 0).is_nan());
    assert!(
        numbers(table(&output, "prevalence"), "proportion")
            .iter()
            .all(|value| value.is_nan())
    );
    assert!(
        numbers(table(&output, "persons"), "posterior")
            .iter()
            .all(|value| value.is_nan())
    );
}

#[test]
fn validation_rejects_zero_classes_and_duplicates() {
    let data = fixture_dataset();
    let zero = lca_request().with_option("classes", 0);
    assert!(!issues(&data, &zero).is_empty());
    let duplicate = MethodRequest::new(LCA_URI, "ds-1").with_role("items", &["a", "a"]);
    assert!(!issues(&data, &duplicate).is_empty());
}
