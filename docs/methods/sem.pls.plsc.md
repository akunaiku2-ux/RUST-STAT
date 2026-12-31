# Consistent PLS (PLSc)

Method ID: `sem.pls.plsc`. Profiles: `neutral`, `spss`, `stata`.

Consistent PLS: attenuation-corrected construct correlations, path coefficients and loadings via rho\_A.

## When to use it

Use it when the constructs are common factors (reflective) and consistent, attenuation-corrected estimates are wanted: construct correlations are disattenuated with the Dijkstra-Henseler rho_A reliabilities.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Formative and composite constructs count as perfectly reliable (rho_A equal to 1); reliabilities are clamped to the interval (0, 1] as a numerical guard.
- Reflective loadings are divided by the square root of rho_A.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `paths` table reports the corrected path coefficients re-estimated from the corrected construct correlations. The `loadings` table reports the corrected reflective loadings. The `reliability` table reports alpha, rho_c, AVE and rho_A per construct.

## References

- Dijkstra, T. K., & Henseler, J. (2015). Consistent partial least squares path modeling. MIS Quarterly, 39, 297. <https://doi.org/10.25300/MISQ/2015/39.2.02> Used for: Consistent PLS and the rho\_A reliability coefficient.

## Verification

T2, compared with published values.

- Direct numpy PLSc implementation on a synthetic model (n=300): corrected path A-\>C 0.69519665 vs PLS 0.61449106, rho\_A(A) 0.86491126; see docs/literature/sem-pls.md
