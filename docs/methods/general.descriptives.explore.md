# x

## When to use it

Use it before a test or a model: to compare groups, to find outliers and wrong entries, and to judge whether the
data are close to a normal distribution. Each factor divides the cases on its own; to combine two factors, compute a
variable with their combinations or split the data.

## Assumptions

- The trimmed mean estimates the centre well when the distribution is symmetric or has heavy tails. In a skewed
  distribution it estimates another quantity than the mean.
- The confidence intervals assume independent cases.
- The limits for outliers are a rule of display, not a test. In a normal sample, a few cases beyond them are to be
  expected.
- Case weights count as frequencies.

## Output

- `summary`, `mean_interval`, `shape`, `percentiles`: as in Descriptive statistics.
- `robust`: median, interquartile range, and the trimmed mean with standard error and interval. If the share to trim is
  not a whole number of cases, the outermost remaining case counts in part, as in SPSS.
- `box`: Tukey's hinges, the outermost values that are not outliers, and the number of outliers.
- `extremes`: the highest and lowest cases with their row numbers.
- Charts: a box plot for each variable; a histogram and a normal Q-Q plot for each group, for at most 12 groups.
