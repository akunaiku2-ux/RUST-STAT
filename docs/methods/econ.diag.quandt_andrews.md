# Quandt-Andrews supF test

Method ID: `econ.diag.quandt_andrews`. Profiles: `neutral`, `spss`, `stata`.

Supremum Wald/F test for a single structural break of unknown timing, with Andrews asymptotic critical values over the trimmed sample.

## When to use it

Use it when the coefficients of the regression of the `response` on a constant and the `variables` may have changed once, at an unknown date: the Chow F statistic is computed at every candidate split whose first segment has at least ceil(trim times n) observations (`trim` default 0.15; Andrews trimming), and the maximum (supF, and supWald = k times supF) is reported with the 1-based break index at which it occurs. P-values and the 1/5/10% critical values come from the Andrews (1993) asymptotic distribution, tabulated by simulation for trims 0.05, 0.10, 0.15, 0.20, 0.25 and k = 1..8 design columns; off-grid trims or larger k leave the p-value and critical values undefined while the statistic itself is still reported.

## Assumptions

- The asymptotic distribution assumes the trimming fraction stays fixed as n grows; the simulated table discretises the limiting Brownian-bridge process on a 2000-point grid, which slightly understates the continuous supremum.
- P-values invert the simulated quantile grid by log-log interpolation, so they are approximations to the tabulated distribution, not exact Andrews p-values.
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

## Output

- `test`: one row per split group with supF, its simulated-table p-value, supWald, the break index, the 1%, 5% and 10% critical values and the sample size.

## References

- Andrews, D. W. K. (1993). Tests for parameter instability and structural change with unknown change point. Econometrica, 61, 821. <https://doi.org/10.2307/2951764> Used for: The supF/supWald statistics and their limiting Brownian-bridge distributions.
- Hansen, B. E. (1997). Approximate asymptotic p values for structural-change tests. Journal of Business & Economic Statistics, 15, 60-67. <https://doi.org/10.1080/07350015.1997.10524687> Used for: The tabulated asymptotic critical values programme followed here.

## Verification

T2, compared with published values.

- Direct computation on the diff-log macrodata regression (trim 0.15): supF 3.24195497 at break_index 33; simulated 5% critical value for k=3 is 4.692284; see docs/literature/econ-diag.md
