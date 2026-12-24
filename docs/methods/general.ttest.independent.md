# Independent-samples t test

Method ID: `general.ttest.independent`. Profiles: `neutral`, `spss`, `stata`.

## When to use it

Use it to compare the means of a numeric variable between two groups of different cases.

The default is the test of Welch, which does not assume equal variances. It loses little when the variances are equal, and
the test of Student can be badly wrong when they are not and the groups differ in size (Delacre et al. 2017). Do not let a
test of equal variances decide which one to use.

For two measurements of the same cases use the paired-samples t test. A group variable with more than two values must be
filtered first.

## Assumptions

- The cases are independent, within and between the groups.
- The means are approximately normal. That holds for normal data, and in larger samples also for others unless they are very
  skewed or have strong outliers.
- The test with equal variances also needs the same variance in both populations.
- Case weights are frequencies.

## Output

- `cases`: valid and missing cases, and the larger variance divided by the smaller.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `tests`: the mean difference with its confidence interval, `t`, degrees of freedom and `p`. `spss` shows the tests with
  unequal and equal variances, `stata` that with equal variances. SPSS also prints Levene's test, which is a method of its
  own here.
- The degrees of freedom for unequal variances are those of Satterthwaite, which most programs call Welch's. The option
  `df` = `welch` gives the formula of the option `welch` in Stata.
- `effects`: Cohen's d and Hedges' g, which corrects the bias of d in small samples, and Glass's delta with the standard
  deviation of either group. By default d divides by the root of the average of the two variances, and its interval agrees
  with the test of Welch: it leaves out zero exactly if that test rejects a difference of zero. With the pooled standard
  deviation (`spss`, `stata`) the values and intervals are those of SPSS and Stata.
- The intervals of the effect sizes are always two-sided. The interval of g is that of d times the same factor.
- A group with one case has no variance; then only the test with equal variances exists.
- The box plots are left out for more than 12 comparisons.
