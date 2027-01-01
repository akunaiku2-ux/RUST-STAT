# Box's M test of equal covariance matrices

Method ID: `general.assumptions.box_m`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the covariance matrices of the variables are the same in all groups, on complete cases, with Box's chi-square and F approximations.

## When to use it

Use it to check whether several groups share one covariance matrix before a pooled-covariance procedure such as linear discriminant analysis or a multivariate analysis of variance. Box's M compares the log-determinants of the group covariance matrices with that of the pooled matrix. Read it sceptically: it rejects far too often under non-normality and outliers, so a rejection alone does not prove the matrices differ in any practically important way (Zimmerman 2004).

## Assumptions

- Within each group the cases are complete (a case missing any variable is left out of its group) and multivariate normal.
- Every group needs more complete cases than there are variables, and every group covariance matrix must be non-singular.
- Weighted data are refused. Groups without complete cases do not take part.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

This method has no options.

## Output

- `groups`: the complete-case count of every level of the group variable.
- `tests`: Box's `M`, then the statistic under both approximations — the F approximation (with numerator and denominator degrees of freedom) and the chi-square approximation. When `M` reaches the bound of the second F form the F statistic is infinite with p = 0.

## References

- Box, G. E. P. (1949). A general distribution theory for a class of likelihood criteria. Biometrika, 36(3-4), 317-346. <https://doi.org/10.1093/biomet/36.3-4.317> Used for: The statistic M and its chi-square and F approximations.
- Rencher, A. C., & Christensen, W. F. (2012). Methods of multivariate analysis (3rd ed.). Wiley. <https://doi.org/10.1002/9781118391686> Used for: The constants of the chi-square and F approximations in the form used here.
- Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British Journal of Mathematical and Statistical Psychology, 57(1), 173-181. <https://doi.org/10.1348/000711004849222> Used for: Why this test is not used to choose the next test.

## Verification

T2, compared with published values.

- Stata 14 values reproduced in the tests of statsmodels 0.15: chi2 = 13.5508 (df 10), F = 1.3543 (df 10, 18377.7) (P-101)
- R values for the second F form in the tests of statsmodels (main branch); heplots example on the Iris data: chi2(20) = 140.94
