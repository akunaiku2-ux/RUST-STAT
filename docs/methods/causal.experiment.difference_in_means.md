# Difference-in-means (randomised experiment)

Method ID: `causal.experiment.difference_in_means`. Profiles: `neutral`, `spss`, `stata`.

Difference in means between treated and control groups with the Neyman standard error.

## When to use it

Use it to estimate the average treatment effect in a completely randomised experiment from the raw difference in outcome means between the treated and control groups.

## Assumptions

- Assignment is completely randomised, so treated and control groups are comparable in expectation.
- The standard error is the Neyman estimator, which is conservative: it omits the unobservable heterogeneity term. With fewer than two observations in an arm the standard error is undefined.
- The treatment column must contain only 0 and 1, in complete cases, with both arms present.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Treatment | `treatment` | 1 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `effect` table reports the ATE with standard error, z and p-value. The `summary` table reports observations, treated and control counts, and the mean outcome in each arm.

## References

- Imbens, G. W., & Rubin, D. B. (2015). Causal inference for statistics, social, and biomedical sciences: An introduction. Cambridge University Press. <https://doi.org/10.1017/CBO9781139025751> Used for: Completely randomised experiments and the difference-in-means estimator.

## Verification

T2, compared with published values.

- Direct numpy implementation on synthetic randomised experiment (n=200): ATE 0.61769226 (SE 0.15895714); recomputed with numpy 2.4.6 (P-105); see docs/literature/causal-experiment.md
