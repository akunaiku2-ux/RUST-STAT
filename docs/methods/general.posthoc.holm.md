# Holm's test

Method ID: `general.posthoc.holm`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means with the pooled error of the one-way model and Holm's step-down adjustment ordered by the raw p-values.

## When to use it

Use it to compare pairs of group means when you want familywise control that is uniformly sharper than Bonferroni's, under any dependence between the pairs. Holm's step-down adjustment orders the raw p-values and tests them in that order at successively larger levels.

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
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the t statistic, degrees of freedom, the Holm-adjusted `p`, and an interval at the pair's step level. An adjusted `p` below the level always excludes zero from the interval; the converse can fail, because the adjusted p-value also depends on the smaller raw p-values before it.
- With two groups the result is the pooled t test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.

## References

- Holm, S. (1979). A simple sequentially rejective multiple test procedure. Scandinavian Journal of Statistics, 6(2), 65-70. Used for: The sequentially rejective Bonferroni procedure ordered by the p-values.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 t tails applying Holm (1979) to the NIST example: adjusted p-values 0.019579, 0.002610, 0.829188, 0.533021, 0.023263, 0.003434 in pair order
