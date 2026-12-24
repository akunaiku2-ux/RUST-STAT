# Independent-samples t test

Method ID: `general.ttest.independent`. Profiles: `neutral`, `spss`, `stata`.

Compares the means of a numeric variable in two groups, with or without assuming equal variances, with confidence interval and effect sizes.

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

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Variances of the groups | `variances` | `unequal`, `equal`, `both` | `unequal`; `both` under `spss`; `equal` under `stata` |
| Standardizer of the effect size | `standardizer` | `average`, `pooled` | `average`; `pooled` under `spss`; `pooled` under `stata` |
| Subtract the first group from the second | `reverse` | `true` or `false` | `false` |
| Difference under the null hypothesis (advanced) | `null_difference` | number | `0.0` |
| Degrees of freedom for unequal variances (advanced) | `df` | `satterthwaite`, `welch` | `satterthwaite` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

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

## References

- Welch, B. L. (1947). The generalization of 'Student's' problem when several different population variances are involved. Biometrika, 34(1-2), 28-35. <https://doi.org/10.1093/biomet/34.1-2.28> Used for: The test without equal variances.
- Satterthwaite, F. E. (1946). An approximate distribution of estimates of variance components. Biometrics Bulletin, 2(6), 110-114. <https://doi.org/10.2307/3002019> Used for: Degrees of freedom for unequal variances.
- Delacre, M., Lakens, D., & Leys, C. (2017). Why psychologists should by default use Welch's t-test instead of Student's t-test. International Review of Social Psychology, 30(1), 92-101. <https://doi.org/10.5334/irsp.82> Used for: Why the test of Welch is the default.
- Delacre, M., Lakens, D., Ley, C., Liu, L., & Leys, C. (2021). Why Hedges' g\*s based on the non-pooled standard deviation should be reported with Welch's t-test. PsyArXiv. <https://doi.org/10.31234/osf.io/tu6mp> Used for: Effect size with the root of the average variance, and its correction.
- Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related estimators. Journal of Educational Statistics, 6(2), 107-128. <https://doi.org/10.3102/10769986006002107> Used for: Correction for bias and distribution of the effect sizes.
- Cumming, G., & Finch, S. (2001). A primer on the understanding, use, and calculation of confidence intervals that are based on central and noncentral distributions. Educational and Psychological Measurement, 61(4), 532-574. <https://doi.org/10.1177/0013164401614002> Used for: Intervals of effect sizes from the noncentral t distribution.

## Verification

T2, compared with published values.

- Stata manual, ttest: fuel data, pooled and Welch
- Stata esize and esizei: d, g and Glass's delta with intervals, equal and unequal variances
- R, sleep data: Welch test and interval
- Printed SPSS output (Peter, 2024): effect sizes and intervals
