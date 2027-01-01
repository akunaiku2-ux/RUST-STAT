# Scheffe's test

Method ID: `general.posthoc.scheffe`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means with Scheffe's method for all contrasts, using the pooled error of the one-way model and the F critical value.

## When to use it

Use it to compare pairs of group means when you want protection for every possible contrast, not only the pairs. Scheffe's method controls the error rate for all contrasts of the means at once, so its pairwise intervals are wider than Tukey's; it is the conservative choice when contrasts beyond pairs may be examined.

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

- Scheffe, H. (1953). A method for judging all contrasts in the analysis of variance. Annals of Mathematical Statistics, 24(2), 167-194. <https://doi.org/10.2307/2333100> Used for: Scheffe's method for all contrasts, used here for the pairs.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 F and t tails of Scheffe (1953) on the NIST four-group example: S 3.117148 at the 5% level; with two groups it reduces to the pooled t test
