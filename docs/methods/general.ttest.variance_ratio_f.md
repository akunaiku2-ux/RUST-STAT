# Variance ratio test (F)

Method ID: `general.ttest.variance_ratio_f`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the ratio of two variances equals a given value, with the F statistic.

## When to use it

Use it to test whether the ratio of the variances of two groups equals a given value, usually 1. The statistic is the sample variance ratio divided by the null ratio, compared with an F distribution.

## Assumptions

- The cases are independent, and the values within each group are approximately normal. The F test of variances is sensitive to non-normality: with skewed or heavy-tailed data its p-value can be far off (Box, 1953).
- Both groups vary, and the null ratio is positive.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Ratio under the null hypothesis (advanced) | `null_ratio` | number | `1.0` |
| Subtract the first group from the second | `reverse` | `true` or `false` | `false` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise`; `listwise` under `spss` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases` and `groups`: the cases, and the size, mean, median, standard deviation, variance and standard error of each group.
- `tests`: the two variances, their ratio, the F statistic, its degrees of freedom, the p-value and the confidence interval of the ratio from the F quantiles.
- Box plots are left out for more than 12 comparisons.

## References

- Box, G. E. P. (1953). Non-Normality and Tests on Variances. Biometrika, 40(3-4), 318-335. <https://doi.org/10.1093/biomet/40.3-4.318> Used for: The fragility of variance tests under non-normality.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Python twin in stats/ of this repository (SciPy f distribution): fuel data variances 10.568182 and 7.454545, ratio 1.417683, p 0.572475 (P-101)
