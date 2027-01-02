# Correlation matrix tests

Method ID: `general.corr.correlation_matrix_tests`. Profiles: `neutral`, `spss`, `stata`.

Bartlett's sphericity test of the correlation matrix of several variables from complete cases, with the matrix itself and its pairwise tests.

## When to use it

Use it to test whether several variables are mutually uncorrelated (an identity correlation matrix) and to inspect the matrix itself with its per-pair tests. The determinant and Bartlett's statistic rest on one listwise-complete sample.

## Assumptions

- Only cases complete on all variables are used, so every pair rests on the same n; case weights are not supported.
- Bartlett's chi-squared approximation needs (approximately) multivariate normal variables.
- A singular matrix (non-positive determinant or smallest eigenvalue) is reported with a reason in the determinant and statistic cells; the matrix and the pairs still show what can be computed.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `tests`: the determinant of the correlation matrix and Bartlett's sphericity statistic with its degrees of freedom and p-value.
- `matrix`: the Pearson correlation matrix of the complete cases.
- `pairs`: each pair's r, Fisher interval, t on n-2 degrees of freedom, and two-sided p-value.

## References

- Bartlett, M. S. (1954). A note on the multiplying factors for various chi-squared approximations. Journal of the Royal Statistical Society, Series B, 16(2), 296-298. <https://doi.org/10.1111/j.2517-6161.1954.tb00174.x> Used for: The sphericity test of a correlation matrix with the (2p + 5)/6 correction factor.

## Verification

T2, compared with published values.

- Determinant, Bartlett statistic and pairwise tests recomputed with SciPy 1.17.1 (eigenvalues of the correlation matrix; chi-squared upper tail)
