# Games-Howell test

Method ID: `general.posthoc.games_howell`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means without assuming equal variances, with Welch \\
                 degrees of freedom for each pair.

## When to use it

Use it to compare every pair of group means when the variances are not equal, next to Welch\'s F test. Each pair
gets its own standard error and its own Welch degrees of freedom, judged against the studentized range of all
groups. Unequal group sizes are allowed.

With very small groups the procedure is somewhat liberal (Games and Howell 1976; Sauder and DeMars 2019). Their
study found satisfactory control from six cases per group; plan group sizes accordingly and read its intervals, not
only the p-values.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group. The equal-variance assumption is not needed.
- Each group needs at least two cases and values that vary, otherwise its pairs have no test.
- Case weights are frequencies.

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
  studentized range `q`, the pair\'s Welch degrees of freedom, the adjusted `p`, and the simultaneous interval. An
  adjusted `p` below the level exactly when the interval excludes zero.
- With two groups the result is Welch\'s t test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.

## References

- Games, P. A., & Howell, J. F. (1976). Pairwise multiple comparison procedures with \\
         unequal N's and/or variances: A Monte Carlo study. Journal of Educational Statistics, \\
         1(2), 113-125. <https://doi.org/10.3102/10769986001002113> Used for: The procedure for unequal group sizes and variances.
- Sauder, D. C., & DeMars, C. E. (2019). An updated recommendation for multiple \\
         comparisons. Advances in Methods and Practices in Psychological Science, 2(1), 26-44. <https://doi.org/10.1177/2515245918808784> Used for: The recommendation of this procedure when assumptions are violated, and its liberal \\
         tendency with very small groups.

## Verification

T2, compared with published values.

- rstatix manual, games\_howell\_test: ToothGrowth results by dose and within \\
                     supplement (printed to three significant figures)
