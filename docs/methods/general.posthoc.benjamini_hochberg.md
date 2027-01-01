# Benjamini-Hochberg test

Method ID: `general.posthoc.benjamini_hochberg`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means with the pooled error of the one-way model and the Benjamini-Hochberg adjustment of the false discovery proportion.

## When to use it

Use it to compare pairs of group means when many comparisons are made and a controlled proportion of false discoveries is acceptable, rather than strict familywise control. The Benjamini-Hochberg adjustment controls the expected false discovery rate, so it is sharper than Holm's procedure at the price of the weaker error guarantee.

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
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the t statistic, degrees of freedom, the adjusted `p`, and an interval at the level of the pair's raw-p rank. An interval that excludes zero implies an adjusted `p` below the level, but not conversely. The error controlled is the false discovery rate, not the familywise rate.
- With two groups the result is the pooled t test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.

## References

- Benjamini, Y., & Hochberg, Y. (1995). Controlling the false discovery rate: A practical and powerful approach to multiple testing. Journal of the Royal Statistical Society B, 57(1), 289-300. <https://doi.org/10.1111/j.2517-6161.1995.tb02031.x> Used for: Adjustment of the expected false discovery proportion.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 t tails applying Benjamini and Hochberg (1995) to the NIST example: adjusted p-values 0.009789, 0.002061, 0.829188, 0.319812, 0.011632, 0.002061 in pair order
