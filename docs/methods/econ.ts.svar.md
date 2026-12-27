# Structural vector autoregression (SVAR)

Method ID: `econ.ts.svar`. Profiles: `neutral`, `spss`, `stata`.

Estimates a VAR and then identifies the structural form A y\_t = ... + B eps\_t: recursively (Cholesky) in closed form, or a free AB pattern estimated by concentrated likelihood.

## When to use it

Use it to give a VAR a structural reading: the reduced-form residuals are written as A u = B epsilon with epsilon uncorrelated, and the contemporaneous structure is identified either by a Cholesky ordering (`identification` `cholesky`, the default: the variables in the given order are ordered from most to least exogenous) or by an AB pattern (`ab`): `a_spec` and `b_spec` give the row-wise entries of A and B as comma-separated tokens, where `0` fixes an entry to zero, `1` fixes it to one and `E` leaves it free. `lags` and `trend` work as in the VAR; with `lags` 0 the order is chosen by BIC.

## Assumptions

- The Cholesky identification sets A = diag(L)^{-1} L and B = diag(L) from the lower Cholesky factor L of the residual covariance, so A has ones on the diagonal and B is lower triangular.
- The AB pattern is fitted by maximising the concentrated Gaussian likelihood of the reduced form, starting from the Cholesky solution; it needs at least k(k+1)/2 free entries across A and B, checked before the run.
- Coefficients of the underlying VAR are not repeated here; use `econ.ts.var` for them.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `trend` | `c`, `ct`, `t`, `ctt`, `n` | `c` |
| Lags | `lags` | whole number, at least 0 | `0` |
| Maximum lag | `max_lag` | whole number, at least 0 | `0` |
| Identification | `identification` | `cholesky`, `ab` | `cholesky` |
| A pattern (advanced) | `a_spec` | text | empty |
| B pattern (advanced) | `b_spec` | text | empty |

## Output

- `matrices`: one row per entry of the A and B matrices, with 1-based row and column indices and the value.
- `fit`: one row with the lag order, the number of observations and the log-likelihood of the reduced-form VAR.

## References

- Sims, C. A. (1980). Macroeconomics and reality. Econometrica, 48, 1-48. <https://doi.org/10.2307/1912017> Used for: The autoregression system and its lag-order criteria.

## Verification

T2, compared with published values.

- R vars SVAR printed results via the statsmodels BSD test suite on diff-log macrodata (realgdp, realcons, realinv), VAR(3), A lower-triangular ones, B diagonal: A21 -0.506802245, A31 -5.536056520, A32 3.04117686; B diagonal 0.0075756676, 0.00512051886, 0.020708948; see docs/literature/econ-ts.md
