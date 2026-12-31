# Copula endogeneity correction

Method ID: `sem.pls.copula_endogeneity`. Profiles: `neutral`, `spss`, `stata`.

Gaussian copula control-function correction of path coefficients with endogenous regressors.

## When to use it

Use it to correct path coefficients for endogeneity (for example omitted variables correlated with an endogenous predictor) with the Gaussian copula control-function approach.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Each endogenous construct score is regressed on its predecessors plus, for every endogenous predecessor, the copula term (inverse normal CDF of its average rank divided by n+1). Coefficients on the original predecessors are then corrected, and the copula coefficients indicate the endogeneity correction.
- The endogenous predictor must be non-normal for the correction to be identified.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `copula` table reports, per path, the original PLS coefficient, the copula-corrected coefficient, and the coefficient of the copula term (undefined for exogenous predecessors).

## References

- Park, S., & Gupta, S. (2012). Handling endogenous regressors by joint estimation using copulas. Marketing Science, 31, 567. <https://doi.org/10.1287/mksc.1120.0718> Used for: Gaussian copula correction for endogeneity.

## Verification

T2, compared with published values.

- Direct numpy copula correction on a synthetic model (n=300): corrected A-\>C 1.23174483 (copula coefficient -0.71371857); see docs/literature/sem-pls.md
