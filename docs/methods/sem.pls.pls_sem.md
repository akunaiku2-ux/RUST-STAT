# PLS path modeling

Method ID: `sem.pls.pls_sem`. Profiles: `neutral`, `spss`, `stata`.

Path-weighted PLS estimation of composite scores, loadings, weights and path coefficients.

## When to use it

Use it to estimate a PLS path model (PLS-SEM) from its structural model: composite scores, outer loadings and weights, path coefficients, per-construct reliability and R2.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Indicators are standardized per construct. Mode A (reflective) and Mode B (formative and composite) outer estimation with the path weighting scheme; iteration stops when the largest weight change falls below 1e-10 (at most 1000 iterations).
- Reliability (alpha, rho_c, AVE, rho_A) is reported for reflective constructs only; formative and composite constructs show undefined reliability cells and no R2 for exogenous constructs.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `paths` table reports every structural path coefficient. The `loadings` table reports outer loadings and weights per indicator. The `reliability` table reports alpha, rho_c, AVE, rho_A, and R2 per construct.

## References

- Henseler, J., Ringle, C. M., & Sarstedt, M. (2015). A new criterion for assessing discriminant validity in variance-based structural equation modeling. Journal of the Academy of Marketing Science, 43, 115. <https://doi.org/10.1007/s11747-014-0403-8> Used for: Variance-based structural equation modeling with PLS.

## Verification

T2, compared with published values.

- Direct numpy implementation of the path-weighted PLS algorithm on a synthetic model (n=300): path A-\>C 0.61449106, R2 of C 0.54289946; see docs/literature/sem-pls.md
