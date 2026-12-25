# Wilcoxon signed-rank test

Method ID: `general.nonpar.wilcoxon`. Profiles: `neutral`, `spss`, `stata`.

Compares two paired measurements through the ranks of their differences; the null hypothesis is a zero median difference. Zero differences may stay in the ranking (Pratt) or be dropped before ranking (Wilcoxon).

## When to use it

Use it to compare two measurements of the same cases, such as before and after, when the differences are not
assumed normal. It ranks the absolute differences and asks whether the positive and negative ranks balance, which
tests a zero median difference. The first variable of `first` is paired with the first of `second`, and so on.

## Assumptions

- The pairs are independent of each other.
- Zero differences are handled by the `zero_method` option: `pratt` (the default here and under Stata) ranks them
  and lets them enter the mean and variance; `wilcoxon` (the SPSS default) drops them before ranking.
- The pseudomedian is the median of the Walsh averages of the nonzero differences; it locates the centre of the
  differences without a symmetry assumption on the test itself.
- Weighted cases are refused, with a reason in the cells.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First measurement | `first` | 1 or more | any | number, whole number, true or false |
| Second measurement | `second` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Exact p-value | `exact_p` | `true` or `false` | `true`; `false` under `spss` |
| Continuity correction | `continuity_correction` | `true` or `false` | `false` |
| Zero-difference handling | `zero_method` | `pratt`, `wilcoxon` | `pratt`; `wilcoxon` under `spss` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: the complete pairs and the excluded cases.
- `signed_ranks`: the numbers of positive, negative and zero differences and their rank sums under the chosen rule.
- `tests`: T+, its expectation and variance, z, the asymptotic p-value, the exact p-value when requested and
  feasible, the zero rule used, and the pseudomedian with its interval.
- Box plots of the two measurements, for at most 12 pairs.

## References

- Wilcoxon, F. (1945). Individual comparisons by ranking methods. Biometrics Bulletin, 1(6), 80-83. <https://doi.org/10.2307/3001968> Used for: The definition of the signed-rank test.
- Pratt, J. W. (1959). Remarks on zeros and ties in the Wilcoxon signed rank procedures. Journal of the American Statistical Association, 54(287), 655-667. <https://doi.org/10.1080/01621459.1959.10501526> Used for: Zero differences stay in the ranking and enter the variance.
- Hodges, J. L., & Lehmann, E. L. (1963). Estimates of location based on rank tests. Annals of Mathematical Statistics, 34(2), 598-611. <https://doi.org/10.1214/aoms/1177704172> Used for: The pseudomedian as the median Walsh average and its interval.
- Bauer, D. F. (1972). Constructing confidence sets using rank statistics. Journal of the American Statistical Association, 67(339), 687-690. <https://doi.org/10.1080/01621459.1972.10481279> Used for: Confidence intervals by inverting the rank test.

## Verification

T2, compared with published values.

- Stata manual \[R\] signrank: fuel example sums, variance, z and exact p-value
- Exact p-value by enumeration over all 2048 sign assignments
