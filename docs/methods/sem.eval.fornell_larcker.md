# Fornell-Larcker criterion

Method ID: `sem.eval.fornell_larcker`. Profiles: `neutral`, `spss`, `stata`.

Correlations between reflective construct scores compared with each construct's square-root AVE.

## When to use it

Use it as a discriminant-validity check: each construct should share more variance with its own indicators than with any other construct.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Only reflective constructs are compared, using PLS scores from the path-weighted fit and each construct's square-root AVE (see `sem.eval.ave`).
- A pair meets the criterion when both square-root AVEs exceed the absolute score correlation; the `ok` column is 1 exactly then.
- The criterion is known to be insensitive in common constellations; report HTMT alongside (see `sem.eval.htmt`).

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `fornell_larcker` table reports, per reflective construct pair, the score correlation, both square-root AVEs and whether the criterion is met for the pair.

## References

- Fornell, C., & Larcker, D. F. (1981). Evaluating structural equation models with unobservable variables and measurement error. Journal of Marketing Research, 18, 39. <https://doi.org/10.1177/002224378101800104> Used for: The AVE-based Fornell-Larcker criterion.

## Verification

T2, compared with published values.

- Direct numpy implementation on a synthetic model (n=300): A-C correlation 0.69644314 below sqrt-AVE 0.88500983 (A) and 0.92862223 (C); see docs/literature/sem-eval.md
