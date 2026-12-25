# Kruskal-Wallis test

Method ID: `general.nonpar.kruskal_wallis`. Profiles: `neutral`, `spss`, `stata`.

Compares more than two independent groups through their pooled ranks; the tie-corrected H statistic is judged against the chi-square distribution.

## When to use it

Use it to compare more than two independent groups without assuming normality, as the extension of the
Mann-Whitney test. All groups are ranked together and the rank sums are compared with what equal distributions
would give. Two groups are allowed.

## Assumptions

- The cases are independent within and between groups.
- The response needs to be orderable; ties get average ranks and the tie correction is applied to H.
- A statement about group medians needs the distributions to share their shape; epsilon squared then measures the
  share of rank variation between groups.
- Only the asymptotic chi-square p-value is computed. Weighted cases are refused, with a reason in the cells.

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

- The shared `cases` and `groups` tables and box plots of the comparison framework.
- `ranks`: per group the number of cases, the rank sum and the mean rank.
- `tests`: the tie-corrected H, its degrees of freedom, the chi-square p-value and epsilon squared.
- When all values are tied the correction factor is zero and H, p and epsilon squared carry the reason.

## References

- Kruskal, W. H., & Wallis, W. A. (1952). Use of ranks in one-criterion variance analysis. Journal of the American Statistical Association, 47(260), 583-621. <https://doi.org/10.1080/01621459.1952.10483441> Used for: The definition of the H statistic.

## Verification

T2, compared with published values.

- NIST e-Handbook 7.4.1: investment-firm ranks and H (tie-corrected from the printed data)
