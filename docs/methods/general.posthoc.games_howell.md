# Games-Howell test

Method ID: `general.posthoc.games_howell`.

## When to use it

Use it to compare every pair of group means when the variances are not equal, next to Welch\'s F test. Each pair
gets its own standard error and its own Welch degrees of freedom, judged against the studentized range of all
groups. Unequal group sizes are allowed.

With very small groups the procedure is somewhat liberal (Games and Howell 1976; Sauder and DeMars 2019). Their
study found satisfactory control from six cases per group; plan group sizes accordingly and read its intervals, not
only the p-values.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group. The equal-variance assumption is not needed.
- Each group needs at least two cases and values that vary, otherwise its pairs have no test.
- Case weights are frequencies.

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the
  studentized range `q`, the pair\'s Welch degrees of freedom, the adjusted `p`, and the simultaneous interval. An
  adjusted `p` below the level exactly when the interval excludes zero.
- With two groups the result is Welch\'s t test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.
