# VAR lag-order selection

Method ID: `econ.ts.lag_selection`. Profiles: `neutral`, `spss`, `stata`.

Computes AIC, BIC, HQIC and FPE for every VAR order from 0 to the maximum and reports the best order per criterion.

## When to use it

Use it to choose the lag order of a vector autoregression on the `variables` before fitting one: for every order from 0 to `max_lag` (default 12) it fits the VAR by equation-wise least squares on the maximal sample of that order and reports the information criteria AIC, BIC, HQIC and FPE. `trend` selects the deterministic terms. The `selected` table gives the best order under each criterion. The multivariate criteria use the log determinant of the maximum-likelihood residual covariance, so they are not the average of the single-equation criteria.

## Assumptions

- Each order uses its own maximal sample (the first `order` observations are lost), so the criteria across orders are computed on slightly different samples, as in the reference implementation.
- A criterion is undefined when the order leaves no degrees of freedom; the affected rows are flagged and cannot be selected.
- FPE is the multivariate final prediction error, the determinant form, not the per-equation one.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Deterministics | `trend` | `c`, `ct`, `t`, `ctt`, `n` | `c` |
| Maximum lag | `max_lag` | whole number, at least 0 | `0` |

## Output

- `criteria`: one row per lag order from 0 to `max_lag` with the number of observations and the AIC, BIC, HQIC and FPE values.
- `selected`: one row per criterion (aic, bic, hqic, fpe) with the lag order that minimises it.

## References

- Sims, C. A. (1980). Macroeconomics and reality. Econometrica, 48, 1-48. <https://doi.org/10.2307/1912017> Used for: The autoregression system and its lag-order criteria.

## Verification

T2, compared with published values.

- statsmodels VAR.select\_order on diff-log macrodata (realgdp, realcons, realinv; 202 observations), max\_lag 12: AIC selects 3, BIC selects 1, HQIC selects 1, FPE selects 3; observation counts by order 202, 201, 200, 199; see docs/literature/econ-ts.md
