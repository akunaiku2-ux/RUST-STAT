# Sidak's test

Method ID: `general.posthoc.sidak`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means with the pooled error of the one-way model and Sidak's adjustment of each pair's p-value.

## When to use it

Use it to compare pairs of group means with a simple adjustment that is slightly sharper than Bonferroni's. Sidak's adjustment assumes the rectangular form behind its inequality, which holds for jointly normal comparisons; for the pairs of a one-way layout it sits between Bonferroni's and Tukey's results.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group.
- All groups have the same variance: the comparisons use the pooled error of the one-way model.
- Case weights are frequencies. Unequal group sizes are allowed.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the t statistic, degrees of freedom, the adjusted `p`, and the simultaneous interval. An adjusted `p` below the level exactly when the interval excludes zero.
- With two groups the result is the pooled t test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.

## References

- Sidak, Z. (1967). Rectangular confidence regions for the means of multivariate normal distributions. Journal of the American Statistical Association, 62(318), 626-633. <https://doi.org/10.2307/2283989> Used for: Rectangular confidence regions and Sidak's inequality.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 t tails applying Sidak (1967) to the NIST example: critical value 2.998141 and adjusted p-values 0.029011, 0.002607, 0.999975, 0.844273, 0.045634, 0.004114 at the 5% level
