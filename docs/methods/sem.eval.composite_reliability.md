# Composite reliability

Method ID: `sem.eval.composite_reliability`. Profiles: `neutral`, `spss`, `stata`.

Composite reliability rho\_c of reflective constructs from PLS loadings.

## When to use it

Use it to judge the internal consistency of reflective measurement blocks: values around 0.70 and above are usually considered acceptable.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Only reflective constructs are reported. With loadings lambda on standardized indicators, rho_c is (sum lambda)^2 divided by (sum lambda)^2 plus the sum of error variances (1 - lambda^2).
- The loadings come from the path-weighted PLS fit of `sem.pls.pls_sem`; formative constructs have no rho_c and are omitted.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `composite_reliability` table reports rho_c per reflective construct.

## References

- Fornell, C., & Larcker, D. F. (1981). Evaluating structural equation models with unobservable variables and measurement error. Journal of Marketing Research, 18, 39. <https://doi.org/10.1177/002224378101800104> Used for: Composite reliability rho\_c.

## Verification

T2, compared with published values.

- Direct numpy implementation on a synthetic model (n=300): rho\_c of A 0.91548585, C 0.94945616; see docs/literature/sem-eval.md
