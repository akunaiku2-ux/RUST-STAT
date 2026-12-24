# Paired-samples t test

Method ID: `general.ttest.paired`. Profiles: `neutral`, `spss`, `stata`.

Compares the means of two measurements of the same cases through their differences, with confidence interval and effect sizes.

## When to use it

Use it to compare the means of two measurements of the same cases, such as before and after a treatment, or of matched
pairs. Each row of the data holds both measurements. The first variable of `first` is paired with the first of `second`,
and so on.

For two groups of different cases use the independent-samples t test.

## Assumptions

- The pairs are independent of each other.
- The mean of the differences is approximately normal. The two measurements themselves need not be normal. The Q-Q plot
  shows the differences.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First measurement | `first` | 1 or more | any | number, whole number, true or false |
| Second measurement | `second` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Difference under the null hypothesis (advanced) | `null_difference` | number | `0.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: complete and incomplete pairs, and the correlation of the two measurements. Incomplete pairs do not count.
- `statistics`: mean, standard deviation and standard error of each measurement in the complete pairs.
- `tests`: the mean of the differences, first less second, with its confidence interval, `t`, degrees of freedom and `p`.
- `effects`: Cohen's d in standard deviations of the differences, often called d_z, and Hedges' g, which corrects its
  bias. Their intervals come from the noncentral t distribution.
- The last row divides by the root of the average variance of the measurements. It can be compared with d of independent
  groups. It has no interval, because the usual one has the wrong coverage when the measurements correlate (Fitts 2020).
- There is no test if all differences are equal or differ only by rounding.
- The charts are left out for more than 12 pairs.

## References

- Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related estimators. Journal of Educational Statistics, 6(2), 107-128. <https://doi.org/10.3102/10769986006002107> Used for: Correction for bias and distribution of the effect sizes.
- Cumming, G., & Finch, S. (2001). A primer on the understanding, use, and calculation of confidence intervals that are based on central and noncentral distributions. Educational and Psychological Measurement, 61(4), 532-574. <https://doi.org/10.1177/0013164401614002> Used for: Intervals of effect sizes from the noncentral t distribution.
- Fitts, D. A. (2020). Commentary on "A review of effect sizes and their confidence intervals, Part I: The Cohen's d family": The degrees of freedom for paired samples designs. The Quantitative Methods for Psychology, 16(4), 281-294. <https://doi.org/10.20982/tqmp.16.4.p281> Used for: Why d with the average standard deviation has no interval.

## Verification

T2, compared with published values.

- Stata manual, ttest: example 4, fuel data
- R, sleep data: test and interval
- Printed SPSS output (Peter, 2024): effect sizes and intervals
