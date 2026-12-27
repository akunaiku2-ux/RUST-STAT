# Recursive-residual CUSUM

Method ID: `econ.diag.cusum`. Profiles: `neutral`, `spss`, `stata`.

Brown-Durbin-Evans cumulative sum of recursive residuals against its 5% constancy boundaries.

## When to use it

Use it to look for parameter instability over time in the regression of the `response` on a constant and the `variables`: starting from the first k observations, each new observation contributes a recursive residual (its one-step-ahead prediction error, scaled by the prediction standard error factor), computed with Sherman-Morrison updates. The cumulative sum W_j, scaled by the recursive-residual standard deviation, is plotted (tabulated) against the 5% Brown-Durbin-Evans lines +/- 0.948 (sqrt(m) + 2(j-1)/sqrt(m)), m = n - k. `test` summarises the maximum ratio of process to boundary, whether it crosses, and where.

## Assumptions

- The first k design rows must be full rank; the initial fit uses exactly those rows.
- The boundary constant 0.948 is the 5% line of Brown, Durbin and Evans for the scaled process; systematic excursions indicate instability but the crossing summary is descriptive.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cusum`: one row per recursive residual with the 1-based observation index, the CUSUM process value and the lower and upper 5% boundaries.
- `test`: one row per split group with the maximum process-to-boundary ratio, the crossing flag, the first crossing index and the sample size.

## References

- Brown, R. L., Durbin, J., & Evans, J. M. (1975). Techniques for testing the constancy of regression relationships over time. Journal of the Royal Statistical Society B, 37, 149-163. <https://doi.org/10.1111/j.2517-6161.1975.tb01532.x> Used for: The recursive-residual CUSUM process and its significance boundaries.

## Verification

T2, compared with published values.

- Direct computation on the diff-log macrodata regression (m=199): sigma 0.00319387, first process value 0.06897356, last -19.49076007, maximum ratio 0.70692133 (no crossing); recursive residuals agree with statsmodels recursive_olsresiduals; see docs/literature/econ-diag.md
