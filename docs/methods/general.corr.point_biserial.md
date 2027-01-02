# Point-biserial correlation

Method ID: `general.corr.point_biserial`. Profiles: `neutral`, `spss`, `stata`.

The Pearson correlation of the continuous first variable with the dichotomous second variable, with both group means, a two-sided t test, and a Fisher interval.

## When to use it

Use it for a continuous variable (`first`) against a true dichotomy (`second` with exactly two distinct values, graded in increasing order), for example a treatment indicator. The coefficient is Pearson's r of the two variables, and its t test is the pooled two-sample t test of the group means.

## Assumptions

- The second variable must have exactly two distinct values on the used cases; otherwise the coefficient is undefined and a reason is shown.
- Pairs follow the missing-values option, as in the bivariate methods.
- For the t test and the Fisher interval the continuous variable is approximately normal within each group.
- A constant variable makes the coefficient undefined.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First variable | `first` | 1 or more | any | number, whole number, true or false |
| Second variable | `second` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `cases`: the pair, complete cases and missing cases.
- `statistics`: mean and standard deviation of both variables on the used cases.
- `groups`: for each of the two levels (in increasing order), the level, its case count, and the mean and standard deviation of the first variable.
- `tests`: the point-biserial r, its Fisher interval, t on n-2 degrees of freedom, and the two-sided p-value.

## References

- Gupta, S. D. (1960). Point biserial correlation coefficient and its generalization. Psychometrika, 25(4), 393-408. <https://doi.org/10.1007/bf02289756> Used for: The point-biserial coefficient as a Pearson correlation with one dichotomous variable.
- Cohen, J. (1988). Statistical Power Analysis for the Behavioral Sciences (2nd ed.). Lawrence Erlbaum Associates. Used for: The Fisher z transformation for comparing two independent correlations; the equivalence of the point-biserial t with the two-sample t.

## Verification

T2, compared with published values.

- SciPy 1.17.1 manual pointbiserialr: r, t and p recomputed from the raw cases; group means checked against the cases
