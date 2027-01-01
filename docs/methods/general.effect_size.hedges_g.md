# Hedges' g

Method ID: `general.effect_size.hedges_g`. Profiles: `neutral`, `spss`, `stata`.

The standardised difference of two group means, with Hedges' gamma correction for small-sample bias and its interval.

## When to use it

Use it instead of Cohen's d when the groups are small and an (almost) unbiased standardized difference is wanted. Hedges' g is d multiplied by the exact gamma correction factor for its degrees of freedom, so it is slightly closer to zero than d, appreciably so only for very small samples.

## Assumptions

- The cases are independent, also between the two groups.
- The variable is about normal within each group.
- The pooled standard deviation is the natural scale when the two groups have a common variance; with very different variances, read g together with the group standard deviations in `groups`.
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
- `effect`: one row per set with the difference `(group 1) - (group 2)`, g, its confidence interval, the pooled standard deviation on the d scale and the degrees of freedom.
- The charts show the box plots, subject to the usual limit for many comparisons.

## References

- Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related estimators. Journal of Educational Statistics, 6(2), 107-128. <https://doi.org/10.2307/1164588> Used for: Hedges' correction factor and the distribution of the standardised difference.
- Lakens, D. (2013). Calculating and reporting effect sizes to facilitate cumulative science: A practical primer for t-tests and ANOVAs. Frontiers in Psychology, 4, 863. <https://doi.org/10.3389/fpsyg.2013.00863> Used for: The formulas for d, g, eta squared and their intervals.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 nct inversion on the groups \[1, 2, 4, 8, 16, 3\] and \[2, 3, 5, 9, 4\]: correction 0.913875, g 0.214121, interval \[-0.880659, 1.297287\]
