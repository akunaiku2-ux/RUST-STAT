# One-way analysis of variance

Method ID: `general.anova.oneway`.

## When to use it

Use it to compare the means of two or more independent groups, for example the yield of plants under three treatments.
By default it shows the F test and Welch's test. Prefer Welch's test unless there is a good reason to believe that the
variances are equal: F rejects too often when small groups have large variances, and too rarely in the opposite case
(Delacre et al. 2019). Choose before looking at the results.

A small p-value says that not all means are equal, not which ones differ.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group. Large groups make this less important.
- The F test and the effect sizes assume equal variances. Welch's test does not.
- Case weights are frequencies.

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `anova`: sums of squares, degrees of freedom, mean squares, F and `p`.
- `welch`: Welch's F with its two degrees of freedom and `p`. Each group needs two cases and values that vary.
- `effects`: eta, epsilon and omega squared, the proportion of variance that the groups explain. Eta squared is biased
  upward; the other two are corrected and can be negative. By default all three have the interval of the proportion in the
  population, from the noncentral F distribution. With `effect_limits` = `adjusted` the limits of epsilon and omega
  squared are corrected like the estimates, as in SPSS.
- `means`: the mean of each group with an interval from its own standard deviation.
- Values that differ only by rounding count as equal. Without variation within the groups there is no test.
- The charts show the means with their intervals and box plots. They are left out for more than 12 comparisons.
