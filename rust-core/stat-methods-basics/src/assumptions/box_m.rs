//! `general.assumptions.box_m`: Box's M test of equal covariance matrices across the levels of a
//! grouping variable, on complete cases.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix};
use stat_math::distribution::{ChiSquared, Continuous, FisherF};
use stat_report::{Cell, Column, Words};

use super::{LEVELS, PROFILES, zimmerman};
use crate::comparison::{slots, validate};
use crate::descriptives::table;
use crate::frame::{groups, level_name, result_of, split_cells, unknown, variable, w};
use crate::reg::reason_weighted;
use crate::reliability::covariance;

/// Box's M statistic `M` with its chi-square and F approximations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxM {
    /// The statistic `M` before correction.
    pub statistic: f64,
    /// The corrected chi-square.
    pub chi2: f64,
    /// Degrees of freedom of the chi-square and numerator df of the F.
    pub df: f64,
    /// The p-value of the chi-square approximation.
    pub chi2_p: f64,
    /// The F statistic; infinite when `M` reaches its bound in the second form.
    pub f: f64,
    /// Denominator degrees of freedom of the F.
    pub df2: f64,
    /// The p-value of the F approximation.
    pub f_p: f64,
}

fn logdet(matrix: &Matrix) -> Option<f64> {
    let chol = Cholesky::new(matrix).ok()?;
    let l = chol.l();
    Some((0..matrix.rows()).map(|i| 2.0 * libm::log(l[(i, i)])).sum())
}

/// Box's M test from group covariance matrices with `sizes` complete cases each. `None` with
/// fewer than two groups, a group with at most as many cases as variables, or a singular matrix.
pub fn box_m(covariances: &[Matrix], sizes: &[f64]) -> Option<BoxM> {
    let g = covariances.len();
    let p = covariances.first().map_or(0, Matrix::rows);
    if g < 2 || sizes.len() != g || p == 0 {
        return None;
    }
    if covariances
        .iter()
        .any(|s| s.rows() != p || s.columns() != p)
        || sizes.iter().any(|n| *n <= p as f64)
    {
        return None;
    }
    let total: f64 = sizes.iter().sum();
    let pooled_df = total - g as f64;
    let pooled = Matrix::from_fn(p, p, |i, j| {
        covariances
            .iter()
            .zip(sizes)
            .map(|(s, n)| (n - 1.0) * s[(i, j)])
            .sum::<f64>()
            / pooled_df
    });
    let mut statistic = pooled_df * logdet(&pooled)?;
    for (s, n) in covariances.iter().zip(sizes) {
        statistic -= (n - 1.0) * logdet(s)?;
    }
    let statistic = statistic.max(0.0);
    let less = g as f64 - 1.0;
    let pf = p as f64;
    let df = less * pf * (pf + 1.0) / 2.0;
    let c1 = (sizes.iter().map(|n| 1.0 / (n - 1.0)).sum::<f64>() - 1.0 / pooled_df)
        * (2.0 * pf * pf + 3.0 * pf - 1.0)
        / (6.0 * (pf + 1.0) * less);
    let chi2 = (statistic * (1.0 - c1)).max(0.0);
    let c2 = (sizes
        .iter()
        .map(|n| 1.0 / (n - 1.0) / (n - 1.0))
        .sum::<f64>()
        - 1.0 / (pooled_df * pooled_df))
        * (pf - 1.0)
        * (pf + 2.0)
        / (6.0 * less);
    let (f, df2, f_p) = if c2 > c1 * c1 {
        let a2 = (df + 2.0) / (c2 - c1 * c1);
        let f = ((1.0 - c1 - df / a2) * statistic / df).max(0.0);
        let p_value = FisherF::new(df, a2).map_or(f64::NAN, |law| law.sf(f));
        (f, a2, p_value)
    } else if c2 == c1 * c1 {
        // The limit of the second form as a2 grows without bound.
        let f = ((1.0 - c1) * statistic / df).max(0.0);
        (
            f,
            f64::INFINITY,
            ChiSquared::new(df).map_or(f64::NAN, |law| law.sf(chi2)),
        )
    } else {
        let a2 = (df + 2.0) / (c1 * c1 - c2);
        let bound = a2 / (1.0 - c1 + 2.0 / a2);
        if statistic >= bound {
            (f64::INFINITY, a2, 0.0)
        } else {
            let f = a2 * statistic / (df * (bound - statistic));
            let p_value = FisherF::new(df, a2).map_or(f64::NAN, |law| law.sf(f));
            (f, a2, p_value)
        }
    };
    Some(BoxM {
        statistic,
        chi2,
        df,
        chi2_p: ChiSquared::new(df).map_or(f64::NAN, |law| law.sf(chi2)),
        f,
        df2,
        f_p,
    })
}

const VARIABLES: &str = "variables";
const GROUP: &str = "group";

fn reason_small() -> Words {
    w(
        "sebuah kelompok memiliki paling banyak kasus lengkap sebanyak variabelnya",
        "a group has at most as many complete cases as it has variables",
    )
}

fn reason_singular() -> Words {
    w(
        "sebuah matriks kovarians kelompok singular",
        "a group covariance matrix is singular",
    )
}

fn reason_few_groups() -> Words {
    w(
        "diperlukan sedikitnya dua kelompok dengan kasus lengkap",
        "at least two groups with complete cases are needed",
    )
}

fn reason_infinite() -> Words {
    w(
        "statistik F tak hingga karena M mencapai batas hampiran F",
        "the F statistic is infinite because M reaches the bound of the F approximation",
    )
}

pub(crate) struct BoxMTest;

impl Method for BoxMTest {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.assumptions.box_m",
                "Uji Box's M untuk kesamaan matriks kovarians",
                "Box's M test of equal covariance matrices",
            )
            .with_description(
                "Menguji apakah matriks kovarians variabel-variabel sama di semua kelompok, \
                 pada kasus lengkap, dengan hampiran chi-squared dan F dari Box.",
                "Tests whether the covariance matrices of the variables are the same in all \
                 groups, on complete cases, with Box's chi-square and F approximations.",
            )
            .with_profiles(&PROFILES),
        )
        .with_reference(
            Reference::new(
                "box_1949",
                "Box, G. E. P. (1949). A general distribution theory for a class of likelihood \
                 criteria. Biometrika, 36(3-4), 317-346.",
                "Statistik M dan hampiran chi-squared dan F-nya.",
                "The statistic M and its chi-square and F approximations.",
            )
            .with_doi("10.1093/biomet/36.3-4.317")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "rencher_christensen_2012",
                "Rencher, A. C., & Christensen, W. F. (2012). Methods of multivariate analysis \
                 (3rd ed.). Wiley.",
                "Konstanta hampiran chi-squared dan F dalam bentuk yang dipakai di sini.",
                "The constants of the chi-square and F approximations in the form used here.",
            )
            .with_doi("10.1002/9781118391686")
            .verified(),
        )
        .with_reference(zimmerman())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Stata 14 values reproduced in the tests of statsmodels 0.15: chi2 = 13.5508 (df 10), F = 1.3543 (df 10, 18377.7) (P-101)",
                "R values for the second F form in the tests of statsmodels (main branch); heplots example on the Iris data: chi2(20) = 140.94",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate(cx, request, LEVELS);
        if request.role(VARIABLES).len() < 2 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan sedikitnya dua variabel",
                    "at least two variables are needed",
                )
                .with_slot(VARIABLES),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names = request.role(VARIABLES);
        let factor = request
            .role(GROUP)
            .first()
            .cloned()
            .ok_or_else(|| unknown(GROUP))?;
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        let mut groups_table = table(
            "groups",
            w("Kelompok", "Groups"),
            &crate::reg::scale_lead(cx),
        )
        .column(Column::text("group", w("Kelompok", "Group")))
        .column(Column::int("n", w("N lengkap", "Complete N")));
        let mut tests = table(
            "tests",
            w("Uji Box's M", "Box's M test"),
            &crate::reg::scale_lead(cx),
        )
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("groups", w("Kelompok", "Groups")))
        .column(Column::num("m", w("M", "M"), 3))
        .column(Column::text("approx", w("Hampiran", "Approximation")))
        .column(Column::num("statistic", w("Statistik", "Statistic"), 4))
        .column(Column::int("df1", w("db1", "df1")))
        .column(Column::num("df2", w("db2", "df2"), 1))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Uji ini sangat sensitif terhadap penyimpangan dari normalitas multivariat dan \
             pencilan; kelompok yang tanpa kasus lengkap tidak ikut, dan tiap kelompok harus \
             memiliki lebih banyak kasus lengkap daripada variabelnya.",
            "This test is very sensitive to departures from multivariate normality and outliers; \
             groups without complete cases do not take part, and every group needs more complete \
             cases than it has variables.",
        ));
        let p_vars = names.len() as f64;
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((80 * index / client_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let column = group.data.column(&factor).ok_or_else(|| unknown(&factor))?;
            let categories = column.categorical();
            let label = variable(&cx.data, &factor);
            let complete = group.complete(names)?;
            let mut weighted = false;
            let mut sections: Vec<(Words, Vec<Vec<f64>>, f64)> = Vec::new();
            for (level_index, level) in categories.levels.iter().enumerate() {
                let mut columns = Vec::new();
                let mut count = 0usize;
                for name in names {
                    let values = group.values(
                        name,
                        |row| categories.codes[row] == Some(level_index),
                        |row| complete[row],
                    )?;
                    if let Some(weights) = &values.weights
                        && weights.iter().any(|&weight| weight != 1.0)
                    {
                        weighted = true;
                    }
                    count = values.values.len();
                    columns.push(values.values);
                }
                let name = Words::new(
                    format!("{} = {}", label.id, level_name(level).id),
                    format!("{} = {}", label.en, level_name(level).en),
                );
                let mut lead = split_cells(&group.split);
                lead.push(name.clone().into());
                lead.push(Cell::Number(count as f64));
                groups_table.row(lead);
                if count > 0 {
                    sections.push((name, columns, count as f64));
                }
            }
            let reason: Option<Words> = if weighted {
                Some(reason_weighted())
            } else if sections.len() < 2 {
                Some(reason_few_groups())
            } else if sections.iter().any(|(_, _, n)| *n <= p_vars) {
                Some(reason_small())
            } else {
                None
            };
            let found = reason.as_ref().map_or_else(
                || {
                    let covs: Vec<Matrix> = sections
                        .iter()
                        .map(|(_, columns, _)| {
                            let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
                            covariance(&refs)
                        })
                        .collect();
                    let sizes: Vec<f64> = sections.iter().map(|(_, _, n)| *n).collect();
                    box_m(&covs, &sizes)
                },
                |_| None,
            );
            let total: f64 = sections.iter().map(|(_, _, n)| *n).sum();
            let mut head = split_cells(&group.split);
            head.push(Cell::Number(total));
            head.push(Cell::Number(sections.len() as f64));
            let f_row = w("Hampiran F", "F approximation");
            let chi_row = w("Hampiran χ²", "Chi-square approximation");
            match found {
                Some(test) => {
                    let mut line = head.clone();
                    line.push(Cell::Number(test.statistic));
                    line.push(f_row.into());
                    if test.f.is_infinite() {
                        line.push(Cell::Undefined(reason_infinite()));
                    } else {
                        line.push(Cell::Number(test.f));
                    }
                    if test.df2.is_infinite() {
                        line.push(Cell::Number(test.df));
                        line.push(Cell::Undefined(w(
                            "derajat bebas penyebut tak hingga",
                            "infinite denominator degrees of freedom",
                        )));
                    } else {
                        line.push(Cell::Number(test.df));
                        line.push(Cell::Number(test.df2));
                    }
                    line.push(Cell::Number(test.f_p));
                    tests.row(line);
                    let mut line = head;
                    line.push(Cell::Number(test.statistic));
                    line.push(chi_row.into());
                    line.push(Cell::Number(test.chi2));
                    line.push(Cell::Number(test.df));
                    line.push(Cell::Undefined(w(
                        "tidak ada (hampiran chi-squared)",
                        "none (chi-square approximation)",
                    )));
                    line.push(Cell::Number(test.chi2_p));
                    tests.row(line);
                }
                None => {
                    let reason = reason.unwrap_or_else(reason_singular);
                    for approx in [f_row, chi_row] {
                        let mut line = head.clone();
                        line.push(Cell::Undefined(reason.clone()));
                        line.push(approx.into());
                        line.extend(vec![Cell::Undefined(reason.clone()); 4]);
                        tests.row(line);
                    }
                }
            }
        }
        result.push(groups_table.build());
        result.push(tests.build());
        Ok(result)
    }
}
