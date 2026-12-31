# Indicator cross-loadings

Method ID: `sem.eval.cross_loadings`. Profiles: `neutral`, `spss`, `stata`.

Correlation of every indicator with all construct scores compared with its loading on its own construct.

## When to use it

Use it to inspect the measurement model item by item: each indicator should load highest on its own construct.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Loadings are Pearson correlations between the standardized indicator and each PLS construct score; the own-construct entries reproduce the loadings of `sem.pls.pls_sem`.
- The `own` column is 1 on the indicator's own construct and 0 elsewhere, so violations (a larger entry on a foreign construct) are easy to scan for.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `cross_loadings` table reports one row per indicator and construct pair with the correlation and the own-construct flag.

## References

- Henseler, J., Ringle, C. M., & Sarstedt, M. (2015). A new criterion for assessing discriminant validity in variance-based structural equation modeling. Journal of the Academy of Marketing Science, 43, 115. <https://doi.org/10.1007/s11747-014-0403-8> Used for: Cross-loading discriminant-validity criterion.

## Verification

T2, compared with published values.

- Direct numpy implementation on a synthetic model (n=300): A.a1 loading on A 0.89673415 vs next highest on C 0.63269012; see docs/literature/sem-eval.md
