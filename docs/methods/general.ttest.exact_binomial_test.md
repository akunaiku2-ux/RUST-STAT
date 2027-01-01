# Exact binomial test

Method ID: `general.ttest.exact_binomial_test`. Profiles: `neutral`, `spss`, `stata`.

Tests the count of successes of a category exactly under the binomial distribution, with the Clopper-Pearson interval.

## When to use it

Use it to test the count of a category exactly under the binomial distribution when the sample is small or the proportion is near 0 or 1, where the normal approximation of the z test is poor. The two-sided p-value sums the probabilities of all counts whose probability is at most that of the observed count, as R's `binom.test` does. The interval is the exact Clopper-Pearson interval.

## Assumptions

- The cases are independent Bernoulli trials for the category.
- The test needs unweighted cases with whole counts; weighted data are left undefined with a reason.
- The null proportion must be strictly between 0 and 1.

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

- `tests`: the count of the category, the number of valid cases, the missing cases, the proportion with its Clopper-Pearson interval, the null proportion and the exact p-value. For the one-sided alternatives the interval has one finite Clopper-Pearson limit at the corresponding one-sided level.

## References

- Clopper, C. J., & Pearson, E. S. (1934). The use of confidence or fiducial limits illustrated in the case of the binomial. Biometrika, 26(4), 404-413. <https://doi.org/10.1093/biomet/26.4.404> Used for: Exact interval for a binomial proportion.

## Verification

T2, compared with published values.

- R binom.test(51, 235, 1/6) values reproduced in the tests of statsmodels 0.15 (main branch), Python twin in stats/ of this repository (P-101)
