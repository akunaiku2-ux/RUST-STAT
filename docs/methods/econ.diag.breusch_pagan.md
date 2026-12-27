# Breusch-Pagan heteroskedasticity test

Method ID: `econ.diag.breusch_pagan`. Profiles: `neutral`, `spss`, `stata`.

Lagrange-multiplier test for heteroskedasticity from the auxiliary regression of squared residuals on the regressors; robust uses Koenker's studentization.

## When to use it

Use it to test whether the residual variance depends on the regressors. The squared residuals of the regression of the `response` on a constant and the `variables` are regressed on the same design; with `robust` true (the default) the Koenker studentization LM = n R^2 is used, which does not assume normal errors, and with `robust` false the original Breusch-Pagan scaling LM = ESS/2 on residuals divided by their mean square. The overall-slopes F statistic of the auxiliary regression is reported either way. At least one regressor is required.

## Assumptions

- The test regresses squared residuals on the full design, constant included; the reference implementation requires at least one non-constant column with variation.
- The robust (Koenker) version is preferred unless the original normal-theory form is specifically wanted; in moderate samples the F statistic is the better calibrated of the two.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Koenker robust version | `robust` | `true` or `false` | `true` |

## Output

- `test`: one row per split group with the LM statistic and p-value, the F statistic and p-value and the sample size.

## References

- Breusch, T. S., & Pagan, A. R. (1979). A simple test for heteroskedasticity and random coefficient variation. Econometrica, 47, 1287. <https://doi.org/10.2307/1911963> Used for: The heteroskedasticity LM test from squared residuals.
- Koenker, R. (1981). A note on studentizing a test for heteroscedasticity. Journal of Econometrics, 17, 107-112. <https://doi.org/10.1016/0304-4076(81)90062-2> Used for: The studentized (robust) form of the statistic.

## Verification

T2, compared with published values.

- statsmodels het_breuschpagan on the diff-log macrodata regression: robust LM 2.6936473382 p 0.2600650026, F 1.3447534741 p 0.2629615950; non-robust LM 5.4726022434 p 0.0648096270; see docs/literature/econ-diag.md
