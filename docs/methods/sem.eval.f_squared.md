# f-squared effect size

Method ID: `sem.eval.f_squared`. Profiles: `neutral`, `spss`, `stata`.

Cohen's f-squared effect size of every predictor on each endogenous construct from structural R2 changes.

## When to use it

Use it to judge the substantive contribution of one predictor to an endogenous construct beyond the others: 0.02, 0.15 and 0.35 are the conventional small, medium and large benchmarks.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Scores come from the full path-weighted PLS fit. For each path, R2 with the predictor is compared with R2 from regressing the outcome score on its remaining predictors only (that predictor set to zero weight).
- f2 is (R2 included - R2 excluded) / (1 - R2 included); it is reported empty when either R2 is unavailable or the included R2 is at least 1.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `f_squared` table reports, per structural path, f2 together with the included and excluded R2 values.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Lawrence Erlbaum. <https://doi.org/10.4324/9780203771587> Used for: f-square effect size for regression.

## Verification

T2, compared with published values.

- Direct numpy implementation on a synthetic model (n=300): A-\>C f2 0.66497114 (R2 0.54289946 falls to 0.23894080 without A); see docs/literature/sem-eval.md
