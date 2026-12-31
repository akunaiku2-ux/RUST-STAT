# Covariance-based SEM (ML)

Method ID: `sem.cb.cbsem_ml`. Profiles: `neutral`, `spss`, `stata`.

Maximum-likelihood estimation of reflective factor models and structural paths from the sample covariance matrix, with Hessian standard errors.

## When to use it

Use it to estimate and test a full latent-variable model — measurement and structural parts jointly — when the reflective specification is taken as given and multivariate normality is a defensible approximation. Unlike PLS-SEM it models the indicator covariances directly, so global fit (chi-square, CFI, RMSEA) can be judged.

## Assumptions

The structural model (constructs with indicator columns and structural paths) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Every construct must be reflective, without higher-order constructs or moderations; the first indicator of each construct is the marker with loading fixed to 1.
- Standard errors come from the inverse Hessian of the ML discrepancy at the optimum, scaled by 2/(n-1).
- Degrees of freedom are the number of distinct sample-covariance elements minus the number of free parameters.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `loadings` table reports every indicator loading with standard error, z and p-value (marker loadings are fixed at 1 without a standard error). The `errors` table reports indicator error variances, `paths` the structural coefficients with standard errors, `exogenous` the factor variances and covariances of exogenous constructs, `disturbances` the structural disturbance variances of endogenous constructs, and `fit` the chi-square test with CFI, TLI, RMSEA, SRMR, GFI, AGFI, NFI, RFI and IFI.

## References

- Jöreskog, K. G. (1969). A general approach to confirmatory maximum likelihood factor analysis. Psychometrika, 34, 183. <https://doi.org/10.1007/BF02289343> Used for: Maximum-likelihood estimation of confirmatory factor models.
- Hu, L., & Bentler, P. M. (1999). Cutoff criteria for fit indexes in covariance structure analysis: Conventional criteria versus new alternatives. Structural Equation Modeling, 6, 1. <https://doi.org/10.1080/10705519909540118> Used for: Fit indexes and their cutoff criteria.

## Verification

T2, compared with published values.

- Direct numpy/scipy ML fit (BFGS) on a synthetic reflective model (n=300): X1-\>M 0.46786059, M-\>Y 0.55554085, chi2 38.20641564 (df 49); cross-checked with semopy 2.3.11 (MLW/SLSQP): paths and loadings agree within 5e-4; see docs/literature/sem-cb.md
