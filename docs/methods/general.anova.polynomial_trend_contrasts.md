# Polynomial trend contrasts

Method ID: `general.anova.polynomial_trend_contrasts`. Profiles: `neutral`, `spss`, `stata`.

Tests the linear, quadratic, and higher polynomial components of the differences of equally spaced group means, against the pooled one-way error.

## When to use it

Use it when the group factor is ordered and equally spaced, such as dose levels, and the question is about the shape of the trend: linear, quadratic, cubic, and so on. Each degree is an orthogonal polynomial contrast tested against the pooled one-way error; together the degrees partition the between-groups sum of squares.

## Assumptions

- The group levels are taken as equally spaced; with unequal spacing the polynomial coefficients do not apply.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Trend degree (0 = all) (advanced) | `degree` | whole number | `0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `trend`: the sum of squares, F, degrees of freedom and p-value of each requested degree (all degrees by default, or the single degree of the `degree` option).

## References

- Rosenthal, R., & Rosnow, R. L. (1987). Contrast analysis: Focused comparisons in the analysis of variance. Journal of the American Statistical Association, 82(399), 967-968. <https://doi.org/10.2307/2289419> Used for: Contrast analysis and its direction.
- Abelson, R. P., & Tukey, J. W. (1963). Efficient utilization of non-numerical information in quantitative analysis: General theory and the case of simple order. Annals of Mathematical Statistics, 34(4), 1347-1367. <https://doi.org/10.1214/aoms/1177703869> Used for: Planned contrasts and directional tests.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Python twin in stats/ of this repository, independent NumPy recomputation: groups of 8, linear SS 169 and quadratic SS 3 add to the between-groups SS 172; calibration by SS partition (P-101)
