# Bonferroni's test

Method ID: `general.posthoc.bonferroni`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means with the pooled error of the one-way model, \\
                 multiplying each p-value by the number of pairs.

## When to use it

Use it to compare pairs of group means when you want a simple, generally valid adjustment. Each p-value is multiplied
by the number of pairs and capped at 1; the intervals use the corresponding per-pair level, so the whole set holds
the stated level.

For all pairs of a one-way layout Tukey\'s test is sharper, because it uses the dependence between the pairs.
Bonferroni is at its best for a small, planned set of comparisons — but this method always adjusts for all pairs of
the groups present.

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
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the
  t statistic, degrees of freedom, the adjusted `p`, and the simultaneous interval. An adjusted `p` below the level
  exactly when the interval excludes zero.
- With two groups the adjustment counts one pair, so the result is the pooled t test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.

## References

- Dunn, O. J. (1961). Multiple comparisons among means. Journal of the American Statistical \\
         Association, 56(293), 52-64. <https://doi.org/10.1080/01621459.1961.10482090> Used for: Bonferroni-adjusted comparisons of all pairs of means.

## Verification

T2, compared with published values.

- Printed SPSS Bonferroni output (Purdue course handout): adjusted significances \\
                     and intervals, from the printed differences and within-group mean square
