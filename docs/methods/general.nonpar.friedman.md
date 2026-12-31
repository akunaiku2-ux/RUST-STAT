# Friedman test

Method ID: `general.nonpar.friedman`. Profiles: `neutral`, `spss`, `stata`.

Compares several treatments in complete blocks through the within-block ranks; the Q statistic is judged against the chi-square distribution, with the Iman-Davenport F form, Kendall's W, and an exact within-block permutation p-value.

## When to use it

Use it to compare several treatments measured on the same blocks, such as the same patients under each treatment
or the same judges scoring each method. The observations are ranked within each block, so block differences in
level cancel. For two treatments the signed-rank test is the paired counterpart.

## Assumptions

- Each block holds exactly one observation per treatment; incomplete or duplicated blocks are dropped and counted.
- The blocks are independent, and the observations only need to be orderable within a block.
- Ties get average ranks and a tie correction. The headline statistic is the chi-square Q; the F form is better
  calibrated for small numbers of blocks, and W measures the agreement of the blocks.
- Weighted cases are refused, with a reason in the cells.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variable | `variables` | 1 or more | any | number, whole number, true or false |
| Treatment | `group` | 1 | any | any |
| Block | `block` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: the complete blocks used and the blocks dropped.
- `ranks`: per treatment the rank sum and the mean rank over the blocks.
- `tests`: Q with degrees of freedom and chi-square p-value, the Iman-Davenport F with its degrees of freedom and
  p-value, Kendall's W, and the exact within-block permutation p-value when feasible.
- At perfect agreement (W = 1) F is infinite and its cells carry the reason. Box plots by treatment appear for at
  most 12 treatments.

## References

- Friedman, M. (1937). The use of ranks to avoid the assumption of normality implicit in the analysis of variance. Journal of the American Statistical Association, 32(200), 675-701. <https://doi.org/10.1080/01621459.1937.10503522> Used for: The two-way analysis of variance by ranks.
- Iman, R. L., & Davenport, J. M. (1980). Approximations of the critical region of the F-statistic in two-way analysis of variance by ranks. Communications in Statistics - Theory and Methods, 9(6), 571-595. <https://doi.org/10.1080/03610928008827904> Used for: The better-calibrated F form for small samples.
- Kendall, M. G., & Babington Smith, B. (1939). The problem of m rankings. Annals of Mathematical Statistics, 10(3), 275-287. <https://doi.org/10.1214/aoms/1177732186> Used for: The coefficient of concordance W.

## Verification

T2, compared with published values.

- Hollander & Wolfe (1973) rounding times as printed in the R friedman.test manual: rank sums, Q, F, W and exact p-value computed from the printed data; Q recomputed with SciPy 1.17.1 (P-101) from the printed data
