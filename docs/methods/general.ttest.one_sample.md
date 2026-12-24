# One-sample t test

Method ID: `general.ttest.one_sample`. Profiles: `neutral`, `spss`, `stata`.

Compares the mean of a numeric variable with a given value, with confidence interval and effect size.

## When to use it

Use it to find out whether the mean of a numeric variable differs from a value that was fixed before the data were seen,
such as a standard or a target.

For two measurements of the same cases use the paired-samples t test; for two groups of cases use the independent-samples
t test.

## Assumptions

- The cases are independent.
- The mean is approximately normal. That holds for normal data, and in larger samples also for others unless they are very
  skewed or have strong outliers. The Q-Q plot shows how far the data are from a normal distribution.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Test value | `test_value` | number | `0.0` |
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: valid and missing cases, mean and standard deviation.
- `tests`: the mean with its confidence interval, `t`, degrees of freedom, `p` and the difference from the test value. The
  interval of the difference is that of the mean less the test value.
- `effects`: Cohen's d, the difference in standard deviations, and Hedges' g, which corrects its bias in small samples.
  Their intervals come from the noncentral t distribution and are always two-sided. The interval of g is that of d times
  the same factor, as in SPSS and Stata.
- There is no test if the values are equal or differ only by rounding.
- The Q-Q plots are left out for more than 12 groups.

## References

- Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related estimators. Journal of Educational Statistics, 6(2), 107-128. <https://doi.org/10.3102/10769986006002107> Used for: Correction for bias and distribution of the effect sizes.
- Cumming, G., & Finch, S. (2001). A primer on the understanding, use, and calculation of confidence intervals that are based on central and noncentral distributions. Educational and Psychological Measurement, 61(4), 532-574. <https://doi.org/10.1177/0013164401614002> Used for: Intervals of effect sizes from the noncentral t distribution.

## Verification

T2, compared with published values.

- Stata manual, ttest: examples 1 and 6
- Printed SPSS output (Peter, 2024): standardised mean difference and its intervals
