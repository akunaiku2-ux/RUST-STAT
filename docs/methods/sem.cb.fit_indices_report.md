# SEM fit indices report

Method ID: `sem.cb.fit_indices_report`. Profiles: `neutral`, `spss`, `stata`.

Complete fit indexes of the ML model including the 90% RMSEA confidence interval.

## When to use it

Use it to judge global model fit before interpreting individual parameters: the chi-square exact-fit test, incremental indexes against the independence baseline, RMSEA with its 90% interval, SRMR and the GFI family.

## Assumptions

The structural model (constructs with indicator columns and structural paths) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Every construct must be reflective, without higher-order constructs or moderations; the first indicator of each construct is the marker with loading fixed to 1.
- The baseline model is the independence model (free indicator variances only); the RMSEA interval inverts the noncentral chi-square distribution at the fitted noncentrality.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `fit_indices` table reports, in order: chisq, df, p_value, cmin_df, cfi, tli, rmsea, rmsea_lo, rmsea_hi, srmr, gfi, agfi, nfi, rfi and ifi.

## References

- Jöreskog, K. G. (1969). A general approach to confirmatory maximum likelihood factor analysis. Psychometrika, 34, 183. <https://doi.org/10.1007/BF02289343> Used for: Maximum-likelihood estimation of confirmatory factor models.
- Hu, L., & Bentler, P. M. (1999). Cutoff criteria for fit indexes in covariance structure analysis: Conventional criteria versus new alternatives. Structural Equation Modeling, 6, 1. <https://doi.org/10.1080/10705519909540118> Used for: Fit indexes and their cutoff criteria.

## Verification

T2, compared with published values.

- Direct numpy/scipy ML fit on a synthetic reflective model (n=300): CFI 1.00000000, TLI 1.00497245, RMSEA 0.00000000 (90% CI 0.00000000-0.02033584), SRMR 0.02636392; cross-checked with semopy 2.3.11: df 49, TLI and RMSEA agree; see docs/literature/sem-cb.md
