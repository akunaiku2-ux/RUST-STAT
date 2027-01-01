//! `general.crosstabs.cohens_kappa`: Cohen's kappa for the agreement of two raters.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, Normal};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use super::{Categories, Counts, PROFILES, check_categories, check_different, slot, table};
use crate::frame::{alpha, groups, level, level_option, result_of, split_cells, w};

const FIRST: &str = "first";
const SECOND: &str = "second";

/// The most categories of a variable.
const CATEGORIES: usize = 200;

pub(crate) struct CohensKappa;

impl Method for CohensKappa {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.crosstabs.cohens_kappa",
            "Kappa Cohen untuk kesepakatan dua penilai",
            "Cohen's kappa for two raters",
        )
        .with_description(
            "Mengukur kesepakatan dua penilai atau dua pengukuran kategori melampaui kesepakatan \
             yang diharapkan secara kebetulan, beserta galat baku dan intervalnya.",
            "Measures the agreement of two raters or two categorical measurements beyond chance \
             agreement, with its standard error and interval.",
        )
        .with_profiles(&PROFILES)
        .with_slot(slot(FIRST, "Penilai pertama", "First rater"))
        .with_slot(slot(SECOND, "Penilai kedua", "Second rater"))
        .with_option(level_option())
        .with_reference(
            Reference::new(
                "cohen_1960",
                "Cohen, J. (1960). A coefficient of agreement for nominal scales. \
                 Educational and Psychological Measurement, 20(1), 37-46.",
                "Koefisien kappa.",
                "The kappa coefficient.",
            )
            .with_doi("10.1177/001316446002000104")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "fleiss_cohen_everitt_1969",
                "Fleiss, J. L., Cohen, J., & Everitt, B. S. (1969). Large sample standard \
                 errors of kappa and weighted kappa. Psychological Bulletin, 72(5), 323-327.",
                "Galat baku sampel besar kappa.",
                "The large-sample standard error of kappa.",
            )
            .with_doi("10.1037/h0028106")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "statsmodels 0.15 inter_rater: kappa 0.5813 with standard error 0.1326 on [[6, 2, 1], [1, 5, 2], [0, 1, 7]]",
                "statsmodels 0.15 inter_rater: kappa 0.4667 on [[10, 3], [5, 12]], null test z 2.579, p 0.00991",
                "Fleiss, Cohen & Everitt (1969) variance, confirmed by the delta method and by Monte Carlo simulation",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for key in [FIRST, SECOND] {
            for name in request.role(key) {
                check_categories(&cx.data, key, name, CATEGORIES, &mut report);
            }
        }
        check_different(
            SECOND,
            request.role(FIRST),
            request.role(SECOND),
            &mut report,
        );
        if let (Some(first), Some(second)) = (request.role(FIRST).first(), request.role(SECOND).first())
        {
            let level_values = |name: &str| {
                cx.data
                    .column(name)
                    .map(|column| column.categorical().levels)
            };
            if let (Some(first_levels), Some(second_levels)) =
                (level_values(first), level_values(second))
            {
                let same = first_levels.len() == second_levels.len()
                    && first_levels
                        .iter()
                        .all(|level| second_levels.iter().any(|other| level.value == other.value));
                if !same {
                    let issue = Issue::error(
                        ErrorCode::InvalidRequest,
                        "Kedua variabel harus memiliki kategori yang sama.",
                        "Both variables must have the same categories.",
                    );
                    report.push(issue.with_slot(SECOND).with_column(second));
                }
            }
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let (first_name, second_name) = (&request.role(FIRST)[0], &request.role(SECOND)[0]);
        let firsts = Categories::new(&cx.data, first_name)?;
        let seconds = Categories::new(&cx.data, second_name)?;
        // The place of each category of the second variable in the categories of the first.
        let column_place: Vec<usize> = seconds
            .values
            .iter()
            .map(|value| {
                firsts
                    .values
                    .iter()
                    .position(|x| x == value)
                    .expect("validated to have the same categories")
            })
            .collect();
        let confidence = level(request);
        let outside = alpha(confidence);

        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let limit = |key: &str, id: &str, en: &str| {
            let label = Words::new(
                format!("{id} {confidence}%"),
                format!("{en} {confidence}%"),
            );
            Column::num(key, label, 3)
        };
        let mut measures = table(
            cx,
            "measures",
            w("Kesepakatan", "Agreement"),
            vec![Column::text("measure", w("Ukuran", "Measure"))],
        )
        .column(Column::num("value", w("Nilai", "Value"), 3))
        .column(limit("ci_lower", "Batas bawah", "Lower limit"))
        .column(limit("ci_upper", "Batas atas", "Upper limit"));
        measures.note(w(
            "Interval kappa adalah kappa ± z kali galat bakunya, dipotong pada −1 dan 1.",
            "The interval of kappa is kappa ± z times its standard error, cut off at −1 and 1.",
        ));
        let lead = vec![Column::text("test", w("Uji", "Test"))];
        let mut tests = table(cx, "tests", w("Uji kappa", "Test of kappa"), lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 3))
            .column(Column::p("p", w("p", "p")));

        let mut missing = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((100 * index / groups.len()) as u8, "groups");
            let counts = Counts::new(group, (first_name, &firsts), (second_name, &seconds))?;
            missing.push(counts.missing);
            let k = firsts.names.len();
            let mut cells = vec![vec![0.0; k]; k];
            for (j, &place) in column_place.iter().enumerate() {
                for i in 0..k {
                    cells[i][place] = counts.cells[i][j];
                }
            }
            let columns: Vec<f64> = (0..k)
                .map(|j| sum(&cells.iter().map(|row| row[j]).collect::<Vec<_>>()))
                .collect();
            let n = counts.n;
            let no_cases = w("tidak ada kasus", "there are no cases");
            let single = w(
                "semua kasus berada dalam satu kategori pada kedua variabel",
                "all cases are in a single category of both variables",
            );
            let (observed, expected) = if n > 0.0 {
                let observed = sum(&(0..k).map(|i| cells[i][i]).collect::<Vec<_>>()) / n;
                let expected = sum(
                    &counts
                        .row_totals
                        .iter()
                        .zip(&columns)
                        .map(|(r, c)| r * c)
                        .collect::<Vec<_>>(),
                ) / (n * n);
                (observed, expected)
            } else {
                (f64::NAN, f64::NAN)
            };
            let defined = n > 0.0 && expected < 1.0;
            let kappa = if defined {
                (observed - expected) / (1.0 - expected)
            } else {
                f64::NAN
            };
            let kappa_reason = if n > 0.0 { &single } else { &no_cases };
            let (standard_error, null_error) = if defined {
                let proportions: Vec<Vec<f64>> = cells
                    .iter()
                    .map(|row| row.iter().map(|x| x / n).collect())
                    .collect();
                let row_shares: Vec<f64> = counts.row_totals.iter().map(|x| x / n).collect();
                let column_shares: Vec<f64> = columns.iter().map(|x| x / n).collect();
                let thetas: Vec<f64> = row_shares
                    .iter()
                    .zip(&column_shares)
                    .map(|(r, c)| r + c)
                    .collect();
                let complement = 1.0 - kappa;
                let mut term_a = Vec::new();
                let mut term_b = Vec::new();
                for i in 0..k {
                    let a = 1.0 - thetas[i] * complement;
                    term_a.push(proportions[i][i] * a * a);
                    for j in 0..k {
                        if i != j {
                            let pair = column_shares[i] + row_shares[j];
                            term_b.push(proportions[i][j] * pair * pair);
                        }
                    }
                }
                let centre = kappa - expected * complement;
                let terms = sum(&term_a) + complement * complement * sum(&term_b);
                let variance = (terms - centre * centre) / ((1.0 - expected) * (1.0 - expected) * n);
                let null_terms = sum(
                    &row_shares
                        .iter()
                        .zip(&column_shares)
                        .zip(&thetas)
                        .map(|((r, c), t)| r * c * t)
                        .collect::<Vec<_>>(),
                );
                let null_variance =
                    (expected + expected * expected - null_terms)
                        / ((1.0 - expected) * (1.0 - expected) * n);
                (variance.max(0.0).sqrt(), null_variance.max(0.0).sqrt())
            } else {
                (f64::NAN, f64::NAN)
            };
            let (low, high) = match (defined, standard_error > 0.0) {
                (true, true) => {
                    let z = Normal::standard().upper_quantile(outside / 2.0);
                    let reach = z * standard_error;
                    (
                        (kappa - reach).max(-1.0),
                        (kappa + reach).min(1.0),
                    )
                }
                (true, false) => (kappa, kappa),
                (false, _) => (f64::NAN, f64::NAN),
            };

            let mut line = split_cells(&group.split);
            line.extend([
                w("Kesepakatan teramati", "Observed agreement").into(),
                Cell::or(observed, &no_cases),
                Cell::Blank,
                Cell::Blank,
            ]);
            measures.row(line);
            let mut line = split_cells(&group.split);
            line.extend([
                w("Kesepakatan yang diharapkan", "Expected agreement").into(),
                Cell::or(expected, &no_cases),
                Cell::Blank,
                Cell::Blank,
            ]);
            measures.row(line);
            let mut line = split_cells(&group.split);
            line.extend([
                w("Kappa Cohen", "Cohen's kappa").into(),
                Cell::or(kappa, kappa_reason),
                Cell::or(low, kappa_reason),
                Cell::or(high, kappa_reason),
            ]);
            measures.row(line);
            let mut line = split_cells(&group.split);
            line.extend([
                w("Galat baku kappa", "Standard error of kappa").into(),
                Cell::or(standard_error, kappa_reason),
                Cell::Blank,
                Cell::Blank,
            ]);
            measures.row(line);

            let zero_null = w(
                "galat baku di bawah hipotesis nol adalah nol",
                "the standard error under the null hypothesis is zero",
            );
            let (statistic, p, test_reason) = if defined && null_error > 0.0 {
                let statistic = kappa / null_error;
                let p = 2.0 * Normal::standard().sf(statistic.abs());
                (statistic, p, kappa_reason.clone())
            } else if defined {
                (f64::NAN, f64::NAN, zero_null)
            } else {
                (f64::NAN, f64::NAN, kappa_reason.clone())
            };
            let mut line = split_cells(&group.split);
            line.extend([
                w("Kappa = 0", "Kappa = 0").into(),
                Cell::or(statistic, &test_reason),
                Cell::or(p, &test_reason),
            ]);
            tests.row(line);
        }
        let missing = sum(&missing);
        if missing > 0.0 {
            measures.note(Words::new(
                format!("{missing} kasus tidak dihitung karena nilainya hilang."),
                format!("{missing} cases are left out because of missing values."),
            ));
        }
        if groups.iter().any(|group| group.weighted()) {
            tests.note(w(
                "Bobot dipakai sebagai frekuensi. Untuk bobot survei, galat baku ini tidak berlaku.",
                "The weights are used as frequencies. For survey weights, this standard error \
                 is not valid.",
            ));
        }
        result.push(measures.build());
        result.push(tests.build());
        Ok(result)
    }
}
