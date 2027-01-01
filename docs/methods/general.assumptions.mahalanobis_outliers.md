# Mahalanobis outliers

Method ID: `general.assumptions.mahalanobis_outliers`. Profiles: `neutral`, `spss`, `stata`.

Computes the squared Mahalanobis distance of every complete case from the centre of the multivariate data with its chi-square p-value, as an outlier screen.

## When to use it

Use it to screen multivariate data for outlying cases: the squared Mahalanobis distance of each complete case from the centre of the data, measured in units of the sample covariance, so that correlated variables and different scales are handled together. Cases with a small chi-square p-value are candidates for inspection — not automatic deletions.

## Assumptions

- Complete cases only; incomplete cases are counted as missing and are not screened.
- More complete cases than variables are needed, and the sample covariance must be non-singular (no exact linear relation between variables).
- The p-value treats D2 as chi-square with as many degrees of freedom as variables. That is only an approximation because the centre and covariance are estimated from the same data: with large data some small p-values appear even without outliers, and a few genuine outliers inflate the covariance and mask themselves.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cases`: the complete-case count and the number of incomplete cases per split group.
- `outliers`: one row per complete case — its case number, the squared distance `D2`, and the chi-square p-value. The distances sum to `p(n - 1)` exactly.

## References

- Mahalanobis, P. C. (1936). On the generalised distance in statistics. Proceedings of the National Institute of Sciences of India, 2(1), 49-55. <http://ir.isical.ac.in/dspace/handle/1/1268> Used for: The squared Mahalanobis distance D2.
- Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British Journal of Mathematical and Statistical Psychology, 57(1), 173-181. <https://doi.org/10.1348/000711004849222> Used for: Why this test is not used to choose the next test.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Squared distances recomputed with an independent Python implementation (Cholesky solves) (P-101)
- Identities checked: the distances sum to p(n - 1), and they do not change under affine transformations of the variables
