# Tukey’s test

Method ID: `general.posthoc.tukey`.

## When to use it

Use it to compare every pair of group means at once, for example after a one-way analysis of variance. The intervals
are simultaneous: the stated confidence level holds for all pairs together, and a pair is also judged at that level by
its adjusted p-value.

With equal group sizes the procedure is exact. With unequal sizes the Tukey-Kramer form is used, which Hayter (1984)
proved conservative: it can miss differences, but does not invent them. The omnibus F test is not a precondition,
because the procedure controls the error rate by itself.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group.
- All groups have the same variance: the comparisons use the pooled error of the one-way model.
- Case weights are frequencies.

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the
  studentized range `q`, degrees of freedom, the adjusted `p`, and the simultaneous interval. An adjusted `p` below
  the level exactly when the interval excludes zero.
- Group means with fewer cases than groups, or without variation within the groups, keep their differences but get
  no test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.
