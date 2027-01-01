# Balanced n-way factorial analysis of variance

Method ID: `general.anova.nway_factorial`. Profiles: `neutral`, `spss`, `stata`.

Tests all main effects and interactions of two or more factors in a complete balanced design, with the orthogonally decomposed sums of squares.

## When to use it

Use it for a complete factorial design with two or more factors when every combination of factor levels occurs the same number of times. All main effects and interactions are tested against the within-cell error; on balanced data these are the orthogonal sums of squares that Type III also gives.

## Assumptions

- Every combination of factor levels must occur, with the same number of cases in every cell; unbalanced data are refused with a reason.
- The test needs unweighted cases, and more cases than cells for an error term.
- The cases are independent.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Outcome | `variables` | 1 or more | any | number, whole number, true or false |
| Factors | `factors` | 2 or more | any | any |

## Options

This method has no options.

## Output

- `anova`: one row per main effect and interaction (named by their factors), and the within-cell error row.

## References

- Langsrud, O. (2003). ANOVA for unbalanced data: Use Type II instead of Type III sums of squares. Statistics and Computing, 13(2), 163-167. <https://doi.org/10.1023/A:1023260610025> Used for: Comparison of the types of sums of squares.

## Verification

T2, compared with published values.

- statsmodels OLS Type III with sum coding on balanced data, Python twin in stats/ of this repository: 2x2x2 design, all seven terms and residual agree to 1e-12 (P-101)
