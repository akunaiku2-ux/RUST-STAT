# Mood's median test

Method ID: `general.nonpar.mood_median`. Profiles: `neutral`, `spss`, `stata`.

Tests a common median over more than two independent groups through the table of values above and at or below the pooled median; the statistic is Pearson's chi-square without Yates' correction.

## When to use it

Use it to compare the medians of several independent groups without assuming normality, especially with skewed data or outliers where a mean-based test would mislead.

## Assumptions

- The cases are independent within and between groups.
- Values equal to the pooled median count as below it, following the usual convention.
- No Yates correction is applied, including for two groups; the p-value is the upper tail of the chi-square distribution on k-1 degrees of freedom.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `counts`: per group N, the count above the pooled median and the count at or below it.
- `tests`: the pooled median, chi-square, degrees of freedom and p-value.
- If every value lies on one side of the pooled median (for example all values tied), the statistic is undefined with a reason.

## References

- Mood, A. M. (1954). On the asymptotic efficiency of certain nonparametric two-sample tests. Annals of Mathematical Statistics, 25(3), 514-522. <https://doi.org/10.1214/aoms/1177728719> Used for: The definition of the median test.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 median\_test (correction=False): two groups \[\[2,4\],\[4,3\]\] chi2 0.736961 p 0.390636; three groups \[\[2,1,4\],\[2,4,2\]\] chi2 2.410714 p 0.299585
