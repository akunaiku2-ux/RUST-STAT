# Chow break test

Method ID: `econ.diag.chow`. Profiles: `neutral`, `spss`, `stata`.

F test of coefficient equality between the two regimes split at a given break fraction.

## When to use it

Use it when a break date is hypothesized in advance: the regression of the `response` on a constant and the `variables` is fitted pooled and separately in the two regimes split after floor(break_fraction times n) observations (default one half), and F = ((RSS_pooled - RSS_1 - RSS_2)/k) / ((RSS_1 + RSS_2)/(n - 2k)) is compared with F(k, n-2k), k being the number of design columns. The reported break_index is the 1-based first observation of the second regime. For an unknown break date use the Quandt-Andrews test instead.

## Assumptions

- Both regimes must contain more observations than design columns, otherwise the test is an error.
- The classical form assumes a common error variance across regimes.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Break fraction | `break_fraction` | number | `0.5` |

## Output

- `test`: one row per split group with the Chow F statistic, its p-value, the break index, the numerator and residual degrees of freedom and the sample size.

## References

- Chow, G. C. (1960). Tests of equality between sets of coefficients in two linear regressions. Econometrica, 28, 591. <https://doi.org/10.2307/1910133> Used for: The two-regime F test at a known break point.

## Verification

T2, compared with published values.

- Direct computation on the diff-log macrodata regression (break_fraction 0.5, split after 101 observations): F 1.4053175160 p 0.242485, pooled RSS 0.00201975; see docs/literature/econ-diag.md
