# Planned contrasts

Method ID: `general.anova.planned_contrasts`. Profiles: `neutral`, `spss`, `stata`.

Tests planned contrasts of group means against the pooled one-way error, with Helmert, deviation, simple, difference, repeated, or custom coefficients.

## When to use it

Use it for focused questions about specific group means that were fixed before the data were seen, such as one group against another or a set of groups against the rest. Each contrast is tested against the pooled one-way error. The kinds are Helmert (each level against the mean of the previous ones, in reverse order), deviation (a level against the overall mean of levels), simple (a level against the first), difference (a level against the mean of the previous levels), repeated (a level against the previous one), and custom coefficients entered as comma-separated numbers that must sum to zero.

## Assumptions

- The contrasts must be planned before seeing the data; testing many of them inflates the error rate, which this method does not adjust.
- Custom coefficients must match the number of groups and sum to zero.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Kind of contrast | `kind` | `helmert`, `deviation`, `simple`, `difference`, `repeated`, `custom` | `helmert` |
| Custom coefficients, comma separated (for the choice "custom") (advanced) | `coefficients` | text | empty |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `contrasts`: the estimate of each contrast with its standard error and confidence interval, t, degrees of freedom, p-value and sum of squares.
- `cases`, `groups` and the box plots are as in the independent-samples t test.

## References

- Abelson, R. P., & Tukey, J. W. (1963). Efficient utilization of non-numerical information in quantitative analysis: General theory and the case of simple order. Annals of Mathematical Statistics, 34(4), 1347-1367. <https://doi.org/10.1214/aoms/1177703869> Used for: Planned contrasts and directional tests.
- Rosenthal, R., & Rosnow, R. L. (1987). Contrast analysis: Focused comparisons in the analysis of variance. Journal of the American Statistical Association, 82(399), 967-968. <https://doi.org/10.2307/2289419> Used for: Contrast analysis and its direction.

## Verification

T2, compared with published values.

- Python twin in stats/ of this repository cross-checked against statsmodels OLS t\_test: contrast (1,-1,0) on groups of 8, SS 25, F 11.931818 (P-101)
