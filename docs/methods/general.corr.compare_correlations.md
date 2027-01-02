# Comparing correlations

Method ID: `general.corr.compare_correlations`. Profiles: `neutral`, `spss`, `stata`.

Compares the Pearson correlation of two variables in two independent groups with the Fisher z difference test.

## When to use it

Use it to test whether the Pearson correlation of `first` and `second` differs between the two groups of the `group` variable, which must be two independent samples (their levels are taken in increasing order).

## Assumptions

- The two groups are independent; dependent (overlapping) correlations are out of scope.
- Each group needs at least four complete cases, and a perfect correlation in either group has no finite Fisher transform (a reason is shown).
- The pairs are approximately bivariate normal within each group.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First variable | `first` | 1 or more | any | number, whole number, true or false |
| Second variable | `second` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Alternative | `alternative` | `two_sided`, `greater`, `less` | `two_sided` |

## Output

- `tests`: both group labels, correlations and case counts, the Fisher-z difference with its interval, the Z statistic (the difference over its combined standard error), and the p-value for the chosen alternative (two-sided by default).

## References

- Cohen, J. (1988). Statistical Power Analysis for the Behavioral Sciences (2nd ed.). Lawrence Erlbaum Associates. Used for: The Fisher z transformation for comparing two independent correlations; the equivalence of the point-biserial t with the two-sample t.
- Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28. <https://doi.org/10.1007/BF02294183> Used for: Fisher-z interval variances for rank correlations and their stated ranges.

## Verification

T2, compared with published values.

- Fisher-z difference recomputed with SciPy 1.17.1 (normal p-values; group correlations from the raw cases)
