use std::ops::{Index, IndexMut};

use crate::error::LinalgError;
use crate::kernels;

/// Dense matrix of `f64` in column-major order.
///
/// ```
/// use stat_linalg::Matrix;
///
/// let a = Matrix::from_rows(2, 2, &[1.0, 2.0, 3.0, 4.0]).unwrap();
/// assert_eq!(a[(0, 1)], 2.0);
/// assert_eq!(a.multiply_vector(&[1.0, 1.0]).unwrap(), vec![3.0, 7.0]);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    columns: usize,
    data: Vec<f64>,
}

impl Matrix {
    pub fn zeros(rows: usize, columns: usize) -> Self {
        Self {
            rows,
            columns,
            data: vec![0.0; rows * columns],
        }
    }

    pub fn identity(order: usize) -> Self {
        Self::from_fn(order, order, |i, j| if i == j { 1.0 } else { 0.0 })
    }

    pub fn from_fn(rows: usize, columns: usize, value: impl Fn(usize, usize) -> f64) -> Self {
        let mut matrix = Self::zeros(rows, columns);
        for j in 0..columns {
            for i in 0..rows {
                matrix[(i, j)] = value(i, j);
            }
        }
        matrix
    }

    /// Builds a matrix from values listed row by row.
    pub fn from_rows(rows: usize, columns: usize, values: &[f64]) -> Result<Self, LinalgError> {
        check_length(rows, columns, values.len())?;
        Ok(Self::from_fn(rows, columns, |i, j| values[i * columns + j]))
    }

    /// Builds a matrix from values listed column by column, without copying them.
    pub fn from_columns(rows: usize, columns: usize, data: Vec<f64>) -> Result<Self, LinalgError> {
        check_length(rows, columns, data.len())?;
        Ok(Self {
            rows,
            columns,
            data,
        })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn column(&self, j: usize) -> &[f64] {
        &self.data[j * self.rows..(j + 1) * self.rows]
    }

    pub fn column_mut(&mut self, j: usize) -> &mut [f64] {
        &mut self.data[j * self.rows..(j + 1) * self.rows]
    }

    /// Two different columns, `first < second`.
    pub(crate) fn column_pair_mut(
        &mut self,
        first: usize,
        second: usize,
    ) -> (&mut [f64], &mut [f64]) {
        debug_assert!(first < second);
        let (left, right) = self.data.split_at_mut(second * self.rows);
        (
            &mut left[first * self.rows..(first + 1) * self.rows],
            &mut right[..self.rows],
        )
    }

    pub(crate) fn swap_columns(&mut self, first: usize, second: usize) {
        if first != second {
            let (a, b) = self.column_pair_mut(first.min(second), first.max(second));
            a.swap_with_slice(b);
        }
    }

    pub fn transpose(&self) -> Self {
        Self::from_fn(self.columns, self.rows, |i, j| self[(j, i)])
    }

    /// Matrix product.
    pub fn multiply(&self, other: &Self) -> Result<Self, LinalgError> {
        if self.columns != other.rows {
            return Err(LinalgError::Shape(format!(
                "{} x {} times {} x {}",
                self.rows, self.columns, other.rows, other.columns
            )));
        }
        let mut product = Self::zeros(self.rows, other.columns);
        for j in 0..other.columns {
            let target = product.column_mut(j);
            for k in 0..self.columns {
                kernels::axpy(other[(k, j)], self.column(k), target);
            }
        }
        Ok(product)
    }

    /// Matrix times vector.
    pub fn multiply_vector(&self, vector: &[f64]) -> Result<Vec<f64>, LinalgError> {
        if self.columns != vector.len() {
            return Err(LinalgError::Shape(format!(
                "{} x {} times a vector of length {}",
                self.rows,
                self.columns,
                vector.len()
            )));
        }
        let mut product = vec![0.0; self.rows];
        for (j, &factor) in vector.iter().enumerate() {
            kernels::axpy(factor, self.column(j), &mut product);
        }
        Ok(product)
    }

    /// Square root of the sum of squared entries.
    pub fn frobenius_norm(&self) -> f64 {
        kernels::norm(&self.data)
    }

    pub(crate) fn max_abs(&self) -> f64 {
        kernels::max_abs(&self.data)
    }

    pub(crate) fn check_finite(&self) -> Result<(), LinalgError> {
        match self.data.iter().position(|value| !value.is_finite()) {
            Some(index) => Err(LinalgError::NonFinite {
                row: index % self.rows,
                column: index / self.rows,
            }),
            None => Ok(()),
        }
    }

    pub(crate) fn check_square(&self) -> Result<(), LinalgError> {
        if self.rows == self.columns {
            Ok(())
        } else {
            Err(LinalgError::Shape(format!(
                "a square matrix is required, not {} x {}",
                self.rows, self.columns
            )))
        }
    }

    /// Checks that the matrix is square, finite and symmetric up to rounding.
    pub(crate) fn check_symmetric(&self) -> Result<(), LinalgError> {
        self.check_square()?;
        self.check_finite()?;
        let limit = 1e-12 * self.max_abs();
        for j in 0..self.columns {
            for i in 0..j {
                if (self[(i, j)] - self[(j, i)]).abs() > limit {
                    return Err(LinalgError::NotSymmetric { row: i, column: j });
                }
            }
        }
        Ok(())
    }
}

fn check_length(rows: usize, columns: usize, length: usize) -> Result<(), LinalgError> {
    if length == rows * columns {
        Ok(())
    } else {
        Err(LinalgError::Shape(format!(
            "{length} values for a {rows} x {columns} matrix"
        )))
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;

    #[inline]
    fn index(&self, (i, j): (usize, usize)) -> &f64 {
        debug_assert!(i < self.rows);
        &self.data[j * self.rows + i]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    #[inline]
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut f64 {
        debug_assert!(i < self.rows);
        &mut self.data[j * self.rows + i]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_with_the_transpose_matches_a_hand_computed_example() {
        let a = Matrix::from_rows(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        let product = a.multiply(&a.transpose()).unwrap();
        let expected = Matrix::from_rows(2, 2, &[14.0, 32.0, 32.0, 77.0]).unwrap();
        assert_eq!(product, expected);
    }

    #[test]
    fn wrong_dimensions_are_reported() {
        let a = Matrix::zeros(2, 3);
        assert!(matches!(a.multiply(&a), Err(LinalgError::Shape(_))));
        let product = a.multiply_vector(&[1.0]);
        assert!(matches!(product, Err(LinalgError::Shape(_))));
        assert!(Matrix::from_rows(2, 2, &[1.0]).is_err());
    }
}
