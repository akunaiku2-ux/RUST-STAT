# Quantile regression

Method ID: `econ.micro.quantile_regression`. Profiles: `neutral`, `spss`, `stata`.

Quantile regression by check-loss minimisation at a chosen quantile with IRLS and robust sandwich standard errors.

## When to use it

Use it when the conditional median (or another conditional quantile) of the response is the quantity of interest, when the error distribution is skewed or heteroskedastic, or when a few large outliers should not pull the fit the way least squares does. The `quantile` option chooses the quantile; 0.5 gives least absolute deviations.

## Assumptions

- The chosen conditional quantile is linear in the predictors; the error quantile is absorbed in the intercept.
- Estimation is by iteratively reweighted least squares on the complete cases, replicating statsmodels QuantReg.
- Standard errors are the Greene robust sandwich with a Hall-Sheather bandwidth and an Epanechnikov kernel; they are asymptotic and can be noisy in small samples.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Quantile | `quantile` | number, 0 to 1 | `0.5` |

## Output

The `coefficients` table lists each term with its estimate, robust standard error, z and p-value. The `summary` table reports n, rank, iterations, the minimized check-loss objective, the Koenker-Machado pseudo R-squared against the intercept-only fit, the density bandwidth, the sparsity estimate and the quantile.

## References

- Koenker, R., & Bassett, G. (1978). Regression quantiles. Econometrica, 46, 33. <https://doi.org/10.2307/1913643> Used for: The regression-quantile estimator from asymmetric-loss minimisation.

## Verification

T2, compared with published values.

- statsmodels QuantReg on heteroskedastic anchor (n=300): q 0.5 beta 0.96232783, 1.93416914, 0.63285795 with SE 0.05614463, 0.05478750, 0.06037805, pseudo R2 0.6512601142; q 0.25 beta 0.42028627, 1.95388559, 0.53253842; q 0.75 beta 1.40747985, 1.91574713, 0.62828513; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-micro.md
