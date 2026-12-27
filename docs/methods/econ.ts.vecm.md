# Vector error-correction model

Method ID: `econ.ts.vecm`. Profiles: `neutral`, `spss`, `stata`.

Estimates a VECM by maximum likelihood: Π is decomposed into αβ' from the Johansen reduced-rank regression, together with the short-run Γ matrices and deterministics.

## When to use it

Use it to estimate a vector error-correction model for a system of integrated series that share cointegrating relations: the changes of the variables are regressed on the lagged levels through the cointegration space and on lagged changes, so long-run equilibrium and short-run dynamics are estimated jointly. `rank` is the number of cointegrating relations (default 1; 0 reduces to a VAR in differences), `k_ar_diff` the number of lagged differences (default 1), and `deterministic` places constants and trends inside the cointegration relation (`ci`, `li`, `cili`), outside it in the differences (`co`, `lo`, `colo`) or nowhere (`n`); the default is `co`, a constant outside the relation.

## Assumptions

- Estimation is the Gaussian maximum-likelihood reduced-rank regression of the reference implementation: the sample loses the pre-sample of each lag (T = n - p with p = k_ar_diff + 1), differences and lagged levels are residualised on the short-run regressors, and the cointegration space comes from the generalised eigenvalues, normalised so the top block of beta is the identity.
- Trend timing follows the reference convention (inside the relation j + p, outside j + p + 1 at estimation index j), which is why matching its printed values exactly needs this placement.
- The reported log-likelihood uses the ML residual covariance sigma_u = RSS/T.
- Rank 0 gives empty alpha and beta tables and a VAR in differences. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Cointegration rank | `rank` | whole number, at least 0 | `1` |
| AR difference lags | `k_ar_diff` | whole number, at least 0 | `1` |
| Deterministics | `deterministic` | `n`, `co`, `ci`, `lo`, `li`, `colo`, `cili` | `co` |

## Output

- `alpha`: one row per equation variable and cointegration column with the adjustment (loading) coefficient.
- `beta`: one row per variable or inside-relation deterministic term and column with the cointegrating coefficient, the top r rows forming an identity block.
- `gamma`: one row per equation and short-run term (`lag{i}_{var}`, `const`, `trend`) with the coefficient.
- `fit`: one row with the rank, the lag count, the estimation sample size and the log-likelihood.

## References

- Johansen, S. (1988). Statistical analysis of cointegration vectors. Journal of Economic Dynamics and Control, 12, 231-254. <https://doi.org/10.1016/0165-1889(88)90041-3> Used for: The trace and maximum-eigenvalue likelihood-ratio statistics.
- Engle, R. F., & Granger, C. W. J. (1987). Co-integration and error correction: representation, estimation, and testing. Econometrica, 55, 251-276. <https://doi.org/10.2307/1913236> Used for: The Engle-Granger two-step cointegration test.

## Verification

T2, compared with published values.

- statsmodels VECM on log macrodata levels (realgdp, realcons, realinv), rank 1, k\_ar\_diff 1, deterministic co: alpha -0.0005697308/0.0001281545/-0.0071397585, beta 1/-20.0969063879/15.6607698598, log-likelihood 1972.6571071290368; see docs/literature/econ-ts.md
