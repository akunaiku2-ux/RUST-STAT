# Covariance-based SEM (MLM)

Method ID: `sem.cb.cbsem_mlm`. Profiles: `neutral`, `spss`, `stata`.

ML estimation with Satorra-Bentler scaling and robust sandwich standard errors.

## When to use it

Use it when the same ML point estimates are wanted but the data depart from multivariate normality (skewness, excess kurtosis, outliers): the chi-square is scaled by the Satorra-Bentler factor c and standard errors become robust sandwich estimates that stay calibrated under non-normality.

## Assumptions

The structural model (constructs with indicator columns and structural paths) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Every construct must be reflective, without higher-order constructs or moderations; the first indicator of each construct is the marker with loading fixed to 1.
- The scaling factor c = tr(U Gamma-hat)/df and the robust covariance (2/(n-1)) A-inverse (Delta-prime Gamma-inverse Gamma-hat Gamma-inverse Delta) A-inverse use the empirical asymptotic covariance of the sample covariance elements.
- Incremental fit indexes use each model's own scaling factor (target and baseline independence model scaled separately).

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The same six tables as `sem.cb.cbsem_ml` (`loadings`, `errors`, `paths`, `exogenous`, `disturbances`, `fit`), but with robust standard errors; the `fit` table additionally reports the scaling factor `sb_c` as its first row and uses the scaled chi-square for the p-value and indexes.

## References

- Jöreskog, K. G. (1969). A general approach to confirmatory maximum likelihood factor analysis. Psychometrika, 34, 183. <https://doi.org/10.1007/BF02289343> Used for: Maximum-likelihood estimation of confirmatory factor models.
- Chou, C.-P., Bentler, P. M., & Satorra, A. (1991). Scaled test statistics and robust standard errors for non-normal data in covariance structure analysis: A Monte Carlo study. British Journal of Mathematical and Statistical Psychology, 44, 347. <https://doi.org/10.1111/j.2044-8317.1991.tb00966.x> Used for: Satorra-Bentler scaled test statistics and robust standard errors.

## Verification

T2, compared with published values.

- Direct numpy/scipy ML fit with Satorra-Bentler scaling on a synthetic reflective model (n=300): scaling c 0.98200629, scaled chi2 38.90648784; see docs/literature/sem-cb.md
