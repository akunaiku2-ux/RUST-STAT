## When to use it

Use it to compare the variances of two or more independent groups when the variable is normal within each group. In that
case it has more power than Levene's test. If normality is in doubt, use Levene's test, because this one also reacts to
long tails and skewness.

Do not use it to decide whether the next test assumes equal variances (Zimmerman 2004).

## Assumptions

- The variable is normally distributed in each group.
- The cases are independent, also between the groups.
- Each group has at least two cases and values that vary.
- Case weights are frequencies.

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation and variance of each group.
- `tests`: the corrected chi-squared statistic, its degrees of freedom, the factor by which it was divided, and `p`.
- The box plots are left out for more than 12 comparisons.
