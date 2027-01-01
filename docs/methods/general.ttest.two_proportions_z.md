# Two-proportion z test

Method ID: `general.ttest.two_proportions_z`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the proportion of a category is equal in two groups, with the pooled z statistic and the unpooled Wald interval for the difference.

## When to use it

Use it to test whether the proportion of a category is the same in two groups. The statistic pools the two proportions under the null hypothesis; the interval of the difference uses the unpooled standard error.

## Assumptions

- The cases are independent, and the counts are large enough for the normal approximation; with small counts or proportions near 0 or 1 the exact binomial test or a score interval is safer.
- The pooled proportion must be strictly between 0 and 1, otherwise the pooled standard error does not exist.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | any |
| Group | `group` | 0 or 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Category to count | `success` | `last`, `first`, `value` | `last` |
| Value of the category (for the choice "value") | `success_value` | text | empty |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise`; `listwise` under `spss` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `tests`: the counts and sizes of both groups, the missing cases, the two proportions, their difference with its confidence interval, the standard error of the difference, the pooled z statistic and its p-value.
- Cases without a value or without a group count as missing. With more than two groups only the first two in data order are compared.

## References

- Brown, L. D., Cai, T. T., & DasGupta, A. (2001). Interval estimation for a binomial proportion. Statistical Science, 16(2), 101-133. <https://doi.org/10.1214/ss/1009213286> Used for: Comparison of coverage of proportion intervals.

## Verification

T2, compared with published values.

- statsmodels proportions\_ztest and confint\_proportions\_2indep (wald), Python twin in stats/ of this repository: 5 of 83 and 12 of 99, z -1.407830, p 0.159181 (P-101)
