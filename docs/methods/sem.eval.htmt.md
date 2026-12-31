# HTMT discriminant validity

Method ID: `sem.eval.htmt`. Profiles: `neutral`, `spss`, `stata`.

Heterotrait-monotrait ratio of correlations between reflective constructs from indicator correlations.

## When to use it

Use it to assess discriminant validity between reflective constructs: an HTMT well below 1 (commonly under 0.85 or 0.90) supports that the constructs measure different phenomena.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Only reflective constructs are compared. The heterotrait term is the mean correlation over all indicator pairs across the two constructs; each monotrait term is the mean correlation over pairs within one construct.
- HTMT is the heterotrait mean divided by the geometric mean of the two monotrait means; it is reported empty when a construct has fewer than two indicators or a non-positive monotrait mean.
- No bootstrap inference is performed; the ratio is a point estimate (see `sem.pls.bootstrap` for inference on the PLS fit itself).

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `htmt` table reports, per reflective construct pair, the HTMT ratio together with its heterotrait and monotrait components.

## References

- Henseler, J., Ringle, C. M., & Sarstedt, M. (2015). A new criterion for assessing discriminant validity in variance-based structural equation modeling. Journal of the Academy of Marketing Science, 43, 115. <https://doi.org/10.1007/s11747-014-0403-8> Used for: Heterotrait-monotrait ratio (HTMT).

## Verification

T2, compared with published values.

- Direct numpy HTMT on a synthetic model (n=300): A-C 0.78095305, C-D 0.77173036; see docs/literature/sem-eval.md
