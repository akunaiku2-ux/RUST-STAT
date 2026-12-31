# Bartlett's test of equal variances

Method ID: `general.assumptions.bartlett`. Profiles: `neutral`, `spss`, `stata`.

Tests whether normally distributed variables have the same variance in all groups.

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

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `tests`: the corrected chi-squared statistic, its degrees of freedom, the factor by which it was divided, and `p`.
- The box plots are left out for more than 12 comparisons.

## References

- Bartlett, M. S. (1937). Properties of sufficiency and statistical tests. Proceedings of the Royal Society of London, Series A, 160(901), 268-282. <https://doi.org/10.1098/rspa.1937.0109> Used for: The test statistic and its correction factor.
- Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British Journal of Mathematical and Statistical Psychology, 57(1), 173-181. <https://doi.org/10.1348/000711004849222> Used for: Why this test is not used to choose the next test.

## Verification

T2, compared with published values.

- NIST e-Handbook 1.3.5.7, GEAR data: exact value from the data; recomputed with SciPy 1.17.1 (P-101) from the GEAR data
