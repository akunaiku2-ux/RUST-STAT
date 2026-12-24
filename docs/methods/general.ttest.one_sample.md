# One-sample t test

Method ID: `general.ttest.one_sample`. Profiles: `neutral`, `spss`, `stata`.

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

## Output

- `cases`: valid and missing cases, mean and standard deviation.
- `tests`: the mean with its confidence interval, `t`, degrees of freedom, `p` and the difference from the test value. The
  interval of the difference is that of the mean less the test value.
- `effects`: Cohen's d, the difference in standard deviations, and Hedges' g, which corrects its bias in small samples.
  Their intervals come from the noncentral t distribution and are always two-sided. The interval of g is that of d times
  the same factor, as in SPSS and Stata.
- There is no test if the values are equal or differ only by rounding.
- The Q-Q plots are left out for more than 12 groups.
