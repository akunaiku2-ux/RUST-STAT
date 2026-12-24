# x

## When to use it

Use it first with every numeric variable: to see how many cases there are, where the values lie, how much they
vary, and whether the distribution is skewed. For groups, trimmed means, outliers and charts, use Explore. For
categories, use Frequencies.

## Assumptions

- The mean and the standard deviation need numbers with equal distances; for codes of categories they mean nothing.
- The confidence interval of the mean assumes independent cases, and a normal distribution or a large sample.
- The standard errors of skewness and kurtosis hold for normal data only. With many cases, even small deviations
  exceed twice the standard error.
- Case weights count as frequencies: a case with weight 3 equals three cases. Survey weights need other standard
  errors.

## Output

- `summary`: valid and missing cases, mean, standard deviation, variance (divisor n - 1), minimum, maximum, range,
  sum.
- `mean_interval`: mean, standard error and limits from Student's t distribution.
- `shape`: skewness and kurtosis with standard errors. `adjusted` gives G1 and G2, `moment` gives the moment ratios,
  for which a normal distribution has kurtosis 3.
- `percentiles`: the requested percentiles. A note names the rule. Percentiles beyond the first or last case equal the
  smallest or largest value; SPSS leaves the largest ones empty.
