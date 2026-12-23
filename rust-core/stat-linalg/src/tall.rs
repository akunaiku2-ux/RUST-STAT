//! QR of matrices with many rows, block by block (Demmel et al. 2012, doi:10.1137/080731992).
//!
//! The rows are cut into blocks whose size depends only on the dimensions of the matrix, and the
//! triangles are combined along a fixed binary tree. The number of threads cannot change the
//! result.

use rayon::prelude::*;

use crate::householder;
use crate::matrix::Matrix;

const MIN_BLOCK_ROWS: usize = 1024;

/// Upper trapezoidal QR factor of `[x | y]`, where every column is divided by its entry in `scales`
/// (the last entry belongs to `y`).
pub fn triangle(x: &Matrix, y: &[f64], scales: &[f64]) -> Matrix {
    let (n, width) = (x.rows(), x.columns() + 1);
    let block_rows = MIN_BLOCK_ROWS.max(4 * width);
    let starts: Vec<usize> = (0..n).step_by(block_rows).collect();
    let mut level: Vec<Matrix> = starts
        .par_iter()
        .map(|&start| {
            let rows = block_rows.min(n - start);
            let mut block = Matrix::zeros(rows, width);
            for j in 0..width {
                let source = if j + 1 < width { x.column(j) } else { y };
                let source = &source[start..start + rows];
                for (target, value) in block.column_mut(j).iter_mut().zip(source) {
                    *target = value / scales[j];
                }
            }
            reduce(block)
        })
        .collect();
    while level.len() > 1 {
        level = level
            .par_chunks(2)
            .map(|pair| match pair {
                [upper, lower] => reduce(stack(upper, lower)),
                _ => pair[0].clone(),
            })
            .collect();
    }
    level.pop().unwrap_or_else(|| Matrix::zeros(0, width))
}

fn stack(upper: &Matrix, lower: &Matrix) -> Matrix {
    let split = upper.rows();
    Matrix::from_fn(split + lower.rows(), upper.columns(), |i, j| {
        if i < split {
            upper[(i, j)]
        } else {
            lower[(i - split, j)]
        }
    })
}

/// Triangular factor without pivoting.
fn reduce(mut block: Matrix) -> Matrix {
    let (m, n) = (block.rows(), block.columns());
    for k in 0..m.min(n) {
        let tau = householder::reflect(&mut block.column_mut(k)[k..]);
        for j in k + 1..n {
            let (reflector, column) = block.column_pair_mut(k, j);
            householder::apply(&reflector[k + 1..], tau, &mut column[k..]);
        }
    }
    Matrix::from_fn(m.min(n), n, |i, j| if i <= j { block[(i, j)] } else { 0.0 })
}
