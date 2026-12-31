# Mann-Whitney U test

Method ID: `general.nonpar.mann_whitney`. Profiles: `neutral`, `spss`, `stata`.

Compares two independent groups through their pooled ranks and the permutation distribution of U; also reports the probability that a case from the first group exceeds a case from the second and the Hodges-Lehmann estimate.

## When to use it

Use it to compare two independent groups when the response is not assumed normal: the question is whether a case
from the first group tends to be larger than a case from the second. The statistic ranks both groups together, so
it only needs the response to be orderable. For more than two groups use the Kruskal-Wallis test.

## Assumptions

- The cases are independent within and between groups.
- The null hypothesis is stochastic equality, P(X > Y) + P(X = Y)/2 = 1/2. It is a statement about medians only
  when the two distributions differ by a shift; the Hodges-Lehmann estimate then reads as that shift.
- Ties get average ranks; the exact p-value and interval use the permutation distribution of the observed ranks.
- Weighted cases are refused, with a reason in the cells.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Exact p-value | `exact_p` | `true` or `false` | `true`; `false` under `spss` |
| Continuity correction | `continuity_correction` | `true` or `false` | `false` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- The shared `cases` and `groups` tables and box plots of the comparison framework.
- `ranks`: per group the number of cases, the rank sum and the mean rank.
- `tests`: U of the first group, its expectation and tie-corrected variance, z, the asymptotic p-value, the exact
  p-value when requested and feasible, P(X > Y) + P(X = Y)/2, and the Hodges-Lehmann estimate with its interval.
- When all values are tied, z, the p-values and the interval carry the reason; the estimate and the probability
  are still shown.

## References

- Mann, H. B., & Whitney, D. R. (1947). On a test of whether one of two random variables is stochastically larger than the other. Annals of Mathematical Statistics, 18(1), 50-60. <https://doi.org/10.1214/aoms/1177730491> Used for: The definition of U and its hypothesis.
- Divine, G. W., Norton, H. J., Barón, A. E., & Juarez-Colunga, E. (2018). The Wilcoxon-Mann-Whitney procedure fails as a test of medians. The American Statistician, 72(3), 278-286. <https://doi.org/10.1080/00031305.2017.1305291> Used for: The test concerns the probability, not equal medians, except under a shift model.
- Hodges, J. L., & Lehmann, E. L. (1963). Estimates of location based on rank tests. Annals of Mathematical Statistics, 34(2), 598-611. <https://doi.org/10.1214/aoms/1177704172> Used for: The Hodges-Lehmann estimate as the median of all pairwise differences.
- Bauer, D. F. (1972). Constructing confidence sets using rank statistics. Journal of the American Statistical Association, 67(339), 687-690. <https://doi.org/10.1080/01621459.1972.10481279> Used for: Confidence intervals by inverting the rank test.

## Verification

T2, compared with published values.

- NIST e-Handbook 7.3.5: wafer ranks, U and z (tie-corrected from the printed data); U recomputed with SciPy 1.17.1 (P-101), whose asymptotic p uses continuity correction
- Exact p-value and interval by enumeration over the C(22,11) rank assignments
