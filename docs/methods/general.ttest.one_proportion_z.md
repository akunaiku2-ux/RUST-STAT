# One-proportion z test

Method ID: `general.ttest.one_proportion_z`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the proportion of a category differs from a given value, with the score z statistic and the Wilson interval.

## When to use it

Use it to test whether the proportion of a category differs from a value fixed in advance, such as 0.05 or 0.5. The statistic is the score z: the difference from the null divided by the standard error under the null. The interval is the Wilson score interval, which inverts this test.

## Assumptions

- The cases are independent Bernoulli trials for the category.
- The normal approximation needs a not too small sample; for small counts the exact binomial test is preferable.
- The null proportion must be strictly between 0 and 1.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Proportion under the null hypothesis | `null_proportion` | number, 0 to 1 | `0.5` |
| Category to count | `success` | `last`, `first`, `value` | `last` |
| Value of the category (for the choice "value") | `success_value` | text | empty |

## Output

- `tests`: the count of the category, the number of valid cases, the missing cases, the proportion with its Wilson interval, the null proportion, the score z statistic and its p-value.

## References

- Wilson, E. B. (1927). Probable inference, the law of succession, and statistical inference. Journal of the American Statistical Association, 22(158), 209-212. <https://doi.org/10.1080/01621459.1927.10502953> Used for: The Wilson interval.
- Brown, L. D., Cai, T. T., & DasGupta, A. (2001). Interval estimation for a binomial proportion. Statistical Science, 16(2), 101-133. <https://doi.org/10.1214/ss/1009213286> Used for: Comparison of coverage and recommended intervals.

## Verification

T2, compared with published values.

- R prop.test (correct = FALSE) values reproduced in the tests of statsmodels 0.15 (main branch): 73 of 86 against 0.9, z squared 2.501292, Wilson interval (P-101)
