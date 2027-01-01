# Cochran's Q test

Method ID: `general.crosstabs.cochran_q`. Profiles: `neutral`, `spss`, `stata`.

Compares the proportions of success of two or more binary variables measured on the same cases: Cochran's Q tests whether all the proportions are equal.

## When to use it

Use it when the same cases answer several binary questions or pass several binary conditions — the same patient tested by k methods, the same shopper shown k advertisements. It is the extension of McNemar's test from two variables to k: it asks whether the proportions of success are all equal.

## Assumptions

- The cases (blocks) are independent; the k responses of one case are related by design.
- Each variable has two categories. The `event` option chooses which one counts as a success — the same category for every variable.
- A case with a missing value in any variable is left out entirely. Case weights count as frequencies; for survey weights the test is not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Binary response variables | `variables` | 2 or more | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Category that counts as success | `event` | `last`, `first` | `last`; `first` under `spss` |

## Output

- `conditions`: successes, cases and the proportion of success of each variable, over the complete cases.
- `tests`: Cochran's Q with k − 1 degrees of freedom. With k = 2 it equals McNemar's uncorrected chi-squared.
- If every complete case has the same result on all variables, Q is undefined: such cases cannot distinguish the conditions.

## References

- Cochran, W. G. (1950). The comparison of percentages in matched samples. Biometrika, 37(3-4), 256-266. <https://doi.org/10.1093/biomet/37.3-4.256> Used for: The Q test for matched samples.

## Verification

T2, compared with published values.

- R package DescTools, CochranQTest: Q = 4.2 (df 3) and Q = 1.2174 (df 4) on the documented tables
- statsmodels 0.15 contingency\_tables: cochrans\_q reproduces both values and reduces to McNemar when k = 2
