# One-way analysis of variance

Method ID: `general.anova.oneway`. Profiles: `neutral`, `spss`, `stata`.

Tests whether two or more groups have the same mean, with the F test and the test of Welch, and gives effect sizes with intervals.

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

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Welch's test (unequal variances) | `welch` | `true` or `false` | `true`; `false` under `spss`; `false` under `stata` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Intervals of epsilon and omega squared (advanced) | `effect_limits` | `population`, `adjusted` | `population`; `adjusted` under `spss` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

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

## References

- Welch, B. L. (1951). On the comparison of several mean values: An alternative approach. Biometrika, 38(3-4), 330-336. <https://doi.org/10.1093/biomet/38.3-4.330> Used for: The test of means for unequal variances.
- Delacre, M., Leys, C., Mora, Y. L., & Lakens, D. (2019). Taking parametric assumptions seriously: Arguments for the use of Welch's F-test instead of the classical F-test in one-way ANOVA. International Review of Social Psychology, 32(1), 13. <https://doi.org/10.5334/irsp.198> Used for: Why the test of Welch is shown by default.
- Okada, K. (2013). Is omega squared less biased? A comparison of three major effect size indices in one-way ANOVA. Behaviormetrika, 40(2), 129-147. <https://doi.org/10.2333/bhmk.40.129> Used for: Bias of eta, epsilon and omega squared.
- Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests of close fit in the analysis of variance and contrast analysis. Psychological Methods, 9(2), 164-182. <https://doi.org/10.1037/1082-989X.9.2.164> Used for: Intervals of effect sizes from the noncentral F distribution.

## Verification

T1, compared with certified reference values.

- NIST StRD analysis of variance: SiRstv, AtmWtAg, SmLs01 and SmLs07; SiRstv F recomputed with SciPy 1.17.1 (P-101) from the certified data
- Printed SPSS output (Newsom, course handout): F, Welch, effect sizes and intervals
- Stata esizei: eta squared with its interval, epsilon and omega squared
