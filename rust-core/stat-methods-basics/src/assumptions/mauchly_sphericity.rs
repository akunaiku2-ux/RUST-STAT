//! `general.assumptions.mauchly_sphericity`: Mauchly's test of sphericity for repeated measures
//! given as one variable per measurement occasion, on complete cases.

use std::collections::BTreeSet;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_report::{Cell, Column, Words};

use super::{PROFILES, zimmerman};
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, w};
use crate::reg::reason_weighted;
use crate::reliability::covariance;

const VARIABLES: &str = "variables";

/// Mauchly's test of sphericity from a covariance matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mauchly {
    /// W, between 0 and 1.
    pub w: f64,
    /// The chi-squared approximation.
    pub chi2: f64,
    /// `p(p+1)/2 - 1` with `p` the number of occasions minus one.
    pub df: f64,
    /// The p-value of the approximation.
    pub p: f64,
    /// The Greenhouse-Geisser epsilon, between `1/p` and 1.
    pub epsilon_gg: f64,
    /// The Huynh-Feldt epsilon, capped at 1.
    pub epsilon_hf: f64,
}

/// Mauchly's test from the covariance matrix of `cases` complete cases over at least three
/// variables. `None` if the contrast covariance matrix is singular.
pub fn mauchly(covariance: &Matrix, cases: f64) -> Option<Mauchly> {
    let k = covariance.rows();
    if k < 3 || covariance.columns() != k || cases <= k as f64 {
        return None;
    }
    let p = (k - 1) as f64;
    // Orthonormal Helmert contrasts: row r contrasts the first r variables with variable r + 1.
    let contrast = Matrix::from_fn(k - 1, k, |i, j| {
        let r = (i + 1) as f64;
        let scale = (r * (r + 1.0)).sqrt();
        if j <= i {
            1.0 / scale
        } else if j == i + 1 {
            -r / scale
        } else {
            0.0
        }
    });
    let m = contrast
        .multiply(covariance)
        .ok()?
        .multiply(&contrast.transpose())
        .ok()?;
    let chol = Cholesky::new(&m).ok()?;
    let l = chol.l();
    let logdet: f64 = (0..k - 1).map(|i| 2.0 * libm::log(l[(i, i)])).sum();
    let trace: f64 = (0..k - 1).map(|i| m[(i, i)]).sum();
    if !(trace > 0.0) {
        return None;
    }
    let trace2: f64 = (0..k - 1)
        .map(|i| (0..k - 1).map(|j| m[(i, j)] * m[(i, j)]).sum::<f64>())
        .sum();
    let log_w = logdet - p * libm::log(trace / p);
    let w = libm::exp(log_w).min(1.0);
    // Box's (1954) correction to the chi-squared approximation.
    let correction = (2.0 * p * p + p + 2.0) / (6.0 * p);
    let chi2 = (-(cases - 1.0 - correction) * log_w).max(0.0);
    let df = p * (p + 1.0) / 2.0 - 1.0;
    let epsilon_gg = (trace * trace / (p * trace2)).clamp(1.0 / p, 1.0);
    let denominator = p * (cases - 1.0 - p * epsilon_gg);
    let epsilon_hf = if denominator > 0.0 {
        ((cases * p * epsilon_gg - 2.0) / denominator).min(1.0)
    } else {
        1.0
    };
    Some(Mauchly {
        w,
        chi2,
        df,
        p: ChiSquared::new(df).map_or(f64::NAN, |law| law.sf(chi2)),
        epsilon_gg,
        epsilon_hf,
    })
}

fn validate_mauchly(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
) -> ValidationReport {
    // At least three variables: with two occasions sphericity always holds, and W has no df.
    let names = request.role(VARIABLES);
    let mut report = check_numeric(cx, names, VARIABLES);
    if names.len() < 3 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya tiga variabel pengukuran",
                "at least three measurement variables are needed",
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
        "matriks kovarians dari data lengkap singular",
        "the covariance matrix of the complete cases is singular",
    )
}

fn reason_few() -> Words {
    w(
        "diperlukan sedikitnya dua kasus lengkap",
        "at least two complete cases are needed",
    )
}

pub(crate) struct MauchlySphericity;

impl Method for MauchlySphericity {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.assumptions.mauchly_sphericity",
            "Uji sferisitas Mauchly untuk pengukuran berulang",
            "Mauchly's test of sphericity for repeated measures",
        )
        .with_description(
            "Menguji sferisitas pengukuran berulang yang diberikan sebagai satu variabel untuk \
             tiap waktu pengukuran, pada kasus lengkap; epsilon Greenhouse-Geisser dan \
             Huynh-Feldt mengoreksi derajat bebas bila sferisitas dilanggar.",
            "Tests the sphericity of repeated measures given as one variable per measurement \
             occasion, on complete cases; the Greenhouse-Geisser and Huynh-Feldt epsilons \
             correct the degrees of freedom when sphericity is violated.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel pengukuran", "Measurement variables"))
        .with_reference(
            Reference::new(
                "mauchly_1940",
                "Mauchly, J. W. (1940). Significance test for sphericity of a normal n-variate \
                 distribution. Annals of Mathematical Statistics, 11(2), 204-209.",
                "Statistik W dan distribusi nolnya.",
                "The W statistic and its null distribution.",
            )
            .with_doi("10.1214/aoms/1177731915")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "box_1954",
                "Box, G. E. P. (1954). Some theorems on quadratic forms applied in the study of \
                 analysis of variance problems, I. Effect of inequality of variance in the \
                 one-way classification. Annals of Mathematical Statistics, 25(2), 290-302.",
                "Hampiran chi-squared untuk W dan faktor koreksi epsilon.",
                "The chi-squared approximation for W and the epsilon correction factor.",
            )
            .with_doi("10.1214/aoms/1177728786")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "greenhouse_geisser_1959",
                "Greenhouse, S. W., & Geisser, S. (1959). On methods in the analysis of profile \
                 data. Psychometrika, 24(2), 95-112.",
                "Epsilon Greenhouse-Geisser.",
                "The Greenhouse-Geisser epsilon.",
            )
            .with_doi("10.1007/BF02289823")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "huynh_feldt_1976",
                "Huynh, H., & Feldt, L. S. (1976). Estimation of the Box correction for degrees of \
                 freedom from sample data in randomized block and split-plot designs. Journal of \
                 Educational Statistics, 1(1), 69-82.",
                "Epsilon Huynh-Feldt yang tidak terlalu konservatif.",
                "The less conservative Huynh-Feldt epsilon.",
            )
            .with_doi("10.3102/10769986001001069")
            .verified(),
        )
        .with_reference(zimmerman())
        .with_verification(
            VerificationLevel::Published,
            &[
                "The chi-squared transformation, df, p-value and Huynh-Feldt epsilon verified against three published worked examples (Mauchly W = 0.261, 0.312, 0.644)",
                "W and the Greenhouse-Geisser epsilon recomputed with an independent Python implementation; null distribution checked by simulation (P-101)",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_mauchly(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names = request.role(VARIABLES);
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        let mut table = crate::descriptives::table(
            "tests",
            w("Uji sferisitas Mauchly", "Mauchly's test of sphericity"),
            &crate::reg::scale_lead(cx),
        )
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")))
            .column(Column::num("w_stat", w("W", "W"), 4).bounded())
            .column(Column::num("chi2", w("χ²", "χ²"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")))
            .column(Column::num(
                "epsilon_gg",
                w("Epsilon GG", "GG epsilon"),
                4,
            ).bounded())
            .column(Column::num(
                "epsilon_hf",
                w("Epsilon HF", "HF epsilon"),
                4,
            ).bounded());
        table.probability_note(w(
            "Nilai p yang kecil menolak sferisitas: varians dari selisih antar pengukuran tidak \
             sama. Epsilon Greenhouse-Geisser (GG) dan Huynh-Feldt (HF) dipakai untuk mengoreksi \
             derajat bebas uji F, bukan untuk memilih uji berikutnya dari nilai p ini.",
            "A small p-value rejects sphericity: the variances of the differences between \
             measurements are not all equal. The Greenhouse-Geisser (GG) and Huynh-Feldt (HF) \
             epsilons correct the degrees of freedom of the F test; they are not used to choose \
             the next test from this p-value.",
        ));
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((80 * index / client_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let complete = group.complete(names)?;
            let complete_count = complete.iter().filter(|&&row| row).count();
            let mut columns = Vec::new();
            let mut weighted = false;
            for name in names {
                let values = group.values(name, |_| true, |row| complete[row])?;
                if let Some(weights) = &values.weights
                    && weights.iter().any(|&weight| weight != 1.0)
                {
                    weighted = true;
                }
                columns.push(values.values);
            }
            let n = complete_count as f64;
            let found = if !weighted && complete_count >= 2 {
                let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
                mauchly(&covariance(&refs), n)
            } else {
                None
            };
            let reason = if weighted {
                reason_weighted()
            } else if complete_count < 2 {
                reason_few()
            } else {
                reason_singular()
            };
            let mut line = split_cells(&group.split);
            let missing = (complete.len() - complete_count) as f64;
            match found {
                Some(test) => line.extend([
                    Cell::Number(n),
                    Cell::Number(missing),
                    Cell::Number(test.w),
                    Cell::Number(test.chi2),
                    Cell::Number(test.df),
                    Cell::Number(test.p),
                    Cell::Number(test.epsilon_gg),
                    Cell::Number(test.epsilon_hf),
                ]),
                None => line.extend(
                    [Cell::Number(n), Cell::Number(missing)]
                        .into_iter()
                        .chain(std::iter::repeat_n(Cell::Undefined(reason), 6))
                        .collect::<Vec<_>>(),
                ),
            }
            table.row(line);
        }
        result.push(table.build());
        Ok(result)
    }
}
