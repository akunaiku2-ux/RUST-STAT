# Wald test

Method ID: `econ.post.wald_test`. Profiles: `neutral`, `spss`, `stata`.

Wald test that the coefficients of the terms columns are all zero: F for OLS, chi-squared for likelihood models.

## When to use it

Use it to test jointly that several coefficients are zero, or equivalently that dropping those terms does not harm the fit: the `terms` slot lists the columns under test, and the `model` option chooses the underlying fit (OLS by default, or logit, probit, Poisson).

## Assumptions

- The restrictions are whole coefficients set to zero; general linear restriction matrices are not supported.
- Every test term must also be a predictor. The model is refitted internally on the complete cases.
- For OLS the statistic is the F form (Stata `test` convention); for the likelihood models it is the chi-squared Wald form. Standard errors are the conventional ones (no robust covariance option).
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |
| Test terms | `terms` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Model | `model` | `ols`, `logit`, `probit`, `poisson` | `ols` |

## Output

The `coefficients` table repeats the underlying fit. The `wald_test` table reports the statistic, numerator and denominator degrees of freedom (for likelihood models the denominator column repeats the numerator), and the p-value.

## References

- Wald, A. (1943). Tests of statistical hypotheses concerning several parameters when the number of observations is large. Transactions of the American Mathematical Society, 54, 426. <https://doi.org/10.1090/S0002-9947-1943-0012401-3> Used for: The Wald test of coefficient restrictions.

## Verification

T2, compared with published values.

- statsmodels wald\_test on anchor (n=400): OLS F(2,396)=37.27400804 for a=b=0, logit chi2(2)=45.61668919; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-post.md
