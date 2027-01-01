# One-sample Hotelling's T² test

Method ID: `general.ttest.hotelling_t2`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the mean vector of several variables equals one value, the same for every variable, with Hotelling's T² statistic.

## When to use it

Use it to test whether the mean vector of several variables equals a single value, the same for every variable, for example to test that several means are all zero at once. Hotelling's T2 generalises Student's t to several variables; the scaled statistic follows an F distribution.

## Assumptions

- The cases are independent, and the vector of each case is approximately multivariate normal.
- Only complete cases are used: a case with a missing value in any variable does not count.
- More complete cases than variables are needed, and the covariance matrix must not be singular.
- The test needs unweighted cases; weighted data are left undefined with a reason. Only one scalar test value is possible, the same for every variable.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Test value for every variable | `test_value` | number | `0.0` |

## Output

- `tests`: the number of complete and incomplete cases, T2, the F statistic, its degrees of freedom and the p-value.

## References

- Hotelling, H. (1931). The generalization of Student's ratio. The Annals of Mathematical Statistics, 2(3), 360-378. <https://doi.org/10.1214/aoms/1177732979> Used for: The T² statistic and its F distribution.
- Rencher, A. C., & Christensen, W. F. (2012). Methods of multivariate analysis (3rd ed.). Wiley. <https://doi.org/10.1002/9781118391686> Used for: A textbook of multivariate analysis.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Python twin in stats/ of this repository (NumPy/Cholesky recomputation; the ICSNP documentation of HotellingsT2 prints no values): hand data 10 by 3, T² 279.624079, F 72.495131; boundary calibration 0.046 at level 0.05 (P-101)
