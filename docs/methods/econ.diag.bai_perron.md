# Bai-Perron multiple breaks

Method ID: `econ.diag.bai_perron`. Profiles: `neutral`, `spss`, `stata`.

Global least-squares search over the number and timing of structural breaks by dynamic programming, with BIC selection and a first-break supF test.

## When to use it

Use it when the coefficients of the regression of the `response` on a constant and the `variables` may have changed several times: for m = 0..`max_breaks` (default 5) breaks, the exact global minimum of the total residual sum of squares over all break sets with segment length at least ceil(trim times n) (`trim` default 0.15) is found by the Bai-Perron dynamic program over prefix Gram matrices. Each candidate model reports its SSR and BIC = n log(SSR/n) + ((m+1)k + m) log n, the BIC-minimising model is selected, and a Quandt-Andrews supF test of the first break at the same trimming accompanies the search. Break positions are 1-based first observations of the new regime.

## Assumptions

- The search is exhaustive given the minimum segment length; trimming must leave segments longer than the number of design columns, otherwise it is an error.
- The effective maximum number of breaks is also capped by the sample size and trimming.
- The supF p-value and critical values share the Quandt-Andrews simulated table and its grid restrictions.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Trimming fraction | `trim` | number | `0.15` |
| Maximum number of breaks | `max_breaks` | whole number, at least 0 | `5` |

## Output

- `models`: one row per candidate number of breaks with the break positions, the minimised SSR, the BIC, the selection flag and the sample size.
- `breaks`: one row per candidate number of breaks with the break positions, the break count and the first break index.
- `test`: the Quandt-Andrews supF test of a first break at the same trimming.

## References

- Bai, J., & Perron, P. (1998). Estimating and testing linear models with multiple structural changes. Econometrica, 66, 47. <https://doi.org/10.2307/2998540> Used for: The global least-squares estimator and information-criterion selection of the number of breaks.
- Bai, J., & Perron, P. (2002). Computation and analysis of multiple structural change models. Journal of Applied Econometrics, 18, 1-22. <https://doi.org/10.1002/jae.659> Used for: The dynamic-programming computation of the global optimum.

## Verification

T2, compared with published values.

- Direct computation on the diff-log macrodata regression (trim 0.15): m=0 SSR 0.0020197544 BIC -2309.710703 (selected); m=1 SSR 0.0019242688 break at 33; m=2 SSR 0.0018284328 breaks 33, 64; on a synthetic series with level shifts at 71 and 141 (n=210) BIC selects both; see docs/literature/econ-diag.md
