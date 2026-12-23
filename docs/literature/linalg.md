# Dense linear algebra (specification for C-003)

- Status: prepared before C-003 starts; the task stays `TODO` and no code exists.
- Implementation target: `rust-core/stat-linalg` (ADR `METHODS-0001`).
- Convention: `eps = 2^-52` (`f64::EPSILON`), `u = eps/2`.

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Rank-revealing QR and its known defect | LAPACK Working Note 176 and arXiv 1910.05623 (extracts); LAPACK `slaqp2`, `dgeqpf` (BSD, extracts) | norm update formula and safe switch |
| Jacobi SVD, recent work | arXiv 2602.18134 (2026) and a page on zbzhou.com (extracts) | stopping rule, error bound, rotation |
| Tall data | Demmel et al. technical report (extract) | stability of the tree QR |
| Refinement for least squares | LAPACK Working Note 188 (extract) | augmented system and algorithm |
| Certified data | NIST StRD `Longley.dat`, `Filip.dat` | data and certified values |

Not opened yet: Golub (1965), Demmel and Veselić (1992), Drmač and Veselić (2008) in full, and
Higham (2002). C-003 reads the parts it implements.

## Householder QR with column pivoting

For a column `x`: `alpha = -sign(x_1) ||x||`, `v = x - alpha e_1`, `H = I - 2 v v^T / (v^T v)`.
The sign avoids cancellation. The norm is scaled so that it neither overflows nor underflows.

Pivoting takes the column with the largest remaining norm. Ties go to the lowest index, so the pivot
order is deterministic. The norms are updated after step `k` by

```
t   = max(0, 1 - (|r_kj| / w_j)^2)
w_j = w_j sqrt(t)                      if t (w_j / n_j)^2 > sqrt(eps)
w_j = n_j = norm computed again        otherwise
```

`n_j` is the last norm that was computed explicitly. The older test compared `1 + 0.05 t (w_j/n_j)^2`
with 1 and failed: the diagonal of `R` lost its order and the rank was badly underestimated (Drmač
and Bujanović 2008). The matrices of that paper become regression tests.

## Rank

Columns are scaled to unit norm before the factorisation, so the units of a variable do not matter. The
rank is the number of diagonal entries with `|r_kk| > tol |r_11|`, `tol = max(n, p) eps` as the starting
value. Filip has a scaled condition number near 5e9 and must be accepted as full rank.

Pivoted QR can miss a deficiency (Kahan's matrix). When `|r_pp / r_11|` is small but above the limit,
the singular values of `R` decide. A dropped column is always reported by name.

## Least squares and refinement

`min ||y - X b||` is solved from `R b = Q^T y`, never from `X^T X`. Standard errors come from
`R^-1`, without forming the inverse of `X^T X`.

Optional refinement on the augmented system, reusing the factorisation:

```
s = y - r - X b,    t = -X^T r                 (computed with double-double dot products)
solve  [ I  X ; X^T  0 ] [dr; db] = [s; t]
r = r + dr,  b = b + db
```

## What the NIST data allow

Largest relative error over all coefficients. The certified values were first recomputed with exact
rational arithmetic; the runs used a throwaway script outside the repository.

| Case | Longley | Filip |
|---|---|---|
| Condition number, columns scaled | 4.3e4 | 5.2e9 |
| Householder QR in `f64` | 1.4e-11 | 1.9e-8 |
| Exact solution for the design rounded to `f64` | 1.9e-15 | **2.5e-8** |
| QR with one refinement step | 1.9e-15 | 2.5e-8 |
| Filip, x centred at -6.25, QR, coefficients transformed back exactly | | 1.4e-13 |

Consequences:

1. Filip cannot reach the project tolerance of `1e-10` if the powers of `x` are stored as `f64`
   columns. The loss happens when the powers are rounded, before any solver runs. Refinement does not
   help, because it converges to the exact solution of the wrong problem.
2. The tolerance stays. C-011 builds polynomial terms from a centred variable (centre chosen so that
   `x - c` is exact, or kept in double-double) and transforms the coefficients back in double-double.
3. Longley passes with plain QR by one order of magnitude, which is thin. One refinement step is cheap
   and is the default for small problems; C-036 decides the size limit.
4. Tests of `stat-linalg` compare with the exact solution of the rounded design. Tests against NIST
   certified values belong to C-011.

## Tall data

Rows are split into blocks of fixed size, each block is factorised, and the `R` factors are combined
along a fixed binary tree. The method uses only orthogonal transformations and is as stable as
Householder QR. The tree depends on `n` and never on the number of threads, so the result is
identical for any thread count. Column pivoting is applied to the final `R`.

## Cholesky

`A = L L^T` for covariance matrices. A pivot below `n eps max(a_ii)` stops the factorisation with an
error that names the variable. Nothing is added to the diagonal silently. If a method needs the
nearest positive semidefinite matrix, it raises the eigenvalues below `delta` to `delta` (Cheng and
Higham 1998) and tells the user. The nearest correlation matrix is a different problem (Higham 2002,
IMA J.) and needs an iteration.

## SVD by one-sided Jacobi

Applied to `R^T` from the pivoted QR. For columns `p < q` with `a = ||x_p||^2`, `b = ||x_q||^2`,
`c = x_p^T x_q`:

```
skip if |c| <= tol sqrt(a b)
z = (b - a)/(2c),  t = sign(z)/(|z| + sqrt(1 + z^2)),  cs = 1/sqrt(1 + t^2),  sn = t cs
```

- `sign(0)` is 1; otherwise two columns of equal norm are never rotated.
- The secondary source consulted prints `cs = 1/(1+t^2)`, which is not a rotation. The formula above
  satisfies `cs^2 + sn^2 = 1`.
- `tol = sqrt(m) eps`. The sweep is row-cyclic, in a fixed order, with at most 60 sweeps; no
  convergence is an error, never a partial result.
- The relative error of each singular value is bounded by the condition number after column scaling,
  which can be far smaller than that of the matrix (Demmel and Veselić 1992).

Signs are fixed: the largest entry of each right singular vector is positive. This makes output
reproducible and is needed by PCA.

## Eigenvalues

- Symmetric: Jacobi for small orders, tridiagonal reduction with implicit QL for larger ones.
  Ascending order inside the crate; callers choose the display order.
- General real: balancing, Hessenberg reduction, shifted QR. Complex pairs are returned as exact
  conjugates.

## Tests

| Property | Limit |
|---|---|
| `||A P - Q R|| / ||A||`, `||Q^T Q - I||` | modest multiple of `max(m, n) eps` |
| `|r_11| >= |r_22| >= ...` | always, up to rounding |
| `||A - U S V^T|| / ||A||` | same limit, also for rank-deficient input |
| Permuting or rescaling columns | same rank and same fitted values |
| 1, 2 and 8 threads; scalar and AVX2 path | identical bits |
| NaN or infinity in the input | error, never NaN in an `Ok` result |

The constant in the limits is fixed when the tests are written and is not raised afterwards. The cases
from the `faer` reports (#265, #283, #285) are included.
