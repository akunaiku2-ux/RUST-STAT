//! Formulas and design matrices: values of patsy and mpmath, and definitions on random data.

use proptest::prelude::*;
use serde_json::Value;
use stat_linalg::{Matrix, PivotedQr};
use stat_model::{Contrast, Data, Design, DesignBuilder, DesignError, Formula, WeightKind};

fn reference() -> Value {
    serde_json::from_str(include_str!("../design.json")).unwrap()
}

fn numbers(value: &Value) -> Vec<f64> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect()
}

/// Categories by name, as they come from the data engine: sorted levels and codes.
fn encode(value: &Value) -> (Vec<Option<usize>>, Vec<String>) {
    let texts: Vec<&str> = value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let mut levels: Vec<String> = texts.iter().map(ToString::to_string).collect();
    levels.sort();
    levels.dedup();
    let codes = texts
        .iter()
        .map(|t| levels.iter().position(|l| l == t))
        .collect();
    (codes, levels)
}

#[track_caller]
fn assert_columns(matrix: &Matrix, expected: &Value, tolerance: f64, what: &str) {
    let expected = expected.as_array().unwrap();
    if matrix.columns() != expected.len() {
        println!("error: {what}: {} {}", matrix.columns(), expected.len());
        return;
    }
    for (j, column) in expected.iter().enumerate() {
        for (i, (a, e)) in matrix.column(j).iter().zip(numbers(column)).enumerate() {
            if (a - e).abs() > tolerance * e.abs().max(1.0) {
                println!("error: {what}, column {j} row {i}: {a} instead of {e}");
                break;
            }
        }
    }
}

#[test]
fn designs_as_in_patsy() {
    let json = reference();
    let (a, b, k) = (encode(&json["a"]), encode(&json["b"]), encode(&json["k"]));
    let (x, z) = (numbers(&json["x"]), numbers(&json["z"]));
    let data = (Data::new().categories("a", &a.0, &a.1))
        .and_then(|d| d.categories("b", &b.0, &b.1))
        .and_then(|d| d.categories("k", &k.0, &k.1))
        .and_then(|d| d.numeric("x", &x))
        .and_then(|d| d.numeric("z", &z))
        .unwrap();
    for case in json["designs"].as_array().unwrap() {
        let text = case["formula"].as_str().unwrap();
        let contrast = match case["contrast"].as_str().unwrap() {
            "Sum" => Contrast::Sum,
            _ => Contrast::Treatment { reference: None },
        };
        let formula = Formula::parse(text).unwrap();
        let builder = DesignBuilder::new(&formula, &data).default_contrast(contrast);
        let design = builder.build().unwrap();
        assert_columns(design.matrix(), &case["columns"], 1e-13, text);
    }
    for case in json["bsplines"].as_array().unwrap() {
        let count = case["columns"].as_u64().unwrap();
        let formula = Formula::parse(&format!("0 + bs(x, {count})")).unwrap();
        let design = DesignBuilder::new(&formula, &data).build().unwrap();
        assert_columns(design.matrix(), &case["values"], 1e-13, "B-spline");
    }
    panic!();
}

/// One observation per category shows the contrast matrix.
#[test]
fn contrasts_as_in_patsy() {
    let json = reference();
    let formula = Formula::parse("g").unwrap();
    for (name, contrast) in [
        ("treatment", Contrast::Treatment { reference: None }),
        ("sum", Contrast::Sum),
        ("helmert", Contrast::Helmert),
        ("difference", Contrast::Difference),
        ("polynomial", Contrast::Polynomial { scores: None }),
    ] {
        for (i, expected) in json["contrasts"][name]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let k = i + 2;
            let levels: Vec<String> = (0..k).map(|l| l.to_string()).collect();
            let codes: Vec<Option<usize>> = (0..k).map(Some).collect();
            let data = Data::new().categories("g", &codes, &levels).unwrap();
            let builder = DesignBuilder::new(&formula, &data).contrast("g", contrast.clone());
            let design = builder.build().unwrap();
            for (row, expected) in expected.as_array().unwrap().iter().enumerate() {
                for (j, e) in numbers(expected).iter().enumerate() {
                    let a = design.matrix()[(row, j + 1)];
                    assert!(
                        (a - e).abs() <= 1e-14,
                        "{name}, {k} levels: {a} instead of {e}"
                    );
                }
            }
        }
    }
}

#[test]
fn polynomials_and_splines() {
    let json = reference();
    let years = numbers(&json["years"]);
    let formula = Formula::parse("poly(year, 6) - 1").unwrap();
    let data = Data::new().numeric("year", &years).unwrap();
    let design = DesignBuilder::new(&formula, &data).build().unwrap();
    assert_columns(design.matrix(), &json["polynomials"], 1e-12, "polynomial");

    let points = numbers(&json["points"]);
    let formula = Formula::parse("rcs(x, 5)").unwrap();
    let data = Data::new().numeric("x", &points).unwrap();
    let builder = DesignBuilder::new(&formula, &data).knots("x", numbers(&json["knots"]));
    let design = builder.build().unwrap();
    assert_eq!(design.matrix().column(1), points);
    for (i, expected) in json["restricted"].as_array().unwrap().iter().enumerate() {
        for (j, e) in numbers(expected).iter().enumerate() {
            let a = design.matrix()[(i, j + 2)];
            assert!(
                (a - e).abs() <= 1e-13 * e.abs(),
                "{}: {a} instead of {e}",
                points[i]
            );
        }
    }
}

/// 1 to 99: position (n + 1) p = 100 p is the percentile itself.
#[test]
fn default_knots() {
    let x: Vec<f64> = (1..100).map(f64::from).collect();
    let data = Data::new().numeric("x", &x).unwrap();
    let knots = |count: usize, data: &Data| {
        let formula = Formula::parse(&format!("rcs(x, {count})")).unwrap();
        let design = DesignBuilder::new(&formula, data).build()?;
        Ok::<_, DesignError>(design.knots(0).unwrap().to_vec())
    };
    let close = |a: Vec<f64>, e: &[f64]| a.iter().zip(e).all(|(a, e)| (a - e).abs() < 1e-12);
    assert!(close(
        knots(5, &data).unwrap(),
        &[5.0, 27.5, 50.0, 72.5, 95.0]
    ));
    // 2.5 is below the fifth value, 97.5 above the fifth largest one.
    let seven = knots(7, &data).unwrap();
    assert!(close(seven, &[5.0, 18.33, 34.17, 50.0, 65.83, 81.67, 95.0]));
    assert!(knots(8, &data).is_err() && knots(2, &data).is_err());
    let few = [1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 3.0];
    assert!(knots(3, &Data::new().numeric("x", &few).unwrap()).is_err());
}

fn names(text: &str) -> Vec<String> {
    Formula::parse(text).unwrap().term_names()
}

#[test]
fn formula_language() {
    assert_eq!(names("a*b*c - a:b:c"), names("(a + b + c)^2"));
    assert_eq!(names("(a + b + c)**9"), names("a * b * c"));
    assert_eq!(names("a/b/c"), ["a", "a:b", "a:b:c"]);
    assert_eq!(names("(a + b)/c"), ["a", "b", "a:b:c"]);
    assert_eq!(names("a:a + b:a + a:b"), ["a", "b:a"]);
    assert_eq!(names("b + a:b"), ["b", "a:b"]);
    assert_eq!(names("a:b + c - b:a"), ["c"]);
    assert_eq!(names("a:b + c"), ["c", "a:b"]);
    assert_eq!(names("a + b - a"), ["b"]);
    assert_eq!(
        names("`body mass` + `a``b` + umur_2 + usia.é"),
        ["body mass", "a`b", "umur_2", "usia.é"]
    );
    assert_eq!(
        names("bs(x, 4):factor(g) + rcs(x,3)"),
        ["rcs(x, 3)", "bs(x, 4):factor(g)"]
    );
    let intercept = |text: &str| Formula::parse(text).unwrap().intercept();
    assert!(intercept("a") && intercept("1 + a") && intercept("0 + a + 1") && intercept("y ~ 1"));
    assert!(!intercept("a - 1") && !intercept("0 + a") && !intercept("- 1 + a"));
    assert!(intercept("a:(1 + b)") && names("a:(1 + b)") == ["a", "a:b"]);
    assert_eq!(Formula::parse("~ a").unwrap().response(), None);
}

#[test]
fn formula_errors() {
    let position = |text: &str| match Formula::parse(text) {
        Err(DesignError::Syntax { position, .. }) => position,
        other => panic!("{text}: {other:?}"),
    };
    for (text, expected) in [
        ("", 0),
        ("y ~", 3),
        ("a + ", 4),
        ("a b", 2),
        ("a ~ b ~ c", 2),
        ("y + z ~ a", 2),
        ("(a + b", 6),
        ("a + b)", 5),
        ("a ^ b", 4),
        ("a ^ 0", 4),
        ("a : 0", 4),
        ("a + 2", 4),
        ("a - 0", 4),
        ("log(x)", 0),
        ("poly(x)", 6),
        ("poly(x, y)", 8),
        ("poly(x, 2.5)", 8),
        ("`a", 0),
        ("a + é & b", 6),
        ("2x", 0),
        ("99999999999999999999999", 0),
    ] {
        assert_eq!(position(text), expected, "{text}");
    }
    let deep = format!("{}a{}", "(".repeat(100_000), ")".repeat(100_000));
    position(&deep);
    let many: Vec<String> = (0..30).map(|i| format!("x{i}")).collect();
    position(&many.join(" * "));
}

#[test]
fn rows_weights_and_categories() {
    let x = [1.0, f64::NAN, 3.0, 4.0, 5.0, 6.0, 7.0];
    let g = [Some(0), Some(0), None, Some(1), Some(2), Some(0), Some(1)];
    let y = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
    let w = [1.0, 1.0, 1.0, 2.0, 0.0, 3.0, f64::NAN];
    let levels = ["a", "b", "c"].map(String::from);
    let data = (Data::new().numeric("x", &x))
        .and_then(|d| d.numeric("y", &y))
        .and_then(|d| d.categories("g", &g, &levels))
        .unwrap();
    let formula = Formula::parse("y ~ x + g").unwrap();
    let build = |w: &[f64]| {
        DesignBuilder::new(&formula, &data)
            .weights(w, WeightKind::Frequency)
            .build()
    };
    let design = build(&w).unwrap();
    assert_eq!(design.rows(), [0, 3, 5]);
    assert_eq!((design.missing(), design.without_weight()), (3, 1));
    assert_eq!(design.weights(), Some([1.0, 2.0, 3.0].as_slice()));
    assert_eq!(design.response(), Some([1.0, 4.0, 6.0].as_slice()));
    assert_eq!(
        design.unused_categories(),
        [("g".to_string(), "c".to_string())]
    );
    assert_eq!(design.categories(1).unwrap(), &levels[..2]);
    assert_eq!(build(&[0.0; 7]).unwrap_err(), DesignError::NoRows);
    assert!(build(&[1.0; 6]).is_err() && build(&[f64::INFINITY; 7]).is_err());
}

#[test]
fn new_observations() {
    let x: Vec<f64> = (0..12).map(f64::from).collect();
    let g: Vec<f64> = (0..12).map(|i| f64::from(i % 3)).collect();
    let data = Data::new()
        .numeric("x", &x)
        .unwrap()
        .numeric("g", &g)
        .unwrap();
    let formula = Formula::parse("factor(g) * x").unwrap();
    let reference = Contrast::Treatment {
        reference: Some("1".to_string()),
    };
    let builder = DesignBuilder::new(&formula, &data).contrast("g", reference);
    let design = builder.build().unwrap();
    let names: Vec<&str> = design.columns().iter().map(|c| c.name.as_str()).collect();
    let expected = [
        "Intercept",
        "factor(g)[T.0]",
        "factor(g)[T.2]",
        "x",
        "factor(g)[T.0]:x",
        "factor(g)[T.2]:x",
    ];
    assert_eq!(names, expected);
    let new =
        |x: &[f64], g: &[f64]| design.matrix_for(&Data::new().numeric("x", x)?.numeric("g", g)?);
    let matrix = new(&[10.0, f64::NAN], &[2.0, 1.0]).unwrap();
    assert_eq!(
        (0..6).map(|j| matrix[(0, j)]).collect::<Vec<_>>(),
        [1.0, 0.0, 1.0, 10.0, 0.0, 10.0]
    );
    assert!((0..6).all(|j| matrix[(1, j)].is_nan()));
    assert!(matches!(
        new(&[1.0], &[3.0]),
        Err(DesignError::UnknownCategory { .. })
    ));
    assert!(matches!(
        new(&[f64::INFINITY], &[1.0]),
        Err(DesignError::NotFinite { .. })
    ));

    let formula = Formula::parse("bs(x, 5)").unwrap();
    let spline = DesignBuilder::new(&formula, &data).build().unwrap();
    let outside = [3.0, 11.5];
    let error = spline.matrix_for(&Data::new().numeric("x", &outside).unwrap());
    assert!(matches!(
        error,
        Err(DesignError::OutsideRange { row: 1, .. })
    ));
}

#[test]
fn unusable_variables() {
    let levels = ["a".to_string(), "b".to_string()];
    let g = [Some(0), Some(1), Some(0)];
    let one = [Some(0), Some(0), None];
    let x = [1.0, 2.0, 1.0];
    let data = (Data::new().numeric("x", &x))
        .and_then(|d| d.categories("g", &g, &levels))
        .and_then(|d| d.categories("one", &one, &levels))
        .unwrap();
    let build = |text: &str| {
        let formula = Formula::parse(text).unwrap();
        DesignBuilder::new(&formula, &data).build().unwrap_err()
    };
    assert_eq!(build("q"), DesignError::UnknownVariable("q".to_string()));
    assert_eq!(build("one"), DesignError::OneCategory("one".to_string()));
    assert_eq!(
        build("poly(g, 1)"),
        DesignError::NotNumeric("g".to_string())
    );
    assert!(matches!(
        build("poly(x, 2)"),
        DesignError::InvalidBasis { .. }
    ));
    assert!(matches!(
        build("poly(x, 0)"),
        DesignError::InvalidBasis { .. }
    ));
    assert!(matches!(
        build("rcs(x, 3)"),
        DesignError::InvalidBasis { .. }
    ));
    assert!(matches!(
        build("bs(x, 2)"),
        DesignError::InvalidBasis { .. }
    ));

    let formula = Formula::parse("g").unwrap();
    let with = |contrast: Contrast| {
        DesignBuilder::new(&formula, &data)
            .contrast("g", contrast)
            .build()
            .is_err()
    };
    assert!(with(Contrast::Custom(
        Matrix::from_rows(2, 1, &[1.0, 1.0]).unwrap()
    )));
    assert!(with(Contrast::Custom(Matrix::identity(2))));
    assert!(!with(Contrast::Custom(
        Matrix::from_rows(2, 1, &[0.0, 3.0]).unwrap()
    )));
    assert!(with(Contrast::Polynomial {
        scores: Some(vec![1.0, 1.0])
    }));
    let reference = Some("c".to_string());
    assert!(with(Contrast::Treatment { reference }));
    assert!(
        Data::new()
            .numeric("x", &x)
            .unwrap()
            .numeric("y", &x[..2])
            .is_err()
    );
    assert!(Data::new().categories("g", &[Some(2)], &levels).is_err());
}

fn rank(matrix: &Matrix) -> usize {
    PivotedQr::new(matrix).unwrap().rank()
}

fn beside(a: &Matrix, b: &Matrix) -> Matrix {
    Matrix::from_fn(a.rows(), a.columns() + b.columns(), |i, j| {
        if j < a.columns() {
            a[(i, j)]
        } else {
            b[(i, j - a.columns())]
        }
    })
}

/// Three factors in all combinations, twice, then random cells, and a covariate.
fn layout() -> impl Strategy<Value = (Vec<[usize; 3]>, Vec<f64>)> {
    let extra = prop::collection::vec((0..3_usize, 0..2_usize, 0..2_usize), 0..12);
    (extra, prop::collection::vec(-5.0..5.0_f64, 36)).prop_map(|(extra, x)| {
        let mut cells: Vec<[usize; 3]> = (0..24).map(|i| [i % 3, i / 3 % 2, i / 6 % 2]).collect();
        cells.extend(extra.into_iter().map(|(a, b, c)| [a, b, c]));
        let x = x[..cells.len()].to_vec();
        (cells, x)
    })
}

const TERMS: [&str; 14] = [
    "a", "b", "c", "x", "a:b", "a:c", "b:c", "a:b:c", "a:x", "b:x", "c:x", "a:b:x", "b:c:x",
    "x:a:c",
];

fn build(formula: &Formula, cells: &[[usize; 3]], x: &[f64], contrast: Contrast) -> Design {
    let levels = ["1", "2", "3"].map(String::from);
    let codes = |f: usize| cells.iter().map(|c| Some(c[f])).collect::<Vec<_>>();
    let (a, b, c) = (codes(0), codes(1), codes(2));
    let data = (Data::new().categories("a", &a, &levels))
        .and_then(|d| d.categories("b", &b, &levels[..2]))
        .and_then(|d| d.categories("c", &c, &levels[..2]))
        .and_then(|d| d.numeric("x", x))
        .unwrap();
    DesignBuilder::new(formula, &data)
        .default_contrast(contrast)
        .build()
        .unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 20_000, max_global_rejects: 1_000_000, ..ProptestConfig::default() })]

    /// Full rank, and every term with one column per cell lies in the space of the design.
    #[test]
    fn space_of_a_formula(
        (cells, x) in layout(),
        chosen in prop::sample::subsequence(TERMS.to_vec(), 1..6),
        intercept in any::<bool>(),
        kind in 0..5_usize,
    ) {
        let contrast = [
            Contrast::Treatment { reference: Some("2".to_string()) },
            Contrast::Sum,
            Contrast::Helmert,
            Contrast::Difference,
            Contrast::Polynomial { scores: None },
        ][kind].clone();
        let text = format!("{} {}", chosen.join(" + "), if intercept { "" } else { "- 1" });
        let formula = Formula::parse(&text).unwrap();
        let design = build(&formula, &cells, &x, contrast);
        let columns = design.matrix().columns();
        // Every cell has two observations with different values of x.
        prop_assume!((0..12).all(|i| (x[i] - x[i + 12]).abs() > 0.1));
        prop_assert_eq!(rank(design.matrix()), columns, "{}", text);
        for (term, column) in design.terms().iter().zip(&chosen).map(|(t, _)| (t, &t.name)) {
            let factors: Vec<&str> = column.split(':').collect();
            let cell = |row: usize| {
                let digit = |name: &str, f: usize| if factors.contains(&name) { cells[row][f] } else { 0 };
                digit("a", 0) + 3 * digit("b", 1) + 6 * digit("c", 2)
            };
            let all = Matrix::from_fn(cells.len(), 12, |i, j| {
                let value = if factors.contains(&"x") { x[i] } else { 1.0 };
                if cell(i) == j { value } else { 0.0 }
            });
            let used: Vec<usize> =
                (0..12).filter(|&j| all.column(j).iter().any(|v| *v != 0.0)).collect();
            let all = Matrix::from_fn(cells.len(), used.len(), |i, j| all[(i, used[j])]);
            prop_assert_eq!(rank(&beside(design.matrix(), &all)), columns, "{}", text);
            prop_assert_eq!(term.empty_cells, 0);
        }
        // The columns of the terms cover the matrix without gaps.
        let mut next = usize::from(intercept);
        for term in design.terms() {
            prop_assert_eq!(term.columns.start, next);
            next = term.columns.end;
        }
        prop_assert_eq!(next, columns);
    }

    #[test]
    fn frequencies_are_repeated_rows(
        rows in prop::collection::vec((-20..20_i32, 1..4_usize), 25..40),
    ) {
        let x: Vec<f64> = rows.iter().map(|r| 0.37 * f64::from(r.0)).collect();
        let w: Vec<f64> = rows.iter().map(|r| r.1 as f64).collect();
        let long: Vec<f64> =
            (rows.iter().zip(&x)).flat_map(|(r, x)| std::iter::repeat_n(*x, r.1)).collect();
        let formula = Formula::parse("rcs(x, 4) + bs(x, 5) + poly(x, 3)").unwrap();
        let (data, longer) =
            (Data::new().numeric("x", &x).unwrap(), Data::new().numeric("x", &long).unwrap());
        let short = DesignBuilder::new(&formula, &data).weights(&w, WeightKind::Frequency).build();
        let repeated = DesignBuilder::new(&formula, &longer).build();
        prop_assume!(short.is_ok() || repeated.is_ok());
        let (short, repeated) = (short.unwrap(), repeated.unwrap());
        let expected = repeated.matrix_for(&data).unwrap();
        for j in 0..expected.columns() {
            for i in 0..x.len() {
                let (a, e) = (short.matrix()[(i, j)], expected[(i, j)]);
                prop_assert!((a - e).abs() <= 1e-10 * (1.0 + e.abs()), "{i} {j}: {a} {e}");
            }
        }
        // Orthonormal, and the same columns again for the same data.
        let first = expected.columns() - 3;
        for j in first..first + 3 {
            for l in first..=j {
                let (p, q) = (repeated.matrix().column(j), repeated.matrix().column(l));
                let product: f64 = p.iter().zip(q).map(|(p, q)| p * q).sum();
                prop_assert!((product - f64::from(u8::from(j == l))).abs() < 1e-12);
            }
        }
        prop_assert_eq!(&repeated.matrix_for(&longer).unwrap(), repeated.matrix());
    }

    /// Between the knots a restricted cubic spline and its slope are continuous; outside it is linear.
    #[test]
    fn spline_is_smooth(mut knots in prop::collection::vec(-10.0..10.0_f64, 3..7)) {
        knots.sort_by(f64::total_cmp);
        prop_assume!(knots.windows(2).all(|p| p[1] - p[0] > 0.2));
        let count = knots.len();
        let formula = Formula::parse(&format!("rcs(x, {count})")).unwrap();
        let h = 1e-6;
        let last = knots[count - 1];
        let mut points: Vec<f64> = knots.iter().flat_map(|k| [k - h, *k, k + h]).collect();
        points.extend([last + 1.0, last + 2.0, last + 3.0, knots[0] - 5.0]);
        let data = Data::new().numeric("x", &points).unwrap();
        let design = DesignBuilder::new(&formula, &data).knots("x", knots.clone()).build().unwrap();
        for j in 2..design.matrix().columns() {
            let value = design.matrix().column(j);
            for k in 0..count {
                let (left, middle, right) = (value[3 * k], value[3 * k + 1], value[3 * k + 2]);
                prop_assert!((right - 2.0 * middle + left).abs() < 1e-9);
            }
            let tail = &value[3 * count..];
            prop_assert!((tail[2] - 2.0 * tail[1] + tail[0]).abs() < 1e-11);
            prop_assert_eq!(tail[3], 0.0);
        }
    }

    /// No text makes the parser fail in another way than with an error.
    #[test]
    fn any_text(text in "[ab1-3~+*/:^()`, .-]{0,30}") {
        let _ = Formula::parse(&text);
    }
}

/// An unobserved combination is reported for the interaction only.
#[test]
fn empty_cells() {
    let cells = [[0, 0, 0], [1, 0, 0], [2, 0, 1], [0, 1, 0], [1, 1, 1]];
    let formula = Formula::parse("a * b").unwrap();
    let design = build(&formula, &cells, &[0.0; 5], Contrast::Sum);
    let empty: Vec<usize> = design.terms().iter().map(|t| t.empty_cells).collect();
    assert_eq!(empty, [0, 0, 1]);
    assert!(design.is_contained(0, 2) && !design.is_contained(2, 0) && !design.is_contained(0, 1));
}
