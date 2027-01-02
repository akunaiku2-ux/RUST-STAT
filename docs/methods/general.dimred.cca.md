# Canonical correlation analysis

Method ID: `general.dimred.cca`. Profiles: `neutral`, `spss`, `stata`.

Canonical correlations between two sets of numeric variables on complete cases, with canonical weights and loadings for each set.

## When to use it

Use it to relate two sets of variables measured on the same cases — for example a set of predictors and a set of outcomes — through the strongest linear combinations of each set. Each root pairs one combination from each set; the canonical correlation is the correlation of that pair.

## Assumptions

- Only complete cases count: a case contributes when every variable of both sets is present, because the canonical variates are linear combinations of all of them.
- Each set needs at least one variable, and no variable may appear in both sets or twice within a set.
- A constant variable leaves the correlations undefined with a reason. A singular set is whitened on its column space, so the roots beyond its rank are zero rather than undefined.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First set | `first_set` | 1 or more | any | number, whole number, true or false |
| Second set | `second_set` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cases`: complete cases and incomplete cases.
- `canonical`: one row per root with the canonical correlation and its square.
- `loadings`: one row per variable of both sets, with the correlation of the variable with its own set's canonical variates.
- `weights`: one row per variable of both sets, with the canonical weights that form the variates.

## References

- Hotelling, H. (1936). Relations between two sets of variates. Biometrika, 28, 321-377. <https://doi.org/10.2307/2333955> Used for: Canonical correlations between two sets of variables.

## Verification

T2, compared with published values.

- USArrests canonical correlations recomputed with NumPy 2.4.6 (eigenvalue route) from the raw cases
