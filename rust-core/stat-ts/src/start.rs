//! Unknown starting values as regression coefficients, estimated while the filter runs.

use std::f64::consts::PI;

use stat_linalg::Matrix;

use crate::state_space::dot;

/// Below this share of its terms the effect of unknown starting values counts as zero.
const NO_EFFECT: f64 = 1e-10;

/// Least squares for `delta = offset + known * eta + unknown * free`. The columns of `known` and
/// `unknown` are orthonormal; `eta` solves the triangular system in `rows`, whose last column is the
/// right-hand side. Nothing is known about `free`, which counts as zero.
#[derive(Debug, Clone)]
pub(crate) struct Start {
    offset: Vec<f64>,
    known: Vec<Vec<f64>>,
    unknown: Vec<Vec<f64>>,
    rows: Vec<Vec<f64>>,
    /// Effects of `unknown` on the states, one column each.
    factor: Vec<Vec<f64>>,
    /// `-2 log L` without the determinant of the triangle.
    deviance: f64,
}

/// What an observation says about the starting values.
pub(crate) enum Role {
    /// It determines a direction that was unknown before.
    New,
    /// It adds to what is known.
    Known,
    /// It has no error and no effect.
    None,
}

/// Estimate of the starting values and a root of its covariance.
#[derive(Debug, Clone)]
pub(crate) struct Estimate {
    pub values: Vec<f64>,
    pub root: Matrix,
}

impl Start {
    pub fn new(diffuse: &Matrix) -> Self {
        let q = diffuse.columns();
        let unit = |j: usize| (0..q).map(|i| f64::from(u8::from(i == j))).collect();
        Self {
            offset: vec![0.0; q],
            known: Vec::new(),
            unknown: (0..q).map(unit).collect(),
            rows: Vec::new(),
            factor: (0..q).map(|j| diffuse.column(j).to_vec()).collect(),
            deviance: 0.0,
        }
    }

    pub fn unknown(&self) -> usize {
        self.unknown.len()
    }

    pub fn offset(&self) -> &[f64] {
        &self.offset
    }

    pub fn advance(&mut self, transition: &Matrix) -> Result<(), stat_linalg::LinalgError> {
        for column in &mut self.factor {
            *column = transition.multiply_vector(column)?;
        }
        Ok(())
    }

    /// Adds the equation `innovation = load * delta + error`. The load is `row` times the current
    /// effect of `delta` on the states, whose rows had at most the lengths `sizes` so far. A
    /// `variance` of `None` stands for zero.
    pub fn add(
        &mut self,
        innovation: f64,
        load: &[f64],
        variance: Option<f64>,
        row: &[f64],
        sizes: &[f64],
    ) -> Role {
        let mut load_known: Vec<f64> = self.known.iter().map(|g| dot(g, load)).collect();
        let effect: Vec<f64> = self.factor.iter().map(|b| dot(b, row)).collect();
        let length = dot(&effect, &effect).sqrt();
        let bound: f64 = (row.iter().enumerate())
            .map(|(i, z)| z.abs() * self.factor.iter().map(|b| b[i] * b[i]).sum::<f64>().sqrt())
            .sum();
        let new = length > NO_EFFECT * bound;
        if new {
            // A reflection turns the effect into the last direction.
            let mut normal = effect;
            let last = normal.len() - 1;
            let sign = 1.0_f64.copysign(normal[last]);
            normal[last] += sign * length;
            reflect(&mut self.unknown, &normal);
            reflect(&mut self.factor, &normal);
            self.factor.pop();
            self.known.extend(self.unknown.pop());
            load_known.push(-sign * length);
            for row in &mut self.rows {
                let right = row.len() - 1;
                row.insert(right, 0.0);
            }
        }
        let rest = innovation - dot(load, &self.offset);
        self.deviance += match variance {
            Some(variance) => {
                let scale = variance.sqrt();
                let mut row: Vec<f64> = load_known.iter().map(|v| v / scale).collect();
                row.push(rest / scale);
                self.rows.push(row);
                libm::log(2.0 * PI) + libm::log(variance)
            }
            None => {
                let largest: f64 = row.iter().zip(sizes).map(|(z, s)| z.abs() * s).sum();
                let square = dot(&load_known, &load_known);
                if !new && square.sqrt() <= NO_EFFECT * largest {
                    return Role::None;
                }
                self.restrict(&load_known, rest, square);
                libm::log(2.0 * PI) + libm::log(square)
            }
        };
        self.triangularise();
        if new { Role::New } else { Role::Known }
    }

    /// Imposes `load * eta = value` and keeps the directions orthogonal to `load`.
    fn restrict(&mut self, load: &[f64], value: f64, square: f64) {
        let last = load.len() - 1;
        for (g, l) in self.known.iter().zip(load) {
            for (offset, g) in self.offset.iter_mut().zip(g) {
                *offset += g * l * value / square;
            }
        }
        let mut normal = load.to_vec();
        normal[last] += square.sqrt().copysign(load[last]);
        let length = dot(&normal, &normal);
        for row in &mut self.rows {
            let right = row[last + 1] - dot(&row[..=last], load) * value / square;
            let along = 2.0 * dot(&row[..=last], &normal) / length;
            for (entry, normal) in row.iter_mut().zip(&normal) {
                *entry -= along * normal;
            }
            row.truncate(last);
            row.push(right);
        }
        reflect(&mut self.known, &normal);
        self.known.pop();
    }

    /// Rotations make the system triangular again; the remaining right-hand sides are residuals.
    fn triangularise(&mut self) {
        let k = self.known.len();
        for j in 0..k {
            for i in j + 1..self.rows.len() {
                let (head, tail) = self.rows.split_at_mut(i);
                let (upper, lower) = (&mut head[j], &mut tail[0]);
                if lower[j] == 0.0 {
                    continue;
                }
                let length = libm::hypot(upper[j], lower[j]);
                let (c, s) = (upper[j] / length, lower[j] / length);
                for (u, l) in upper.iter_mut().zip(lower.iter_mut()).skip(j) {
                    (*u, *l) = (c * *u + s * *l, c * *l - s * *u);
                }
                lower[j] = 0.0;
            }
        }
        for row in self.rows.drain(k..) {
            self.deviance += row[k] * row[k];
        }
    }

    pub fn log_likelihood(&self) -> f64 {
        let determinant: f64 = (self.rows.iter().enumerate())
            .map(|(j, row)| libm::log(row[j].abs()))
            .sum();
        -0.5 * self.deviance - determinant
    }

    pub fn estimate(&self) -> Estimate {
        let (q, k) = (self.offset.len(), self.known.len());
        let solve = |mut x: Vec<f64>| {
            for i in (0..k).rev() {
                let later: f64 = (i + 1..k).map(|j| self.rows[i][j] * x[j]).sum();
                x[i] = (x[i] - later) / self.rows[i][i];
            }
            // Back to the original directions.
            (0..q)
                .map(|i| self.known.iter().zip(&x).map(|(g, x)| g[i] * x).sum())
                .collect::<Vec<f64>>()
        };
        let mut values = solve(self.rows.iter().map(|row| row[k]).collect());
        for (value, offset) in values.iter_mut().zip(&self.offset) {
            *value += offset;
        }
        let mut root = Matrix::zeros(q, k);
        for j in 0..k {
            let unit = (0..k).map(|i| f64::from(u8::from(i == j))).collect();
            root.column_mut(j).copy_from_slice(&solve(unit));
        }
        Estimate { values, root }
    }
}

/// Reflects the rows of a matrix, given by its columns, at the plane with this normal vector.
fn reflect(columns: &mut [Vec<f64>], normal: &[f64]) {
    let square = dot(normal, normal);
    for i in 0..columns.first().map_or(0, Vec::len) {
        let along: f64 = columns.iter().zip(normal).map(|(c, n)| c[i] * n).sum();
        for (column, n) in columns.iter_mut().zip(normal) {
            column[i] -= 2.0 * along * n / square;
        }
    }
}
