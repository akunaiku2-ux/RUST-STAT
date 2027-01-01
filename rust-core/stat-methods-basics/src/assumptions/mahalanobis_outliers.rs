//! `general.assumptions.mahalanobis_outliers`: squared Mahalanobis distances of the complete
//! cases from the centre of the data, with chi-square p-values as an outlier screen.

use std::collections::BTreeSet;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_linalg::Cholesky;
use stat_math::distribution::{ChiSquared, Continuous};
use stat_math::summation::{dot, sum};
use stat_report::{Cell, Column, Words};

use super::{PROFILES, zimmerman};
use crate::descriptives::table;
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, w};
use crate::reg::reason_weighted;
use crate::reliability::covariance;

const VARIABLES: &str = "variables";

/// The squared Mahalanobis distances of `rows` from their mean, with the sample covariance
/// (divisor `n - 1`). `None` with at most as many cases as variables, or a singular covariance.
pub fn mahalanobis_squared(rows: &[Vec<f64>]) -> Option<Vec<f64>> {
    let n = rows.len();
    let p = rows.first().map_or(0, Vec::len);
    if p == 0 || n <= p {
        return None;
    }
    let columns: Vec<Vec<f64>> = (0..p)
        .map(|j| rows.iter().map(|row| row[j]).collect())
        .collect();
    let cov = covariance(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>());
    let chol = Cholesky::new(&cov).ok()?;
    let nf = n as f64;
    let mean: Vec<f64> = columns.iter().map(|column| sum(column) / nf).collect();
    rows.iter()
        .map(|row| {
            let diff: Vec<f64> = row.iter().zip(&mean).map(|(x, m)| x - m).collect();
            let sol = chol.solve(&diff).ok()?;
            Some(dot(&diff, &sol))
        })
        .collect()
}

pub(crate) fn validate_variables(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    fewest: usize,
) -> ValidationReport {
    let names = request.role(VARIABLES);
    let mut report = check_numeric(cx, names, VARIABLES);
    if names.len() < fewest {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                format!("diperlukan sedikitnya {fewest} variabel"),
                format!("at least {fewest} variables are needed"),
            )
            .with_slot(VARIABLES),
        );
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for name in names {
        if !seen.insert(name.as_str()) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" tercantum lebih dari sekali."),
                    format!("Variable \"{name}\" is listed more than once."),
                )
                .with_slot(VARIABLES)
                .with_column(name),
            );
        }
    }
    report
}

fn reason_singular() -> Words {
    w(
        "matriks kovarians kasus lengkap singular",
        "the covariance matrix of the complete cases is singular",
    )
}

fn reason_few() -> Words {
    w(
        "diperlukan lebih banyak kasus lengkap daripada variabel",
        "more complete cases than variables are needed",
    )
}

pub(crate) struct MahalanobisOutliers;

impl Method for MahalanobisOutliers {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.assumptions.mahalanobis_outliers",
            "Pencilan Mahalanobis",
            "Mahalanobis outliers",
        )
        .with_description(
            "Menghitung jarak Mahalanobis kuadrat tiap kasus lengkap dari pusat data multivariat \
             beserta nilai p chi-squared-nya, sebagai penyaringan pencilan.",
            "Computes the squared Mahalanobis distance of every complete case from the centre of \
             the multivariate data with its chi-square p-value, as an outlier screen.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_reference(
            Reference::new(
                "mahalanobis_1936",
                "Mahalanobis, P. C. (1936). On the generalised distance in statistics. \
                 Proceedings of the National Institute of Sciences of India, 2(1), 49-55.",
                "Jarak Mahalanobis kuadrat D2.",
                "The squared Mahalanobis distance D2.",
            )
            .with_url("http://ir.isical.ac.in/dspace/handle/1/1268")
            .verified(),
        )
        .with_reference(zimmerman())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Squared distances recomputed with an independent Python implementation (Cholesky solves) (P-101)",
                "Identities checked: the distances sum to p(n - 1), and they do not change under affine transformations of the variables",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_variables(cx, request, 2)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names = request.role(VARIABLES);
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        let mut cases = table(
            "cases",
            w("Kasus", "Cases"),
            &crate::reg::scale_lead(cx),
        )
        .column(Column::int("n", w("N lengkap", "Complete N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
        let mut outliers = table(
            "outliers",
            w("Jarak Mahalanobis", "Mahalanobis distances"),
            &crate::reg::scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::num("d2", w("D2", "D2"), 3))
        .column(Column::p("p", w("p", "p")));
        outliers.note(w(
            "D2 adalah jarak kuadrat dari rata-rata dengan metrik kovarians sampel; p-nya dari \
             distribusi chi-squared dengan derajat bebas sebanyak variabel, penyaringan yang \
             lazim tetapi hanya hampiran karena rata-rata dan kovarians ditaksir dari data yang \
             sama. Dengan data besar, beberapa p kecil muncul juga tanpa pencilan.",
            "D2 is the squared distance from the mean in the metric of the sample covariance; \
             its p-value comes from the chi-square distribution with degrees of freedom equal to \
             the number of variables, the usual screen but only an approximation because the \
             mean and covariance are estimated from the same data. With large data some small \
             p-values appear even without outliers.",
        ));
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((80 * index / client_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let complete = group.complete(names)?;
            let complete_count = complete.iter().filter(|&&row| row).count();
            let mut columns: Vec<Vec<f64>> = Vec::new();
            let mut case_numbers: Vec<usize> = Vec::new();
            let mut weighted = false;
            for (position, name) in names.iter().enumerate() {
                let values = group.values(name, |_| true, |row| complete[row])?;
                if let Some(weights) = &values.weights
                    && weights.iter().any(|&weight| weight != 1.0)
                {
                    weighted = true;
                }
                if position == 0 {
                    case_numbers = values.cases.clone();
                }
                columns.push(values.values);
            }
            let missing = (complete.len() - complete_count) as f64;
            let mut lead = split_cells(&group.split);
            lead.push(Cell::Number(complete_count as f64));
            lead.push(Cell::Number(missing));
            cases.row(lead);
            let reason: Option<Words> = if weighted {
                Some(reason_weighted())
            } else if complete_count <= names.len() {
                Some(reason_few())
            } else {
                None
            };
            let rows: Vec<Vec<f64>> = (0..complete_count)
                .map(|i| columns.iter().map(|column| column[i]).collect())
                .collect();
            let found = reason.as_ref().map_or_else(
                || mahalanobis_squared(&rows),
                |_| None,
            );
            match found {
                Some(distances) => {
                    let law = ChiSquared::new(names.len() as f64);
                    for (i, d2) in distances.iter().enumerate() {
                        let mut line = split_cells(&group.split);
                        line.push(Cell::Number(case_numbers[i] as f64));
                        line.push(Cell::Number(*d2));
                        line.push(Cell::Number(
                            law.map_or(f64::NAN, |law| law.sf(*d2)),
                        ));
                        outliers.row(line);
                    }
                }
                None => {
                    let reason = reason.unwrap_or_else(reason_singular);
                    let mut line = split_cells(&group.split);
                    line.extend(vec![Cell::Undefined(reason); 3]);
                    outliers.row(line);
                }
            }
        }
        result.push(cases.build());
        result.push(outliers.build());
        Ok(result)
    }
}
