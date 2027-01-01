# Mixed analysis of variance (between- and within-subject factors)

Method ID: `general.anova.mixed_design`. Profiles: `neutral`, `spss`, `stata`.

Tests one between-subject factor and one within-subject factor with their interaction, with separate errors for the between and within effects.

## When to use it

Use it for a design with one between-subject factor (groups of subjects) and one within-subject factor (times or conditions), testing both main effects and their interaction. The between effect is tested against the subjects within groups, the within effects against the residual (the split-plot decomposition).

## Assumptions

- Every subject must have a value at every level of the within-subject factor, and every between group must have the same number of subjects; otherwise the table is undefined with a reason.
- The univariate F tests assume sphericity for the within-subject factor; no corrections are applied.
- The test needs unweighted cases.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Outcome | `variables` | 1 or more | any | number, whole number, true or false |
| Within-subject factor | `within` | 1 | any | any |
| Subject | `subject` | 1 | any | any |
| Between-subject factor | `between` | 1 | any | any |

## Options

This method has no options.

## Output

- `anova`: between groups (tested against subjects within groups), subjects within groups, the within-subject factor and its interaction with the between factor (both tested against the residual), and the residual.

## References

- Greenhouse, S. W., & Geisser, S. (1959). On methods in the analysis of profile data. Psychometrika, 24(2), 95-112. <https://doi.org/10.1007/BF02289823> Used for: Correction of the degrees of freedom for violated sphericity.
- Huynh, H., & Feldt, L. S. (1970). Conditions under which mean square ratios in repeated measurements designs have an exact F-distribution. Journal of the American Statistical Association, 65(332), 1582-1589. <https://doi.org/10.3102/10769986001001069> Used for: The Huynh-Feldt correction of the degrees of freedom.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent NumPy recomputation of the split-plot decomposition, Python twin in stats/ of this repository: 2 groups by 6 subjects by 3 times, sums of squares partition the total; calibration 300 replicates at level 0.05 (P-101). statsmodels AnovaRM does not support between-subject effects.
