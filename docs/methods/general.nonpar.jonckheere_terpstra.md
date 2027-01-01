# Jonckheere-Terpstra trend test

Method ID: `general.nonpar.jonckheere_terpstra`. Profiles: `neutral`, `spss`, `stata`.

Tests an ordered trend over independent groups: whether the distributions shift monotonically with the order of the groups.

## When to use it

Use it when the groups have a natural order (dose, time, severity) and the question is whether the distributions shift monotonically along that order, rather than merely differ somewhere as in Kruskal-Wallis.

## Assumptions

- The groups are independent and their order is the one in the data (the group levels as they occur).
- The variance is the exact permutation variance conditional on the pooled values, ties included.
- The `alternative` option selects an increasing trend, a decreasing trend, or the two-sided test; the default is two-sided.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `tests`: J, its expectation, its permutation variance, the standardised statistic z, and the p-value for the chosen alternative.
- If all values are tied the variance is zero and z and p are undefined with a reason.

## References

- Jonckheere, A. R. (1954). A distribution-free k-sample test against ordered alternatives. Biometrika, 41(1-2), 133-145. <https://doi.org/10.1093/biomet/41.1-2.133> Used for: The definition of the test against ordered alternatives.
- Terpstra, T. J. (1952). The asymptotic normality and consistency of Kendall's test against trend, when ties are present in one ranking. Indagationes Mathematicae (Proceedings), 14, 195-203. <https://doi.org/10.1016/s1385-7258(52)50043-x> Used for: Asymptotic normality of the trend statistic with ties.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 normal tails and brute-force permutation enumeration of the variance (15 small cases, ties included): J 25, var 20.25, z 2.555556; tied case J 24.5, var 18.607143, z 2.665987
