use proptest::prelude::*;
use stat_contract::{ChartKind, ErrorCode, MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_data::Dataset;
use stat_methods_basics::crossed::{
    Accuracy, Cases, Design, Factor, Model, Refusal, Source, Squares,
};
use stat_methods_basics::variation::{OneWay, Proportion, Test, noncentrality, one_way, welch};

use crate::{
    assert_close, assert_printed, charts, dataset, issues, numbers, run, table, texts, try_run,
};

const ONEWAY: &str = "general.anova.oneway";
const TWOWAY: &str = "general.anova.twoway";
const ANCOVA: &str = "general.anova.ancova";
const MANOVA: &str = "general.anova.manova";

/// NIST StRD, `SiRstv`.
const RESISTANCE: [[f64; 5]; 5] = [
    [196.3052, 196.1240, 196.1890, 196.2569, 196.3403],
    [196.3042, 196.3825, 196.1669, 196.3257, 196.0422],
    [196.1303, 196.2005, 196.2889, 196.0343, 196.1811],
    [196.2795, 196.1748, 196.1494, 196.1485, 195.9885],
    [196.2119, 196.1051, 196.1850, 196.0052, 196.2090],
];

/// NIST StRD, `AtmWtAg`: the digits after 107.868.
const SILVER: [[u32; 24]; 2] = [
    [
        1568, 1465, 1572, 1785, 1446, 1903, 1526, 1494, 1616, 1587, 1519, 1486, 1419, 1569, 1508,
        1672, 1385, 1518, 1662, 1424, 1360, 1333, 1610, 1477,
    ],
    [
        1079, 1344, 1513, 1197, 1604, 1385, 1642, 1365, 1151, 1082, 1517, 1448, 1198, 1482, 1334,
        1609, 1101, 1512, 1469, 1360, 1254, 1261, 1450, 1368,
    ],
];

/// R data set `PlantGrowth`.
const PLANTS: [[f64; 10]; 3] = [
    [4.17, 5.58, 5.18, 6.11, 4.50, 4.61, 5.17, 4.53, 5.33, 5.14],
    [4.81, 4.17, 4.41, 3.59, 5.87, 3.83, 6.03, 4.89, 4.32, 4.69],
    [6.31, 5.12, 5.54, 5.50, 5.37, 5.29, 4.92, 6.15, 5.80, 5.26],
];

/// Afifi and Azen: blood pressure of 58 patients by drug and disease.
const PATIENTS: [[&[f64]; 3]; 4] = [
    [
        &[42.0, 44.0, 36.0, 13.0, 19.0, 22.0],
        &[33.0, 26.0, 33.0, 21.0],
        &[31.0, -3.0, 25.0, 25.0, 24.0],
    ],
    [
        &[28.0, 23.0, 34.0, 42.0, 13.0],
        &[34.0, 33.0, 31.0, 36.0],
        &[3.0, 26.0, 28.0, 32.0, 4.0, 16.0],
    ],
    [
        &[1.0, 29.0, 19.0],
        &[11.0, 9.0, 7.0, 1.0, -6.0],
        &[21.0, 1.0, 9.0, 3.0],
    ],
    [
        &[24.0, 9.0, 22.0, -2.0, 15.0],
        &[27.0, 12.0, 12.0, -5.0, 16.0, 15.0],
        &[22.0, 7.0, 25.0, 5.0, 12.0],
    ],
];

/// Field: libido of participants and of their partners, for three doses.
const DOSES: [(&[f64], &[f64]); 3] = [
    (
        &[3.0, 2.0, 5.0, 2.0, 2.0, 2.0, 7.0, 2.0, 4.0],
        &[5.0, 2.0, 6.0, 2.0, 3.0, 3.0, 7.0, 4.0, 5.0],
    ),
    (
        &[7.0, 5.0, 3.0, 4.0, 4.0, 7.0, 5.0, 4.0],
        &[10.0, 8.0, 6.0, 7.0, 7.0, 11.0, 9.0, 7.0],
    ),
    (
        &[
            9.0, 2.0, 6.0, 3.0, 4.0, 4.0, 4.0, 6.0, 4.0, 6.0, 2.0, 8.0, 5.0,
        ],
        &[
            2.0, 3.0, 5.0, 4.0, 3.0, 3.0, 2.0, 0.0, 1.0, 3.0, 0.0, 1.0, 0.0,
        ],
    ),
];

/// Box (1950): wear of 24 coated fabrics after 1000, 2000 and 3000 revolutions. The proportion of
/// filler changes from row to row, the other two factors every six rows.
const FABRICS: [[f64; 3]; 24] = [
    [194.0, 192.0, 141.0],
    [233.0, 217.0, 171.0],
    [265.0, 252.0, 207.0],
    [208.0, 188.0, 165.0],
    [241.0, 222.0, 201.0],
    [269.0, 283.0, 191.0],
    [239.0, 127.0, 90.0],
    [224.0, 123.0, 79.0],
    [243.0, 117.0, 100.0],
    [187.0, 105.0, 85.0],
    [243.0, 123.0, 110.0],
    [226.0, 125.0, 75.0],
    [155.0, 169.0, 151.0],
    [198.0, 187.0, 176.0],
    [235.0, 225.0, 166.0],
    [173.0, 152.0, 141.0],
    [177.0, 196.0, 167.0],
    [229.0, 270.0, 183.0],
    [137.0, 82.0, 77.0],
    [129.0, 94.0, 78.0],
    [155.0, 76.0, 92.0],
    [160.0, 82.0, 83.0],
    [98.0, 89.0, 48.0],
    [132.0, 105.0, 67.0],
];

/// SAS: three measures of 13 pots from three places.
const POTTERY: [[f64; 3]; 13] = [
    [2.068, 2.070, 1.580],
    [2.068, 2.074, 1.602],
    [2.090, 2.090, 1.613],
    [2.097, 2.093, 1.613],
    [2.117, 2.125, 1.663],
    [2.140, 2.146, 1.681],
    [2.045, 2.054, 1.580],
    [2.076, 2.088, 1.602],
    [2.090, 2.093, 1.643],
    [2.111, 2.114, 1.643],
    [2.093, 2.098, 1.653],
    [2.100, 2.106, 1.623],
    [2.104, 2.101, 1.653],
];

fn plain(groups: &[Vec<f64>]) -> OneWay {
    let groups: Vec<(&[f64], Option<&[f64]>)> =
        groups.iter().map(|x| (x.as_slice(), None)).collect();
    one_way(&groups)
}

/// Groups as the variables `x` and `g`, with codes from 1.
fn grouped(groups: &[&[f64]]) -> DatasetBuilder {
    let codes = groups.iter().enumerate();
    let codes: Vec<f64> = codes
        .flat_map(|(i, x)| vec![i as f64 + 1.0; x.len()])
        .collect();
    DatasetBuilder::new()
        .numeric("x", &groups.concat())
        .numeric("g", &codes)
}

fn oneway() -> MethodRequest {
    MethodRequest::new(ONEWAY, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
}

/// The rows (value, drug, disease) of the patients.
fn patients() -> Vec<(f64, usize, usize)> {
    let mut rows = Vec::new();
    for (drug, line) in PATIENTS.iter().enumerate() {
        for (disease, cell) in line.iter().enumerate() {
            rows.extend(cell.iter().map(|&x| (x, drug, disease)));
        }
    }
    rows
}

fn two_factors(rows: &[(f64, usize, usize)]) -> DatasetBuilder {
    let pick =
        |value: fn(&(f64, usize, usize)) -> f64| -> Vec<f64> { rows.iter().map(value).collect() };
    DatasetBuilder::new()
        .numeric("y", &pick(|row| row.0))
        .numeric("drug", &pick(|row| row.1 as f64))
        .numeric("disease", &pick(|row| row.2 as f64))
}

fn twoway() -> MethodRequest {
    MethodRequest::new(TWOWAY, "ds-1")
        .with_role("variables", &["y"])
        .with_role("group", &["drug"])
        .with_role("second_group", &["disease"])
}

fn fit(cases: &Cases, design: Design) -> Result<Model, Refusal> {
    Model::new(cases, design, || Ok::<(), ()>(())).expect("never stopped")
}

const INTERACTION: Design = Design {
    interaction: true,
    slopes: None,
};

fn squares_of(model: &Model, source: Source, squares: Squares) -> f64 {
    let effect = model.term(source, squares).expect("in the model");
    effect.expect("finite").sum_of_squares(0)
}

#[test]
fn certified_one_way_tables() {
    let table = plain(&RESISTANCE.map(|x| x.to_vec()));
    assert_close(table.between, 5.114_626_16e-2, 1e-10);
    assert_close(table.within, 2.166_365_6e-1, 1e-10);
    assert_close(table.test().f, 1.180_462_374_402_55, 1e-10);
    assert_eq!((table.df1, table.df2), (4.0, 20.0));

    let silver = SILVER.map(|x| {
        let digits = x.iter();
        digits
            .map(|&x| format!("107.868{x:04}").parse::<f64>().expect("a number"))
            .collect::<Vec<f64>>()
    });
    let table = plain(&silver);
    assert_close(table.between, 3.638_341_875e-9, 1e-10);
    assert_close(table.within, 1.049_517_291_666_67e-8, 1e-10);
    assert_close(table.test().f, 15.946_733_567_793, 1e-10);
}

/// NIST StRD, `SmLs01` and `SmLs07`: 13 equal leading digits. For the second the expected values are
/// exact for the nearest binary numbers, whose sums of squares differ from the certified ones.
#[test]
fn many_equal_leading_digits() {
    let groups = |offset: &str| -> Vec<Vec<f64>> {
        [4, 3, 5, 3, 5, 3, 5, 3, 5]
            .iter()
            .map(|&centre: &i32| {
                let steps = std::iter::once(0).chain([-1, 1].into_iter().cycle().take(20));
                steps
                    .map(|step| format!("{offset}.{}", centre + step))
                    .map(|text| text.parse().expect("a number"))
                    .collect()
            })
            .collect()
    };
    let table = plain(&groups("1"));
    assert_close(table.between, 1.68, 1e-10);
    assert_close(table.within, 1.80, 1e-10);
    assert_close(table.test().f, 21.0, 1e-10);
    let table = plain(&groups("1000000000000"));
    assert_close(table.between, 1.680_156_269_401_469_6, 1e-10);
    assert_close(table.within, 1.800_097_837_334_587_5, 1e-10);
    assert_close(table.test().f, 21.000_811_887_818_77, 1e-10);
}

/// Stata, `esizei`; SPSS output for three groups of five (Newsom).
#[test]
fn published_effect_sizes() {
    let size = |f, df1: f64, df2: f64| Proportion::new(Test::new(f, df1, df2), df1 + df2 + 1.0);
    let first = size(4.2317, 4.0, 50.0);
    assert_printed(first.eta(), "0.2529151");
    assert_printed(first.epsilon(), "0.1931483");
    assert_printed(first.omega(), "0.1903049");
    let (lower, upper) = first.limits(0.1);
    assert_printed(lower, "0.0521585");
    assert_printed(upper, "0.3603621");
    let second = size(4.55, 3.0, 185.0);
    let (lower, upper) = second.limits(0.05);
    for (value, printed) in [
        (second.eta(), "0.0687138"),
        (lower, "0.0079234"),
        (upper, "0.1364187"),
        (second.epsilon(), "0.0536119"),
        (second.omega(), "0.0533434"),
    ] {
        assert_printed(value, printed);
    }

    let third = size(15.0 / (22.0 / 12.0), 2.0, 12.0);
    let (lower, upper) = third.limits(0.05);
    for (value, printed) in [
        (third.eta(), "0.577"),
        (lower, "0.087"),
        (upper, "0.734"),
        (third.epsilon(), "0.506"),
        (third.epsilon_of(lower), "-0.066"),
        (third.epsilon_of(upper), "0.690"),
        (third.omega(), "0.489"),
        (third.omega_of(lower), "-0.061"),
        (third.omega_of(upper), "0.675"),
    ] {
        assert_printed(value, printed);
    }
    let unequal = welch(&[(5.0, 6.0, 4.0), (5.0, 9.0, 1.0), (5.0, 6.0, 0.5)]).expect("a test");
    assert_printed(unequal.f, "14.259");
    assert_printed(unequal.df2, "7.211");
    assert_printed(unequal.p, "0.003");
}

/// R, `aov` and `oneway.test` for `PlantGrowth`.
#[test]
fn one_way_method() {
    let groups: Vec<&[f64]> = PLANTS.iter().map(|x| x.as_slice()).collect();
    let data = dataset(grouped(&groups));
    let result = run(&data, &oneway());
    let anova = table(&result, "anova");
    assert_eq!(numbers(anova, "df"), [2.0, 27.0, 29.0]);
    assert_printed(numbers(anova, "f")[0], "4.846");
    assert_printed(numbers(anova, "p")[0], "0.0159");
    let welch = table(&result, "welch");
    assert_printed(numbers(welch, "f")[0], "5.181");
    assert_printed(numbers(welch, "df2")[0], "17.13");
    assert_printed(numbers(welch, "p")[0], "0.01739");

    let effects = table(&result, "effects");
    let (lower, upper) = (numbers(effects, "ci_lower"), numbers(effects, "ci_upper"));
    assert!(lower[0] == lower[2] && upper[0] == upper[2]);
    assert!(lower[0] > 0.0 && upper[0] < 1.0);
    assert_eq!(charts(&result)[0].chart_kind, ChartKind::Generic);

    let spss = run(&data, &oneway().with_profile(Profile::Spss));
    let effects = table(&spss, "effects");
    assert!(numbers(effects, "ci_lower")[1] < 0.0);
    assert!(!format!("{:?}", spss.blocks).contains("welch"));
}

#[test]
fn one_way_without_a_test() {
    let constant = dataset(grouped(&[&[1.1, 1.1], &[2.3, 2.3, 2.3]]));
    let result = run(&constant, &oneway());
    let anova = table(&result, "anova");
    assert_eq!(numbers(anova, "ss")[1], 0.0);
    assert!(numbers(anova, "f")[0].is_nan());
    assert!(numbers(table(&result, "welch"), "f")[0].is_nan());
    let single = dataset(grouped(&[&[1.0], &[2.0]]));
    assert!(numbers(table(&run(&single, &oneway()), "anova"), "p")[0].is_nan());
    let one = dataset(grouped(&[&[1.0, 2.0]]));
    assert_eq!(issues(&one, &oneway()), ["E_NOT_ENOUGH_OBS"]);
}

/// The Stata and SAS manuals.
#[test]
fn unbalanced_two_way_table() {
    let data = dataset(two_factors(&patients()));
    for (kind, printed) in [
        ("type_1", ["3133.238506", "418.833741", "707.266259"]),
        ("type_2", ["3063.432863", "418.833741", "707.266259"]),
        ("type_3", ["2997.471860", "415.873046", "707.266259"]),
    ] {
        let result = run(&data, &twoway().with_option("sum_of_squares", kind));
        let effects = table(&result, "effects");
        let ss = numbers(effects, "ss");
        for (value, printed) in ss[1..4].iter().zip(printed) {
            assert_printed(*value, printed);
        }
        assert_printed(ss[4], "5080.816667");
        assert_eq!(numbers(effects, "df"), [11.0, 3.0, 2.0, 6.0, 46.0, 57.0]);
        assert_eq!(result.warnings[0].code, "W_UNBALANCED");
    }
    let result = run(&data, &twoway());
    let means = numbers(table(&result, "means"), "mean");
    for (mean, printed) in means
        .iter()
        .zip(["25.9944444", "26.5555556", "9.7444444", "13.5444444"])
    {
        assert_printed(*mean, printed);
    }
    assert_eq!(numbers(table(&result, "cells"), "n")[0], 6.0);
    assert_eq!(charts(&result)[0].chart_kind, ChartKind::Margins);
}

#[test]
fn two_way_designs_that_cannot_be_tested() {
    let mut rows = patients();
    rows.retain(|row| (row.1, row.2) != (0, 0));
    let data = dataset(two_factors(&rows));
    let error = try_run(&data, &twoway()).expect_err("an empty cell");
    assert_eq!(error.code, ErrorCode::NotEnoughObs);
    let additive = twoway().with_option("interaction", false);
    assert_eq!(
        texts(table(&run(&data, &additive), "effects"), "source").len(),
        5
    );

    let single: Vec<(f64, usize, usize)> = (0..6)
        .map(|i| ([3.0, 5.0, 4.0, 9.0, 8.0, 7.0][i], i / 3, i % 3))
        .collect();
    let data = dataset(two_factors(&single));
    assert!(try_run(&data, &twoway()).is_err());
    assert!(try_run(&data, &additive).is_ok());

    // Two blocks without a common level: the effects cannot be separated.
    let apart = [
        (1.0, 0, 0),
        (2.0, 0, 0),
        (3.0, 0, 0),
        (4.0, 1, 1),
        (6.0, 1, 1),
        (7.0, 1, 1),
    ];
    let error = try_run(&dataset(two_factors(&apart)), &additive).expect_err("not connected");
    assert_eq!(error.code, ErrorCode::SingularMatrix);
}

/// SPSS output in Field's text.
#[test]
fn covariance_of_three_doses() {
    let (y, x): (Vec<&[f64]>, Vec<&[f64]>) = DOSES.iter().copied().unzip();
    let data = dataset(grouped(&y).numeric("partner", &x.concat()));
    let request = MethodRequest::new(ANCOVA, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
        .with_role("covariates", &["partner"]);
    let result = run(&data, &request);
    let effects = table(&result, "effects");
    for (key, printed) in [
        ("ss", ["34.750", "17.906", "28.337", "76.216"].as_slice()),
        ("f", &["3.952", "6.109", "4.833"]),
        ("p", &["0.019", "0.020", "0.016"]),
    ] {
        for (value, printed) in numbers(effects, key).iter().zip(printed) {
            assert_printed(*value, printed);
        }
    }
    let means = table(&result, "means");
    for (key, printed) in [
        ("mean", ["3.313", "3.027", "5.920"]),
        ("se", ["0.572", "0.962", "0.644"]),
        ("ci_lower", ["2.138", "1.049", "4.597"]),
        ("ci_upper", ["4.489", "5.004", "7.244"]),
    ] {
        for (value, printed) in numbers(means, key).iter().zip(printed) {
            assert_printed(*value, printed);
        }
    }
    let slopes = table(&result, "equal_slopes");
    assert_printed(numbers(slopes, "ss")[0], "17.250");
    assert_printed(numbers(slopes, "f")[0], "3.510");
    assert_printed(numbers(slopes, "p")[0], "0.046");
    assert_eq!(numbers(slopes, "df_error"), [24.0]);
    assert_eq!(result.warnings[0].code, "W_UNEQUAL_SLOPES");
    let t = numbers(table(&result, "slopes"), "t")[0];
    assert_close(t * t, numbers(effects, "f")[1], 1e-10);
}

#[test]
fn dependent_covariates_are_refused() {
    let builder = grouped(&[&[1.0, 3.0, 2.0, 6.0], &[4.0, 5.0, 9.0, 7.0]]);
    let request = |names: &[&str]| {
        MethodRequest::new(ANCOVA, "ds-1")
            .with_role("variables", &["x"])
            .with_role("group", &["g"])
            .with_role("covariates", names)
    };
    let z = [1.0, 4.0, 2.0, 2.0, 5.0, 3.0, 1.0, 0.0];
    let twice = z.map(|z| 1e9 + 2.0 * z);
    let data = dataset(
        builder
            .numeric("z", &z)
            .numeric("twice", &twice)
            .numeric("flat", &[0.1; 8]),
    );
    assert!(try_run(&data, &request(&["z"])).is_ok());
    for names in [["z", "twice"], ["z", "flat"]] {
        let error = try_run(&data, &request(&names)).expect_err("dependent");
        assert_eq!(error.code, ErrorCode::SingularMatrix);
    }
    assert!(!issues(&data, &request(&["x"])).is_empty());
}

fn measures<const N: usize>(rows: &[[f64; 3]; N]) -> Vec<Vec<f64>> {
    (0..3)
        .map(|j| rows.iter().map(|row| row[j]).collect())
        .collect()
}

#[test]
fn multivariate_tests_of_pottery() {
    let y = measures(&POTTERY);
    let place: Vec<f64> = (0..13)
        .map(|i| f64::from(u8::from(i >= 6)) + f64::from(u8::from(i >= 10)))
        .collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("basal", &y[0])
            .numeric("occ", &y[1])
            .numeric("max", &y[2])
            .numeric("place", &place),
    );
    let request = MethodRequest::new(MANOVA, "ds-1")
        .with_role("variables", &["basal", "occ", "max"])
        .with_role("group", &["place"]);
    let result = run(&data, &request);
    let tests = table(&result, "multivariate");
    // The rows of the effect follow four rows of the model, which are the same.
    let row = |key: &str| numbers(tests, key)[4..].to_vec();
    for (key, printed) in [
        (
            "value",
            ["0.44702843", "0.60143661", "0.58210348", "0.35530890"],
        ),
        ("df1", ["6", "6", "6", "3"]),
    ] {
        for (value, printed) in row(key).iter().zip(printed) {
            assert_printed(*value, printed);
        }
    }
    // SAS prints McKeon's F for Hotelling-Lawley, which is not implemented.
    for (index, f, df2, p) in [
        (0, "0.86", "18", "0.5397"),
        (1, "0.77", "16", "0.6032"),
        (3, "1.07", "9", "0.4109"),
    ] {
        assert_printed(row("f")[index], f);
        assert_printed(row("df2")[index], df2);
        assert_printed(row("p")[index], p);
    }
    assert_eq!(texts(tests, "accuracy")[5], "exact");
}

fn fabrics(first: impl Fn(usize) -> usize, levels: usize, second: bool) -> Cases {
    let mut factors = vec![Factor {
        codes: (0..24).map(first).collect(),
        levels,
    }];
    if second {
        factors.push(Factor {
            codes: (0..24).map(|i| i / 6).collect(),
            levels: 4,
        });
    }
    Cases {
        factors,
        covariates: Vec::new(),
        responses: measures(&FABRICS),
        weights: None,
    }
}

/// Stata manual, `manova`. The two factors with two levels each are taken as one with four.
#[test]
fn multivariate_tests_of_fabrics() {
    let one = fit(
        &fabrics(|i| i / 6 * 3 + i % 3, 12, false),
        Design::default(),
    )
    .expect("a model");
    let two = fit(&fabrics(|i| i % 3, 3, true), INTERACTION).expect("a model");
    let all = one.whole().expect("finite");
    let proportion = two
        .term(Source::Factor(0), Squares::Partial)
        .expect("in the model")
        .expect("finite");
    let whole = two.whole().expect("finite");
    for (model, effect, printed, f) in [
        (
            &one,
            &all,
            ["0.0007", "2.3030", "74.4794", "59.1959"],
            ["10.10", "3.60", "19.56", "64.58"],
        ),
        (
            &two,
            &whole,
            ["0.0007", "2.3030", "74.4794", "59.1959"],
            ["10.10", "3.60", "19.56", "64.58"],
        ),
        (
            &two,
            &proportion,
            ["0.1375", "0.9766", "5.4405", "5.2834"],
            ["5.65", "3.50", "8.16", "19.37"],
        ),
    ] {
        let joint = model.joint(effect).expect("finite").expect("full rank");
        let found = [
            joint.wilks(),
            joint.pillai(),
            joint.hotelling_lawley(),
            joint.roy(),
        ];
        for ((statistic, printed), f) in found.iter().zip(printed).zip(f) {
            assert_printed(statistic.value, printed);
            assert_printed(statistic.test.f, f);
        }
        assert_eq!(found[3].accuracy, Accuracy::Bound);
    }
}

#[test]
fn dependent_responses_have_no_joint_test() {
    let mut cases = fabrics(|i| i / 6, 4, false);
    let sum = (0..24).map(|i| cases.responses[0][i] + cases.responses[1][i]);
    cases.responses[2] = sum.collect();
    let model = fit(&cases, Design::default()).expect("a model");
    let whole = model.whole().expect("finite");
    assert_eq!(model.joint(&whole), Ok(None));
}

#[test]
fn long_data_do_not_change_the_answer() {
    let rows = patients();
    let times = 200;
    let cases = |copies: usize, weights: Option<Vec<f64>>| {
        let pick = |code: fn(&(f64, usize, usize)) -> usize| -> Vec<usize> {
            rows.iter().map(code).collect::<Vec<_>>().repeat(copies)
        };
        let y: Vec<f64> = rows.iter().map(|row| row.0).collect();
        Cases {
            factors: vec![
                Factor {
                    codes: pick(|row| row.1),
                    levels: 4,
                },
                Factor {
                    codes: pick(|row| row.2),
                    levels: 3,
                },
            ],
            covariates: Vec::new(),
            responses: vec![y.repeat(copies)],
            weights,
        }
    };
    let long = fit(&cases(times, None), INTERACTION).expect("a model");
    let weights = vec![times as f64; rows.len()];
    let short = fit(&cases(1, Some(weights)), INTERACTION).expect("a model");
    assert_eq!(long.df(), short.df());
    assert_close(long.error(0), short.error(0), 1e-10);
    for source in [Source::Factor(0), Source::Factor(1), Source::Interaction] {
        for squares in [Squares::Sequential, Squares::Hierarchical, Squares::Partial] {
            assert_close(
                squares_of(&long, source, squares),
                squares_of(&short, source, squares),
                1e-10,
            );
        }
    }
}

/// In every method, weights count as repeated cases, incomplete cases do not count and each split
/// group has its own model.
#[test]
fn weights_splits_and_missing_values() {
    let mut rows: Vec<[f64; 6]> = Vec::new();
    for i in 0..36_u32 {
        let x = |k: u32| f64::from((i * i * k + 7 * i + k) % 23);
        let split = f64::from(i / 18);
        let weight = f64::from(1 + i % 3);
        rows.push([
            x(3),
            x(5),
            f64::from(i % 3),
            f64::from(i / 3 % 2),
            split,
            weight,
        ]);
    }
    rows[4][0] = f64::NAN;
    rows[20][1] = f64::NAN;
    let build = |rows: &[[f64; 6]]| {
        let mut builder = DatasetBuilder::new();
        for (j, name) in ["y", "z", "a", "b", "part", "n"].iter().enumerate() {
            let values: Vec<f64> = rows.iter().map(|row| row[j]).collect();
            builder = builder.numeric(name, &values);
        }
        builder
    };
    let repeated: Vec<[f64; 6]> = rows
        .iter()
        .flat_map(|row| vec![*row; row[5] as usize])
        .collect();
    let half: Vec<[f64; 6]> = repeated
        .iter()
        .filter(|row| row[4] == 1.0)
        .copied()
        .collect();
    let weighted = dataset(build(&rows).weight("n").split(&["part"]));
    let plain = dataset(build(&half));

    let request = |id: &str, variables: &[&str]| {
        MethodRequest::new(id, "ds-1")
            .with_role("variables", variables)
            .with_role("group", &["a"])
    };
    for (request, tables) in [
        (
            request(ONEWAY, &["y"]),
            ["anova", "welch", "means"].as_slice(),
        ),
        (
            request(TWOWAY, &["y"]).with_role("second_group", &["b"]),
            &["fit", "effects", "means", "cells"],
        ),
        (
            request(ANCOVA, &["y"]).with_role("covariates", &["z"]),
            &["fit", "effects", "slopes", "equal_slopes", "means"],
        ),
        (
            request(MANOVA, &["y", "z"]).with_role("second_group", &["b"]),
            &["fit", "multivariate", "effects", "means"],
        ),
    ] {
        let (all, alone) = (run(&weighted, &request), run(&plain, &request));
        for id in tables {
            let (all, alone) = (table(&all, id), table(&alone, id));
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
}

/// Two crossed factors with at least one case in each cell and one more somewhere.
fn crossed() -> impl Strategy<Value = Cases> {
    (2_usize..4, 2_usize..4).prop_flat_map(|(a, b)| {
        let extra = prop::collection::vec((0..a, 0..b), 1..12);
        extra.prop_flat_map(move |extra| {
            let mut cells: Vec<(usize, usize)> =
                (0..a * b).map(|place| (place / b, place % b)).collect();
            cells.extend(extra);
            let n = cells.len();
            let value = || prop::collection::vec((-400..400).prop_map(|x| f64::from(x) / 8.0), n);
            (value(), value()).prop_map(move |(y, z)| Cases {
                factors: vec![
                    Factor {
                        codes: cells.iter().map(|cell| cell.0).collect(),
                        levels: a,
                    },
                    Factor {
                        codes: cells.iter().map(|cell| cell.1).collect(),
                        levels: b,
                    },
                ],
                covariates: Vec::new(),
                responses: vec![y, z],
                weights: None,
            })
        })
    })
}

fn close(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + scale.abs())
}

proptest! {
    /// Type I adds up to the model, and neither the order of the levels nor the scale matters.
    #[test]
    fn sums_of_squares_are_consistent(cases in crossed()) {
        let model = fit(&cases, INTERACTION).expect("a full design");
        let sources = [Source::Factor(0), Source::Factor(1), Source::Interaction];
        let whole = model.whole().expect("finite").sum_of_squares(0);
        let total = whole + model.error(0);
        let parts: f64 = sources.iter().map(|&s| squares_of(&model, s, Squares::Sequential)).sum();
        prop_assert!(close(parts, whole, total), "{parts} and {whole}");

        let cells: Vec<Vec<f64>> = {
            let b = cases.factors[1].levels;
            let mut cells = vec![Vec::new(); cases.factors[0].levels * b];
            for row in 0..cases.responses[0].len() {
                let place = cases.factors[0].codes[row] * b + cases.factors[1].codes[row];
                cells[place].push(cases.responses[0][row]);
            }
            cells
        };
        let table = plain(&cells);
        prop_assert!(close(table.between, whole, total));
        prop_assert!(close(table.within, model.error(0), total));

        let mut other = cases.clone();
        for factor in &mut other.factors {
            let last = factor.levels - 1;
            factor.codes.iter_mut().for_each(|code| *code = last - *code);
        }
        other.responses[0].iter_mut().for_each(|x| *x = 1000.0 - 4.0 * *x);
        let changed = fit(&other, INTERACTION).expect("a full design");
        for source in sources {
            for squares in [Squares::Sequential, Squares::Hierarchical, Squares::Partial] {
                let (a, b) = (
                    squares_of(&model, source, squares),
                    squares_of(&changed, source, squares),
                );
                prop_assert!(close(16.0 * a, b, 16.0 * total), "{source:?} {squares:?} {a} {b}");
            }
        }
    }

    /// Multivariate tests do not change when the responses are combined, and one response gives F.
    #[test]
    fn joint_tests_are_invariant(cases in crossed()) {
        let model = fit(&cases, INTERACTION).expect("a full design");
        let effect = model.term(Source::Factor(0), Squares::Partial).expect("there").expect("finite");
        let joint = model.joint(&effect).expect("finite");
        prop_assume!(model.df() >= 3.0);
        let mut single = cases.clone();
        single.responses.truncate(1);
        let one = fit(&single, INTERACTION).expect("a full design");
        let alone = one.term(Source::Factor(0), Squares::Partial).expect("there").expect("finite");
        if let Some(joint) = one.joint(&alone).expect("finite") {
            let f = one.test(&alone, 0).f;
            for statistic in [joint.wilks(), joint.pillai(), joint.hotelling_lawley(), joint.roy()] {
                prop_assert!(close(statistic.test.f, f, f), "{} {f}", statistic.test.f);
            }
        }
        if let Some(joint) = joint {
            let mut mixed = cases.clone();
            for row in 0..mixed.responses[0].len() {
                let (y, z) = (cases.responses[0][row], cases.responses[1][row]);
                mixed.responses[0][row] = y + z;
                mixed.responses[1][row] = y - 2.0 * z;
            }
            let mixed = fit(&mixed, INTERACTION).expect("a full design");
            let effect = mixed.term(Source::Factor(0), Squares::Partial).expect("there");
            let again = mixed.joint(&effect.expect("finite")).expect("finite");
            // Nearly dependent responses lose digits in proportion to their condition.
            let again = again.expect("the same rank");
            prop_assert!((again.wilks().value - joint.wilks().value).abs() < 1e-6);
            prop_assert!(joint.wilks().value > 0.0 && joint.wilks().value <= 1.0);
        }
    }

    /// The limits solve the equations that define them, and they enclose each other.
    #[test]
    fn noncentrality_limits_are_ordered(f in 0.01_f64..60.0, a in 1_u32..8, b in 2_u32..200) {
        let test = Test::new(f, f64::from(a), f64::from(b));
        let (lower, upper) = noncentrality(&test, 0.05);
        let (inner, outer) = noncentrality(&test, 0.2);
        prop_assert!(lower <= inner && inner <= outer && outer <= upper);
        prop_assert_eq!(lower > 0.0, test.p < 0.025);
    }
}

// --------------------------------------------------------------- C-205 (P2)

const WELCH_ONEWAY: &str = "general.anova.welch_oneway";
const REPEATED: &str = "general.anova.repeated_measures";
const MIXED: &str = "general.anova.mixed_design";
const NWAY: &str = "general.anova.nway_factorial";
const PLANNED: &str = "general.anova.planned_contrasts";
const TREND: &str = "general.anova.polynomial_trend_contrasts";

fn welch_groups() -> (Vec<f64>, Vec<f64>) {
    let groups: [&[f64]; 3] = [
        &[10.0, 12.0, 11.0, 13.0, 9.0],
        &[20.0, 22.0, 19.0, 21.0, 30.0, 28.0],
        &[5.0, 7.0, 6.0, 8.0, 4.0, 6.0, 9.0],
    ];
    let mut x = Vec::new();
    let mut g = Vec::new();
    for (code, group) in groups.iter().enumerate() {
        x.extend(group.iter().copied());
        g.extend(vec![code as f64; group.len()]);
    }
    (x, g)
}

#[test]
fn welch_oneway_hand_anchor() {
    let (x, g) = welch_groups();
    let data = dataset(DatasetBuilder::new().numeric("x", &x).numeric("g", &g));
    let request = MethodRequest::new(WELCH_ONEWAY, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"]);
    let result = run(&data, &request);
    let tests = table(&result, "welch");
    assert_close(numbers(tests, "f")[0], 38.35087544281871, 1e-12);
    assert_close(numbers(tests, "df1")[0], 2.0, 1e-12);
    assert_close(numbers(tests, "df2")[0], 8.96083770813119, 1e-12);
    assert_close(numbers(tests, "p")[0], 4.047683714093404e-05, 1e-12);
}

const RM_MATRIX: [[f64; 3]; 8] = [
    [-0.24487310591818223, 0.2909927034475123, 1.4461511784500816],
    [0.4771890415885003, 0.9514526620074192, 1.0335115151543675],
    [-0.28876376659385433, 0.6735137418669264, 0.2537548709952414],
    [
        -1.1193997192773832,
        -1.2412032086576963,
        -0.3353607086497623,
    ],
    [
        -1.3755383040675886,
        0.027783649290936796,
        0.11160597410642581,
    ],
    [-0.8560143755856116, -0.3132710116843498, 0.1148879726885604],
    [-1.198236252812818, 0.39079715467412013, 1.2358931298969025],
    [1.3968697385561872, 1.1751473628018365, 2.301338607537568],
];

fn long_rm(blocks: &[&[[f64; 3]]]) -> DatasetBuilder {
    let mut y = Vec::new();
    let mut within: Vec<Option<&str>> = Vec::new();
    let mut subject: Vec<Option<&str>> = Vec::new();
    let mut between: Vec<Option<&str>> = Vec::new();
    for (gi, block) in blocks.iter().enumerate() {
        for (si, row) in block.iter().enumerate() {
            for (ti, value) in row.iter().enumerate() {
                y.push(*value);
                within.push(Some(match ti {
                    0 => "T0",
                    1 => "T1",
                    _ => "T2",
                }));
                subject.push(Some(
                    Box::leak(format!("S{gi}_{si}").into_boxed_str()) as &str
                ));
                between.push(Some(if gi == 0 { "G0" } else { "G1" }));
            }
        }
    }
    DatasetBuilder::new()
        .numeric("y", &y)
        .text("time", &within)
        .text("subj", &subject)
        .text("grp", &between)
}

#[test]
fn repeated_measures_against_anova_rm() {
    let data = dataset(long_rm(&[&RM_MATRIX]));
    let request = MethodRequest::new(REPEATED, "ds-1")
        .with_role("variables", &["y"])
        .with_role("within", &["time"])
        .with_role("subject", &["subj"]);
    let result = run(&data, &request);
    let tests = table(&result, "anova");
    let ss = numbers(tests, "ss");
    assert_close(ss[0], 13.175542098674775, 1e-12);
    assert_close(ss[1], 5.507046170257366, 1e-12);
    assert_close(ss[2], 2.751979476997194, 1e-12);
    assert_close(numbers(tests, "f")[1], 14.007852716207182, 1e-12);
    assert_close(numbers(tests, "p")[1], 0.0004560522811113796, 1e-12);
    assert_close(numbers(tests, "df")[1], 2.0, 1e-12);
}

const MIX0: [[f64; 3]; 6] = [
    [
        -0.9785190780566395,
        -0.30883723942559926,
        2.0608986233860787,
    ],
    [-0.8075346753318965, 0.4674782950544794, 1.8843898673831738],
    [-0.583600432743302, 0.38829805041584037, 1.1104641432494806],
    [0.06378177425506196, -0.7250558264176934, 1.076140230377008],
    [1.3588234217415376, -1.0471446781284823, 1.8593826880215982],
    [0.11935402569658124, -0.1414703941072214, 3.000416546342423],
];
const MIX1: [[f64; 3]; 6] = [
    [1.7622597120847119, 0.3007110978947767, 2.074516228771463],
    [1.5766895836701853, 1.3112178746492507, 2.682910267195206],
    [0.9334826798505844, 2.167247560834328, 3.438522591656152],
    [0.3243377489943472, 1.7031386103896091, 1.5366924234615849],
    [1.1272684112258309, 0.3128054721498601, 1.420698403497327],
    [0.8038040271955034, 2.3987638721004076, 3.145222007454132],
];

#[test]
fn mixed_design_hand_decomposition() {
    let data = dataset(long_rm(&[&MIX0, &MIX1]));
    let request = MethodRequest::new(MIXED, "ds-1")
        .with_role("variables", &["y"])
        .with_role("within", &["time"])
        .with_role("subject", &["subj"])
        .with_role("between", &["grp"]);
    let result = run(&data, &request);
    let tests = table(&result, "anova");
    let ss = numbers(tests, "ss");
    for (actual, expected) in ss.iter().zip([
        11.360296350451128,
        5.470544844022143,
        20.16468159019645,
        1.6767618267923905,
        11.513422139230752,
    ]) {
        assert_close(*actual, expected, 1e-12);
    }
    assert_close(numbers(tests, "f")[0], 20.76629782655913, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.0010469534415114073, 1e-12);
    assert_close(numbers(tests, "f")[2], 17.514064321056605, 1e-12);
    assert_close(numbers(tests, "p")[2], 4.0220967931112266e-05, 1e-12);
    assert_close(numbers(tests, "f")[3], 1.4563539897308242, 1e-12);
    assert_close(numbers(tests, "p")[3], 0.25676495953526524, 1e-12);
}

const NWAY_CELLS: [[[f64; 4]; 2]; 4] = [
    [
        [
            10.088011154765375,
            10.24190893444535,
            10.132337367255474,
            11.428643384969627,
        ],
        [
            8.227663085654127,
            9.023934937077229,
            8.995221254094133,
            10.278729591970196,
        ],
    ],
    [
        [
            12.189715247015918,
            12.446893250025889,
            13.438010578780005,
            13.772343620416835,
        ],
        [
            12.67630589178311,
            12.284793513259473,
            11.568812609604395,
            13.615706709209135,
        ],
    ],
    [
        [
            11.775068855801468,
            12.652625704584318,
            12.07490231874744,
            11.284787385829436,
        ],
        [
            9.810909879213304,
            10.536265344313506,
            10.71583718368344,
            11.484645875644725,
        ],
    ],
    [
        [
            16.143853407793504,
            16.64526539597246,
            16.92019281588166,
            17.653602224254346,
        ],
        [
            16.943121950556325,
            16.986284438894177,
            16.861122019161623,
            16.592728008121405,
        ],
    ],
];

#[test]
fn nway_balanced_against_type3() {
    let mut y = Vec::new();
    let mut fa: Vec<Option<&str>> = Vec::new();
    let mut fb: Vec<Option<&str>> = Vec::new();
    let mut fc: Vec<Option<&str>> = Vec::new();
    for (a, slab) in [(0, "A0"), (1, "A1")] {
        for (b, tlab) in [(0, "B0"), (1, "B1")] {
            for (c, ulab) in [(0, "C0"), (1, "C1")] {
                for value in NWAY_CELLS[a * 2 + b][c] {
                    y.push(value);
                    fa.push(Some(slab));
                    fb.push(Some(tlab));
                    fc.push(Some(ulab));
                }
            }
        }
    }
    let data = dataset(
        DatasetBuilder::new()
            .numeric("y", &y)
            .text("fa", &fa)
            .text("fb", &fb)
            .text("fc", &fc),
    );
    let request = MethodRequest::new(NWAY, "ds-1")
        .with_role("variables", &["y"])
        .with_role("factors", &["fa", "fb", "fc"]);
    let result = run(&data, &request);
    let tests = table(&result, "anova");
    let ss = numbers(tests, "ss");
    for (actual, expected) in ss.iter().zip([
        62.36261924636166,
        144.44585761896684,
        13.565533076347958,
        4.717117059378959,
        0.10664261264769714,
        2.488723198844189,
        0.07960654044408705,
        11.00718278686147,
    ]) {
        assert_close(*actual, expected, 1e-12);
    }
    assert_close(numbers(tests, "f")[0], 135.97510742705143, 1e-12);
    assert_close(numbers(tests, "p")[3], 0.0037756644050730846, 1e-12);
    assert_close(numbers(tests, "df")[7], 24.0, 1e-12);
}

fn contrast_data() -> Dataset {
    let groups: [&[f64]; 3] = [
        &[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0],
        &[6.0, 8.0, 7.0, 7.0, 8.0, 9.0, 7.0, 8.0],
        &[10.0, 12.0, 11.0, 11.0, 12.0, 13.0, 11.0, 12.0],
    ];
    let mut x = Vec::new();
    let mut g = Vec::new();
    for (code, group) in groups.iter().enumerate() {
        x.extend(group.iter().copied());
        g.extend(vec![code as f64; group.len()]);
    }
    dataset(DatasetBuilder::new().numeric("x", &x).numeric("g", &g))
}

#[test]
fn planned_contrasts_against_ols_anchor() {
    let data = contrast_data();
    let request = MethodRequest::new(PLANNED, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
        .with_option("kind", "custom")
        .with_option("coefficients", "1,-1,0");
    let result = run(&data, &request);
    let tests = table(&result, "contrasts");
    assert_close(numbers(tests, "ss")[0], 25.0, 1e-12);
    assert_close(numbers(tests, "estimate")[0], -2.5, 1e-12);
    assert_close(numbers(tests, "t")[0].powi(2), 11.931818181818182, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.0023750548707628027, 1e-12);
    assert_close(numbers(tests, "df")[0], 21.0, 1e-12);
    let helmert = run(
        &data,
        &MethodRequest::new(PLANNED, "ds-1")
            .with_role("variables", &["x"])
            .with_role("group", &["g"]),
    );
    let rows = numbers(table(&helmert, "contrasts"), "ss");
    assert_eq!(rows.len(), 2);
    assert_close(rows[0], 25.0, 1e-12);
    assert_close(rows[1], 147.0, 1e-12);
}

#[test]
fn polynomial_trend_partition() {
    let data = contrast_data();
    let request = MethodRequest::new(TREND, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"]);
    let result = run(&data, &request);
    let tests = table(&result, "trend");
    let ss = numbers(tests, "ss");
    assert_eq!(ss.len(), 2);
    assert_close(ss[0], 169.0, 1e-12);
    assert_close(ss[1], 3.0, 1e-12);
    assert_close(ss[0] + ss[1], 172.0, 1e-12);
    let quadratic = run(&data, &request.clone().with_option("degree", 2));
    let rows = numbers(table(&quadratic, "trend"), "ss");
    assert_eq!(rows.len(), 1);
    assert_close(rows[0], 3.0, 1e-12);
    assert_close(
        numbers(table(&quadratic, "trend"), "p")[0],
        0.24480298581504203,
        1e-12,
    );
}
