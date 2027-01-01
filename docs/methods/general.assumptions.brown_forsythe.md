# Brown-Forsythe test of equal variances

Method ID: `general.assumptions.brown_forsythe`. Profiles: `neutral`, `spss`, `stata`.

Tests whether numeric variables have the same variance in all groups, with distances from the median of each group; the moderate form of Levene's test for non-normal distributions.

## When to use it

Use it to check whether groups have the same spread before reading a pooled-variance comparison or an analysis of variance, especially when the distributions are not normal. It is the median row of Levene's test: the same analysis of variance, but on the distances from the group medians instead of from the means. Choose it before seeing the results; do not run several centre rows and report the one that suits (Zimmerman 2004).

## Assumptions

- The cases in different groups are independent.
- The `group` variable has between two and 100 categories (levels); the reported F uses the ordinary denominator degrees of freedom.
- Case weights count as frequencies, centered on the weighted median; for survey weights the test is not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise`; `listwise` under `spss` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `tests`: the median-centred F statistic with its numerator and denominator degrees of freedom and p-value, per variable and split group. The centre column reads `Median`.
- In small samples the p-value tends to be conservative.

## References

- Brown, M. B., & Forsythe, A. B. (1974). Robust tests for the equality of variances. Journal of the American Statistical Association, 69(346), 364-367. <https://doi.org/10.1080/01621459.1974.10482955> Used for: Levene's test with the median; more robust against departures from normality.
- Conover, W. J., Johnson, M. E., & Johnson, M. M. (1981). A comparative study of tests for homogeneity of variances, with applications to the outer continental shelf bidding data. Technometrics, 23(4), 351-361. <https://doi.org/10.1080/00401706.1981.10487680> Used for: Comparison of variance tests and the recommendation of the median.
- Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British Journal of Mathematical and Statistical Psychology, 57(1), 173-181. <https://doi.org/10.1348/000711004849222> Used for: Why this test is not used to choose the next test.

## Verification

T2, compared with published values.

- NIST e-Handbook 1.3.5.10, GEAR data: median version F = 1.705918, exact from the data; recomputed with SciPy 1.17.1 levene (center 'median') (P-101)
