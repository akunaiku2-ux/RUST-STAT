use stat_linalg::{Matrix, PivotedQr};

use crate::basis::OrthogonalPolynomials;

/// Coding of a factor with `k` categories in `k - 1` columns.
#[derive(Debug, Clone, PartialEq)]
pub enum Contrast {
    /// Every category against a reference; without a name, the first one.
    Treatment { reference: Option<String> },
    /// Every category except the last against the mean of all.
    Sum,
    /// Every category against the mean of the earlier ones.
    Helmert,
    /// Every category against the previous one.
    Difference,
    /// Trends over ordered categories; without scores they are equally spaced.
    Polynomial { scores: Option<Vec<f64>> },
    /// One row per category.
    Custom(Matrix),
}

impl Contrast {
    /// One row per category and the names of the columns, or `None` if the contrast does not fit.
    pub(crate) fn matrix(&self, levels: &[String]) -> Option<(Matrix, Vec<String>)> {
        let k = levels.len();
        let named = |prefix: &str, skip: usize| -> Vec<String> {
            let kept = levels.iter().enumerate().filter(|(i, _)| *i != skip);
            kept.map(|(_, level)| format!("{prefix}{level}")).collect()
        };
        let c = |i: usize| i as f64;
        Some(match self {
            Self::Treatment { reference } => {
                let reference = match reference {
                    Some(name) => levels.iter().position(|level| level == name)?,
                    None => 0,
                };
                let matrix = Matrix::from_fn(k, k - 1, |i, j| {
                    f64::from(u8::from(i == j + usize::from(j >= reference)))
                });
                (matrix, named("T.", reference))
            }
            Self::Sum => {
                let matrix = Matrix::from_fn(k, k - 1, |i, j| {
                    if i == k - 1 {
                        -1.0
                    } else {
                        f64::from(u8::from(i == j))
                    }
                });
                (matrix, named("S.", k - 1))
            }
            Self::Helmert => {
                let matrix = Matrix::from_fn(k, k - 1, |i, j| match i {
                    _ if i <= j => -1.0,
                    _ if i == j + 1 => c(j + 1),
                    _ => 0.0,
                });
                (matrix, named("H.", 0))
            }
            Self::Difference => {
                let matrix = Matrix::from_fn(k, k - 1, |i, j| {
                    if i <= j {
                        -c(k - j - 1) / c(k)
                    } else {
                        c(j + 1) / c(k)
                    }
                });
                (matrix, named("D.", 0))
            }
            Self::Polynomial { scores } => {
                let scores = match scores {
                    Some(scores) if scores.len() == k => scores.clone(),
                    Some(_) => return None,
                    None => (0..k).map(c).collect(),
                };
                if scores.iter().any(|s| !s.is_finite()) {
                    return None;
                }
                let basis = OrthogonalPolynomials::new(&scores, None, k - 1)?;
                let rows: Vec<Vec<f64>> = scores.iter().map(|&s| basis.evaluate(s)).collect();
                let names = (1..k).map(|j| format!("P.{j}")).collect();
                (Matrix::from_fn(k, k - 1, |i, j| rows[i][j]), names)
            }
            Self::Custom(matrix) => {
                if matrix.rows() != k || matrix.columns() != k - 1 {
                    return None;
                }
                let with_constant =
                    Matrix::from_fn(k, k, |i, j| if j == 0 { 1.0 } else { matrix[(i, j - 1)] });
                if PivotedQr::new(&with_constant).ok()?.rank() < k {
                    return None;
                }
                (matrix.clone(), (1..k).map(|j| format!("C.{j}")).collect())
            }
        })
    }
}
