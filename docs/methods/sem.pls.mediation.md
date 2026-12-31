# Mediation in PLS-SEM

Method ID: `sem.pls.mediation`. Profiles: `neutral`, `spss`, `stata`.

Direct, specific indirect and total effects along every directed path of the structural model.

## When to use it

Use it to decompose effects for every ordered pair of constructs into the direct effect (if an edge exists), each specific indirect effect along a simple directed path, and the total effect.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Only simple paths (no construct repeated) are enumerated, so cyclic models produce longer enumerations; the product of the path coefficients along the path is its specific effect.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `effects` table reports one row per specific effect (kind `direct` or `indirect`, with the path spelled out) and one `total` row per ordered pair, each with its share of the total effect.

## References

- Zhao, X., Lynch, J. G., & Chen, Q. (2010). Reconsidering Baron and Kenny: Lessons for the reporting of mediation. Journal of Consumer Research, 37, 197. <https://doi.org/10.1086/651257> Used for: Direct, indirect and total effects in mediation.

## Verification

T2, compared with published values.

- Direct numpy path enumeration on a synthetic model (n=300): indirect A-\>C-\>D 0.35128321, total A-\>D 0.54553257; see docs/literature/sem-pls.md
