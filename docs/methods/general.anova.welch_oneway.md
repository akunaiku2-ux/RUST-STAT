# Welch's one-way analysis of variance

Method ID: `general.anova.welch_oneway`. Profiles: `neutral`, `spss`, `stata`.

Tests whether two or more groups have the same mean without assuming equal variances, with Welch's F test.

## When to use it

Use it to test whether two or more group means are equal when the group variances differ. Welch's F test weights each group by the inverse of its variance and adjusts the denominator degrees of freedom, so it does not assume equal variances (Welch, 1951).

## Assumptions

- The cases are independent, and each group mean is approximately normal.
- Each group needs at least two cases with variation.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases` and `groups`: the cases, and the size, mean, median, standard deviation, variance and standard error of each group.
- `welch`: Welch's F statistic, its two degrees of freedom and the p-value.
- Box plots are left out for more than 12 comparisons.

## References

- Welch, B. L. (1951). On the comparison of several mean values: An alternative approach. Biometrika, 38(3-4), 330-336. <https://doi.org/10.1093/biomet/38.3-4.330> Used for: The test of means for unequal variances.
- Delacre, M., Leys, C., Mora, Y. L., & Lakens, D. (2019). Taking parametric assumptions seriously: Arguments for the use of Welch's F-test instead of the classical F-test in one-way ANOVA. International Review of Social Psychology, 32(1), 13. <https://doi.org/10.5334/irsp.198> Used for: Why the test of Welch is shown by default.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Python twin in stats/ of this repository, independent NumPy recomputation of the Welch (1951) formula: hand data, F 38.350875, df2 8.960838; calibration 600 replicates at level 0.05 (P-101)
