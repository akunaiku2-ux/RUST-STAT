# Recursive-residual CUSUMSQ

Method ID: `econ.diag.cusumsq`. Profiles: `neutral`, `spss`, `stata`.

Brown-Durbin-Evans cumulative sum of squared recursive residuals, tested against the Brownian-bridge distribution.

## When to use it

Use it to look for instability in the residual variance (or, jointly, the parameters) of the regression of the `response` on a constant and the `variables`: from the recursive residuals w_t, S_j = sum_{t<=j} w_t^2 / sum w_t^2 is compared with its constant-parameter expectation j/m. The statistic sqrt(m) max_j |S_j - j/m| is compared with the Kolmogorov (Brownian-bridge supremum) distribution, with 1%, 5% and 10% critical values 1.6276, 1.3581 and 1.2238. Unlike CUSUM it reacts to variance changes that leave the signed process unremarkable.

## Assumptions

- The first k design rows must be full rank, as for CUSUM.
- The Brownian-bridge calibration is asymptotic in m = n - k; S_j ends at exactly 1 by construction.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cusumsq`: one row per recursive residual with the 1-based observation index, S_j, its expectation j/m and the deviation.
- `test`: one row per split group with the CUSUMSQ statistic, its Brownian-bridge p-value, the 1%, 5% and 10% critical values and the sample size.

## References

- Brown, R. L., Durbin, J., & Evans, J. M. (1975). Techniques for testing the constancy of regression relationships over time. Journal of the Royal Statistical Society B, 37, 149-163. <https://doi.org/10.1111/j.2517-6161.1975.tb01532.x> Used for: The cumulative sum of squared recursive residuals and its bridge limit.

## Verification

T2, compared with published values.

- Direct computation on the diff-log macrodata regression: S_1 0.00002403, maximum deviation 0.18077667, statistic 2.55016870; see docs/literature/econ-diag.md
