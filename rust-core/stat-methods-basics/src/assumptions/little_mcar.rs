//! `general.assumptions.little_mcar`: Little's chi-squared test of missing completely at random,
//! with means and covariances estimated by EM under a multivariate normal model.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use super::PROFILES;
use super::mahalanobis_outliers::validate_variables;
use crate::descriptives::table;
use crate::frame::{groups, numeric_slot, result_of, split_cells, unknown, w};
use crate::reg::reason_weighted;
use crate::reliability::covariance;

const VARIABLES: &str = "variables";

/// Little's MCAR test: the statistic, its degrees of freedom and p-value, with the EM run behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LittleMcar {
    /// The chi-squared statistic `d2`.
    pub chi2: f64,
    /// Sum over patterns of the observed variables, minus the number of variables.
    pub df: f64,
    /// The p-value.
    pub p: f64,
    /// The number of missing-value patterns with at least one observed variable.
    pub patterns: usize,
    /// EM iterations run.
    pub iterations: usize,
    /// Whether EM met the convergence tolerance.
    pub converged: bool,
}

/// One distinct set of observed variables and the rows that have it.
struct Pattern {
    observed: Vec<usize>,
    rows: Vec<usize>,
    means: Vec<f64>,
}

fn submatrix(matrix: &Matrix, index: &[usize]) -> Matrix {
    Matrix::from_fn(index.len(), index.len(), |i, j| {
        matrix[(index[i], index[j])]
    })
}

fn logdet(chol: &Cholesky, order: usize) -> f64 {
    let l = chol.l();
    (0..order).map(|i| 2.0 * libm::log(l[(i, i)])).sum()
}

/// The observed-data log-likelihood of the rows under `(mean, sigma)`, over the given patterns.
fn log_likelihood(
    rows: &[Vec<f64>],
    patterns: &[Pattern],
    mean: &[f64],
    sigma: &Matrix,
) -> Option<f64> {
    let mut total = 0.0;
    let ln_2pi = libm::log(std::f64::consts::TAU);
    for pattern in patterns {
        let sub = submatrix(sigma, &pattern.observed);
        let chol = Cholesky::new(&sub).ok()?;
        let k = pattern.observed.len() as f64;
        let mut quad = 0.0;
        for &i in &pattern.rows {
            let diff: Vec<f64> = pattern
                .observed
                .iter()
                .map(|&j| rows[i][j] - mean[j])
                .collect();
            let sol = chol.solve(&diff).ok()?;
            quad += diff.iter().zip(&sol).map(|(d, s)| d * s).sum::<f64>();
        }
        total += -0.5
            * (pattern.rows.len() as f64 * (k * ln_2pi + logdet(&chol, pattern.observed.len()))
                + quad);
    }
    Some(total)
}

/// Little's MCAR test of `rows`, where `NaN` marks a missing value. Means and covariances come
/// from EM under multivariate normality (ignorable missingness). `None` when a variable has
/// fewer than two observed values or no variation, when the patterns leave no degrees of
/// freedom, or when EM reaches a singular covariance.
pub fn little_mcar(rows: &[Vec<f64>]) -> Option<LittleMcar> {
    let p = rows.first().map_or(0, Vec::len);
    if p < 2 {
        return None;
    }
    // Group the rows by their observed variables; all-missing rows carry no information.
    let mut patterns: Vec<Pattern> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let observed: Vec<usize> = (0..p).filter(|&j| !row[j].is_nan()).collect();
        if observed.is_empty() {
            continue;
        }
        match patterns.iter_mut().find(|pat| pat.observed == observed) {
            Some(pat) => pat.rows.push(i),
            None => patterns.push(Pattern {
                observed,
                rows: vec![i],
                means: Vec::new(),
            }),
        }
    }
    if patterns.is_empty() {
        return None;
    }
    let df: f64 = patterns
        .iter()
        .map(|pat| pat.observed.len() as f64)
        .sum::<f64>()
        - p as f64;
    if df <= 0.0 {
        return None;
    }
    for pat in &mut patterns {
        let means: Vec<f64> = pat
            .observed
            .iter()
            .map(|&j| {
                sum(&pat.rows.iter().map(|&i| rows[i][j]).collect::<Vec<_>>())
                    / pat.rows.len() as f64
            })
            .collect();
        pat.means = means;
    }
    // Every variable needs at least two observed values with positive variance.
    let mut mean = vec![0.0; p];
    let mut variance = vec![0.0; p];
    for j in 0..p {
        let observed: Vec<f64> = rows
            .iter()
            .map(|row| row[j])
            .filter(|x| !x.is_nan())
            .collect();
        if observed.len() < 2 {
            return None;
        }
        mean[j] = sum(&observed) / observed.len() as f64;
        variance[j] = observed
            .iter()
            .map(|x| (x - mean[j]) * (x - mean[j]))
            .sum::<f64>()
            / (observed.len() - 1) as f64;
        if variance[j].partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
    }
    // Start at the complete cases when they determine a covariance matrix, else at the diagonal.
    let complete: Vec<Vec<f64>> = rows
        .iter()
        .filter(|row| row.iter().all(|x| !x.is_nan()))
        .cloned()
        .collect();
    let mut sigma = Matrix::from_fn(p, p, |i, j| if i == j { variance[i] } else { 0.0 });
    if complete.len() >= 2 {
        let cols: Vec<Vec<f64>> = (0..p)
            .map(|j| complete.iter().map(|row| row[j]).collect())
            .collect();
        let cov = covariance(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>());
        if Cholesky::new(&cov).is_ok() {
            sigma = cov;
            for j in 0..p {
                mean[j] = sum(&cols[j]) / cols[j].len() as f64;
            }
        }
    }
    let n: f64 = patterns.iter().map(|pat| pat.rows.len() as f64).sum();
    let mut ll = log_likelihood(rows, &patterns, &mean, &sigma)?;
    let mut iterations = 0;
    let mut converged = false;
    for _ in 0..10_000 {
        iterations += 1;
        let mut s1 = vec![0.0; p];
        let mut s2 = vec![0.0; p * p];
        for pat in &patterns {
            let obs = &pat.observed;
            let mis: Vec<usize> = (0..p).filter(|j| !obs.contains(j)).collect();
            // Conditional moments of the missing variables given the observed ones.
            let mut cond = vec![vec![0.0; mis.len()]; mis.len()];
            let mut gain = vec![vec![0.0; obs.len()]; mis.len()];
            if !mis.is_empty() && !obs.is_empty() {
                let chol = Cholesky::new(&submatrix(&sigma, obs)).ok()?;
                for (t, &m) in mis.iter().enumerate() {
                    let column: Vec<f64> = obs.iter().map(|&o| sigma[(o, m)]).collect();
                    let sol = chol.solve(&column).ok()?;
                    gain[t] = sol;
                }
                for (s, &ms) in mis.iter().enumerate() {
                    for (t, &mt) in mis.iter().enumerate() {
                        let explained: f64 = obs
                            .iter()
                            .zip(&gain[t])
                            .map(|(&o, &g)| sigma[(ms, o)] * g)
                            .sum();
                        cond[s][t] = sigma[(ms, mt)] - explained;
                    }
                }
            } else if !mis.is_empty() {
                for (s, &ms) in mis.iter().enumerate() {
                    for (t, &mt) in mis.iter().enumerate() {
                        cond[s][t] = sigma[(ms, mt)];
                    }
                }
            }
            for &i in &pat.rows {
                let mut filled = mean.clone();
                for &j in obs {
                    filled[j] = rows[i][j];
                }
                for (t, &m) in mis.iter().enumerate() {
                    let shift: f64 = obs
                        .iter()
                        .zip(&gain[t])
                        .map(|(&o, &g)| g * (rows[i][o] - mean[o]))
                        .sum();
                    filled[m] = mean[m] + shift;
                }
                for a in 0..p {
                    s1[a] += filled[a];
                    for b in 0..p {
                        s2[a * p + b] += filled[a] * filled[b];
                    }
                }
                for (s, &ms) in mis.iter().enumerate() {
                    for (t, &mt) in mis.iter().enumerate() {
                        s2[ms * p + mt] += cond[s][t];
                    }
                }
            }
        }
        let new_mean: Vec<f64> = s1.iter().map(|x| x / n).collect();
        let new_sigma = Matrix::from_fn(p, p, |a, b| {
            0.5 * (s2[a * p + b] + s2[b * p + a]) / n - new_mean[a] * new_mean[b]
        });
        let new_ll = log_likelihood(rows, &patterns, &new_mean, &new_sigma)?;
        mean = new_mean;
        sigma = new_sigma;
        if (new_ll - ll).abs() <= 1e-12 * (1.0 + new_ll.abs()) {
            converged = true;
            break;
        }
        ll = new_ll;
    }
    let mut chi2 = 0.0;
    for pat in &patterns {
        let sub = submatrix(&sigma, &pat.observed);
        let chol = Cholesky::new(&sub).ok()?;
        let diff: Vec<f64> = pat
            .means
            .iter()
            .zip(&pat.observed)
            .map(|(xbar, &j)| xbar - mean[j])
            .collect();
        let sol = chol.solve(&diff).ok()?;
        let quad: f64 = diff.iter().zip(&sol).map(|(d, s)| d * s).sum();
        chi2 += pat.rows.len() as f64 * quad;
    }
    Some(LittleMcar {
        chi2,
        df,
        p: ChiSquared::new(df).map_or(f64::NAN, |law| law.sf(chi2)),
        patterns: patterns.len(),
        iterations,
        converged,
    })
}

fn reason_no_missing() -> Words {
    w("tidak ada nilai yang hilang", "there are no missing values")
}

fn reason_df() -> Words {
    w(
        "pola yang teramati tidak menyisakan derajat bebas",
        "the observed patterns leave no degrees of freedom",
    )
}

fn reason_singular() -> Words {
    w(
        "taksiran kovarians EM singular",
        "the EM covariance estimate is singular",
    )
}

pub(crate) struct LittleMcarTest;

impl Method for LittleMcarTest {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.assumptions.little_mcar",
            "Uji MCAR Little",
            "Little's MCAR test",
        )
        .with_description(
            "Menguji apakah data hilang sepenuhnya acak (MCAR) dengan statistik chi-squared \
             Little, memakai rata-rata dan kovarians yang ditaksir EM dalam model normal \
             multivariat.",
            "Tests whether the data are missing completely at random (MCAR) with Little's \
             chi-squared statistic, using means and covariances estimated by EM under a \
             multivariate normal model.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_reference(
            Reference::new(
                "little_1988",
                "Little, R. J. A. (1988). A test of missing completely at random for \
                 multivariate data with missing values. Journal of the American Statistical \
                 Association, 83(404), 1198-1202.",
                "Statistik uji dan derajat bebasnya.",
                "The test statistic and its degrees of freedom.",
            )
            .with_doi("10.1080/01621459.1988.10478722")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "rubin_1976",
                "Rubin, D. B. (1976). Inference and missing data. Biometrika, 63(3), 581-592.",
                "Mekanisme data hilang dan taksiran yang dapat diabaikan (ignorable) untuk EM.",
                "Missing-data mechanisms and the ignorable likelihood used by EM.",
            )
            .with_doi("10.1093/biomet/63.3.581")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "airquality data set (R datasets): chi2 = 35.106, df = 14, p = 0.00142, 4 patterns, as printed by naniar mcar_test (P-101)",
                "EM estimates recomputed with an independent Python implementation; the MCAR null distribution checked by simulation",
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
        let mut tests = table(
            "tests",
            w("Uji MCAR Little", "Little's MCAR test"),
            &crate::reg::scale_lead(cx),
        )
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("patterns", w("Pola", "Patterns")))
        .column(Column::num("chi2", w("χ²", "χ²"), 3))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("p", "p")));
        tests.probability_note(w(
            "Nilai p yang kecil menolak MCAR: pola hilang berkaitan dengan data yang teramati \
             (atau dengan nilai yang hilang sendiri). Nilai p yang besar tidak membuktikan MCAR; \
             uji ini tidak dapat membedakan MAR dari MNAR.",
            "A small p-value rejects MCAR: the missing patterns are related to the observed data \
             (or to the missing values themselves). A large p-value does not prove MCAR; this \
             test cannot distinguish MAR from MNAR.",
        ));
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((80 * index / client_groups.len()) as u8, "groups");
            cx.check_cancelled()?;
            let mut columns: Vec<Vec<f64>> = Vec::new();
            for name in names {
                let column = group.data.column(name).ok_or_else(|| unknown(name))?;
                let numeric = column.numeric().ok_or_else(|| {
                    EngineError::new(
                        ErrorCode::TypeMismatch,
                        format!("Variabel \"{name}\" tidak berisi angka."),
                        format!("Variable \"{name}\" does not contain numbers."),
                    )
                })?;
                columns.push(numeric.into_owned());
            }
            let mut rows: Vec<Vec<f64>> = Vec::new();
            let mut weighted = false;
            let mut any_missing = false;
            for row in 0..group.data.n_rows() {
                let weight = group.weight(row);
                if weight == 0.0 {
                    continue;
                }
                weighted |= weight != 1.0;
                let values: Vec<f64> = columns.iter().map(|column| column[row]).collect();
                any_missing |= values.iter().any(|x| x.is_nan());
                rows.push(values);
            }
            let n = rows.len();
            // Patterns with at least one observed variable, for the count and degrees of freedom.
            let mut seen: Vec<Vec<bool>> = Vec::new();
            for row in &rows {
                let mask: Vec<bool> = row.iter().map(|x| !x.is_nan()).collect();
                if mask.iter().any(|&x| x) && !seen.contains(&mask) {
                    seen.push(mask);
                }
            }
            let df: f64 = seen
                .iter()
                .map(|m| m.iter().filter(|&&x| x).count() as f64)
                .sum::<f64>()
                - names.len() as f64;
            let reason: Option<Words> = if weighted {
                Some(reason_weighted())
            } else if !any_missing {
                Some(reason_no_missing())
            } else if df <= 0.0 {
                Some(reason_df())
            } else {
                None
            };
            let found = reason.as_ref().map_or_else(|| little_mcar(&rows), |_| None);
            let mut line = split_cells(&group.split);
            line.push(Cell::Number(n as f64));
            line.push(Cell::Number(seen.len() as f64));
            match found {
                Some(test) => {
                    if !test.converged {
                        result.warn(
                            "W_EM_NOT_CONVERGED",
                            "Algoritma EM untuk uji MCAR Little tidak konvergen dalam batas \
                             iterasi; nilai p dapat kurang akurat.",
                            "The EM algorithm for Little's MCAR test did not converge within the \
                             iteration limit; p-values may be less accurate.",
                        );
                    }
                    line.push(Cell::Number(test.chi2));
                    line.push(Cell::Number(test.df));
                    line.push(Cell::Number(test.p));
                }
                None => {
                    let reason = reason.unwrap_or_else(reason_singular);
                    line.extend(vec![Cell::Undefined(reason); 3]);
                }
            }
            tests.row(line);
        }
        result.push(tests.build());
        Ok(result)
    }
}
