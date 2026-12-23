# Optimisation, nonlinear least squares and integration (C-009)

- Implementation: `rust-core/stat-optim` (minimisation, derivatives), `rust-core/stat-math/src/integrate.rs`,
  `rust-core/stat-math/src/root.rs` (root finding, C-008).
- Convention: `f` is minimised, `g` is its gradient, `p` a search direction, `eps = 2^-52`.

## Search log (2026-12-23)

| Purpose | Query | Source | Verified |
|---|---|---|---|
| Line search, primary source | Moré-Thuente line search | preprint MCS-P330-1092 (search extract) | strong Wolfe conditions, constants for quasi-Newton methods |
| Line search near rounding level | Hager-Zhang approximate Wolfe conditions | Hager and Zhang survey, `cgsurvey.pdf`, part 1 (opened) | the approximate conditions and why the ordinary ones stop at `sqrt(eps)` |
| Quadrature: rules and error estimate | QUADPACK, Gauss-Kronrod nodes | QUADPACK documentation (extract) | bisection of the worst interval, mapping of infinite ranges, error formula |
| Simplex method: corrections and recent parameters | Nelder-Mead restart; Gao and Han adaptive parameters | extracts of Kelley's preprint `crsc-tr97-2` and of Gao and Han | known stagnation, coefficients for more dimensions |
| Least squares: implementation conventions | MINPACK `lmder` | `fortran-lang.github.io/minpack` (extract, permissive licence) | scaling, gain ratio thresholds |
| Certified values | NIST StRD nonlinear regression | `nls_info.shtml`, `Roszman1.dat`, `MGH09.dat` (opened) | 128-bit values, evaluation rules, second minimum of MGH09 |

Works known from extracts or metadata only are named in `docs/research/methods-bibliography.md`. No GPL
source was opened: for GSL, gretl and R packages not even the source was searched.

## Line search

Accept a step `a` along `p`, with `phi(a) = f(x + a p)`, `delta = 1e-4` and `sigma = 0.9`, if

```text
phi(a) <= phi(0) + delta a phi'(0)   and   phi'(a) >= sigma phi'(0)                    (Wolfe)
phi(a) <= phi(0) + 1e-12 |phi(0)|    and   (2 delta - 1) phi'(0) >= phi'(a) >= sigma phi'(0)
                                                                          (approximate Wolfe)
```

Function values near a minimum differ by less than their rounding errors once the parameter error is
about `sqrt(eps)`. The second pair relies on slopes there and reaches errors near `eps`.

A bracket is kept whose lower end decreases enough but is too steep, and whose upper end does not
decrease enough or is not finite. New steps come from cubic interpolation (secant of the slopes at
rounding level), stay 10% away from both ends, and every fourth step halves the bracket. A step into a
region without finite values is cut to a tenth.

## BFGS, L-BFGS, Newton

- BFGS updates a dense inverse Hessian that starts as `(s'y / y'y) I`; L-BFGS keeps ten pairs `(s, y)`.
  Pairs with `s'y <= eps |s| |y|` are skipped. If no step is found, the approximation is dropped once.
- Newton scales the Hessian to a unit diagonal and uses Cholesky. If that fails, eigenvalues are
  replaced by `max(|lambda|, 1e-8 max |lambda|)`. A stationary point whose Hessian has an eigenvalue
  below `-1e-8 max |lambda|` is reported as an error, not as a minimum.

The search ends successfully if one of these holds, with
`relative gradient = max_j |g_j| max(|x_j|, 1) / max(|f|, 1)`:

1. relative gradient at most `1e-14`;
2. `-g'p / 2 <= 1e-18 |f|` and relative gradient at most `1e-6`. For a negative log likelihood,
   `-g'p` is the squared distance to the estimate in standard errors;
3. the line search fails, `-g'p <= 1e-10 max(|f|, 1)` and relative gradient at most `1e-6`: rounding.

After case 2, one more full step is taken if it reduces the gradient. Anything else is an error that
carries the best point.

## Nelder-Mead

Coefficients of Gao and Han for `n >= 2` parameters: reflection 1, expansion `1 + 2/n`, contraction
`3/4 - 1/(2n)`, shrinkage `1 - 1/n`. One parameter uses the values for `n = 2`, which are the original
ones. Ties follow Lagarias et al. (1998).

The method can stagnate at points that are not minima. Kelley's remedy needs a simplex gradient; here the
search is simply restarted from the best point with a full-size simplex of the opposite orientation
until a restart improves the value by less than `1e-14` relative. This makes stagnation unlikely but is
no proof of a minimum. The simplex counts as a point below `1e-9` of the parameters (or `1e-12` of the
first step, for parameters near 0).

## Levenberg-Marquardt

At `x` with residuals `r` and Jacobian `J`, let `D` hold the largest column norms of `J` seen so far, and
`J D^-1 = U S V'` (through a QR factorisation of `[J | r]`), `c = U'r`. In the coordinates `V' D (x_new - x)`:

```text
step(lambda) = -S c / (S^2 + lambda),     |step| <= radius
```

`lambda = 0` if the Gauss-Newton step fits into the region (10% excess allowed), otherwise it is found by
Newton's method on `1 / |step|`. With the ratio of actual to predicted reduction: accept from `1e-4`,
shrink the region up to `1/4`, grow it from `3/4`. The first radius is `|D x|`.

Singular values up to `n eps S_1` count as zero. The rank is returned, because estimates of a deficient
model are not unique.

Stopping uses the relative offset `|c| / |r|`, a simpler relative of the criterion of Bates and Watts:
the part of the residuals that the tangent plane could still explain.

- offset at most `1e-11`, or a Gauss-Newton step below `1e-14 |D x|` (exact fits);
- once `offset^2 < 1e-13`, sums of squares cannot rank two points any more. Full Gauss-Newton steps are
  then taken as long as the offset falls; after four steps without a better offset the best point is
  returned (`Rounding`);
- if the region shrinks to nothing at an offset below `1e-5`, the same steps are taken from there. This
  happens if the residuals are tiny compared with the data (Lanczos3), because the noise in the sum of
  squares is then far above `1e-13`;
- if the region shrinks to nothing elsewhere: success if the Gauss-Newton step is below `1e-9 |D x|`, or if
  `|D^-1 J'r| <= 1e-6 |r|`. The second case occurs at minima where `J` is nearly singular, such as those of
  Freudenstein-Roth and Jennrich-Sampson. The offset is large there, which callers can report.

Rejected in a prototype on all NIST problems: a first radius of 100 `|D x|` (the MINPACK default; BoxBOD
fails from start 1), 0.1 `|D x|` (Misra1b fails), column norms without the running maximum (divergence),
and stopping as soon as the offset no longer halves (errors up to 3e-6).

## Numerical derivatives

Central differences with steps `h`, `h/2`, `h/4` and two Richardson extrapolations, so the truncation error
is `O(h^6)`. `h = 0.006 max(|x|, 1)` for first and `0.012 max(|x|, 1)` for second derivatives. Exact derivatives
are preferred wherever a formula exists.

## Integration

21-point Kronrod rule with the embedded 10-point Gauss rule. Nodes and weights were computed from their
definition with 40 digits (exact up to degree 31) and agree with the published QUADPACK table. On each
interval, with `G`, `K` the two rules and `V` the integral of `|f - mean|`:

```text
error = max(V min(1, (200 |K - G| / V)^(3/2)), 2 eps integral of |f|)
```

The interval with the largest error is halved until the sum of the errors is at most
`max(absolute, relative |integral|)`, at most 2,000 intervals. Infinite ranges use `x = a + (1 - t) / t`.

Known limits: any rule of this kind can miss a peak between its nodes (Gonnet 2010); the extrapolation of
QUADPACK for singularities is not included, so a singularity is resolved well only at 0, where floating
point numbers are dense. Otherwise the tolerance is reported as not reached.

## Reference data and tests

- NIST StRD: 27 problems from both published starts and from the certified values, in
  `rust-core/stat-optim/tests/nist.json`. The numbers were copied as text from the `data/nist` directory of
  `ceres-solver`, because the build environment cannot reach NIST. That copy misprints `b1` of Roszman1 as
  `1.20196866396E-0`. The NIST original has `2.0196866396E-01`, and the value was corrected.
- Tolerances: half a unit in the last of the 11 printed digits plus `1e-10` relative for parameters and
  residual sums of squares. Standard errors: `1e-9`; `1e-7` for Lanczos2, Lanczos3 and MGH10 and `1e-6` for
  Bennett5, where they react strongly to the parameters.
- Lanczos1 is generated data whose residuals are rounding errors near 1e-13. Its parameters meet the
  tolerance, but the residual sum of squares and standard errors only agree to `1e-2` in `f64`.
- Moré, Garbow and Hillstrom: 11 problems, compared with the printed minima (six digits). Local minima
  named in the paper are accepted.
- Failures: saddle points, unbounded functions, wrong derivatives, undefined regions, redundant
  parameters, cancellation, iteration limits.
- Properties: random quadratics against the exact solution; Levenberg-Marquardt gives bit-identical
  results if a parameter is measured in other units (powers of 2); densities integrate to the
  distribution functions of C-008.
