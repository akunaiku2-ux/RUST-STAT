# Levene's test of equal variances

Method ID: `general.assumptions.levene`. Profiles: `neutral`, `spss`, `stata`.

Tests whether numeric variables have the same variance in all groups, with distances from the mean, the median or the trimmed mean.

## When to use it

Use it to compare the spread of a numeric variable between two or more independent groups. The version based on the
median is a good choice if you do not know the shape of the distribution. The version based on the mean has more power
for symmetric distributions without long tails; the one based on the trimmed mean suits long tails.

Do not use it to choose between the t test with and without equal variances: that changes the error rate of the t test
(Zimmerman 2004). The Welch version is a safe default for means.

## Assumptions

- The cases are independent, also between the groups.
- Normality is not required. In small samples the median version rejects somewhat too rarely.
- Case weights are frequencies.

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
| Trimming at each end (%) (advanced) | `trim_percent` | number, 0 to 45 | `5.0` |

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `tests`: an analysis of variance of the distances from the centre of each group, for four versions. The third row has
  the same `F` as the second but fewer denominator degrees of freedom, because the distances may vary more in some groups
  (Satterthwaite 1946). SPSS has such a row too; no published SPSS value was found to compare it with.
- `F` does not exist if the distances do not vary within any group, as with two cases per group.
- The box plots are left out for more than 12 comparisons.

## References

- Brown, M. B., & Forsythe, A. B. (1974). Robust tests for the equality of variances. Journal of the American Statistical Association, 69(346), 364-367. <https://doi.org/10.1080/01621459.1974.10482955> Used for: Levene's test with the median and the trimmed mean.
- Conover, W. J., Johnson, M. E., & Johnson, M. M. (1981). A comparative study of tests for homogeneity of variances, with applications to the outer continental shelf bidding data. Technometrics, 23(4), 351-361. <https://doi.org/10.1080/00401706.1981.10487680> Used for: Comparison of variance tests and the recommendation of the median.
- Satterthwaite, F. E. (1946). An approximate distribution of estimates of variance components. Biometrics Bulletin, 2(6), 110-114. <https://doi.org/10.2307/3002019> Used for: The adjusted degrees of freedom.
- Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British Journal of Mathematical and Statistical Psychology, 57(1), 173-181. <https://doi.org/10.1348/000711004849222> Used for: Why this test is not used to choose the next test.

## Verification

T2, compared with published values.

- NIST e-Handbook 1.3.5.10, GEAR data: median version, exact value from the data; mean and median F recomputed with SciPy 1.17.1 (P-101)
