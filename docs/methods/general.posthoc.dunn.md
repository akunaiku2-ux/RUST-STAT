# Dunn's test

Method ID: `general.posthoc.dunn`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group mean ranks with Dunn's z statistic and Bonferroni's adjustment, without assuming equal variances.

## When to use it

Use it to compare pairs of groups when the variable is not about normal within the groups, or is only ordinal. Dunn's test ranks all cases of a set together and compares the mean ranks, with a tie correction and Bonferroni's adjustment over the pairs. It is the usual companion of the Kruskal-Wallis test.

## Assumptions

- The cases are independent, also between the groups.
- The variable can be any measurement level with a meaningful order; equal values get average ranks.
- No assumption of equal variances, and no normality assumption.
- Case weights are frequencies: a case of weight two counts twice in the ranks.
- A set whose values are all tied, or with at most one case, is undefined with a reason.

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
- `comparisons`: one row per pair with the difference of the mean ranks `(group i) - (group j)`, its standard error, the z statistic, the residual degrees of freedom, the adjusted `p`, and the simultaneous interval. An adjusted `p` below the level exactly when the interval excludes zero.
- The charts show the box plots and, for at most 12 pairs of a set, the differences of the mean ranks with their intervals.

## References

- Dunn, O. J. (1964). Multiple comparisons using rank sums. Technometrics, 6(3), 241-252. <https://doi.org/10.1080/00401706.1964.10490181> Used for: Pairwise comparisons of rank sums with Bonferroni's adjustment.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Python twin in stats/ recomputing Dunn (1964) average ranks on the NIST example (mean ranks 5.6, 14.0, 16.5, 5.9); the two-group case against the asymptotic Mann-Whitney p-value
