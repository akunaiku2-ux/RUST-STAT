# Average variance extracted

Method ID: `sem.eval.ave`. Profiles: `neutral`, `spss`, `stata`.

AVE of reflective constructs from PLS loadings and its square root.

## When to use it

Use it to judge convergent validity: an AVE of 0.50 or more means the construct explains at least half of its indicators' variance.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Only reflective constructs are reported. AVE is the mean squared loading on standardized indicators; the square root is the quantity compared with construct correlations in the Fornell-Larcker criterion.
- The loadings come from the path-weighted PLS fit of `sem.pls.pls_sem`; formative constructs have no AVE and are omitted.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `ave` table reports AVE and its square root per reflective construct.

## References

- Fornell, C., & Larcker, D. F. (1981). Evaluating structural equation models with unobservable variables and measurement error. Journal of Marketing Research, 18, 39. <https://doi.org/10.1177/002224378101800104> Used for: Average variance extracted (AVE).

## Verification

T2, compared with published values.

- Direct numpy implementation on a synthetic model (n=300): AVE of A 0.78324241 (sqrt 0.88500983), C 0.86233925; see docs/literature/sem-eval.md
