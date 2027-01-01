# Cohen's d

Method ID: `general.effect_size.cohens_d`. Profiles: `neutral`, `spss`, `stata`.

The difference of two group means divided by their pooled standard deviation, with a confidence interval from the noncentral t distribution.

## When to use it

Use it to express the difference between two group means in units of their pooled standard deviation. The sign follows the order of the groups in the set, `(group 1) - (group 2)`, and the interval contains zero exactly when the pooled t test does not reject at the same level.

## Assumptions

- The cases are independent, also between the two groups.
- The variable is about normal within each group.
- The pooled standard deviation is the natural scale when the two groups have a common variance; with very different variances, read d together with the group standard deviations in `groups`.
- Exactly two groups are needed in a set; other sets are reported undefined with a reason.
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
- `effect`: one row per set with the difference `(group 1) - (group 2)`, d, its confidence interval, the pooled standard deviation and the degrees of freedom.
- The charts show the box plots, subject to the usual limit for many comparisons.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect size d and its benchmarks.
- Lakens, D. (2013). Calculating and reporting effect sizes to facilitate cumulative science: A practical primer for t-tests and ANOVAs. Frontiers in Psychology, 4, 863. <https://doi.org/10.3389/fpsyg.2013.00863> Used for: The formulas for d, g, eta squared and their intervals.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 nct inversion on the groups \[1, 2, 4, 8, 16, 3\] and \[2, 3, 5, 9, 4\]: d 0.234300, interval \[-0.963653, 1.419545\] on 9 degrees of freedom
