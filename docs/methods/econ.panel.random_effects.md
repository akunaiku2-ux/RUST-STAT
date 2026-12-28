# Panel random effects

Method ID: `econ.panel.random_effects`. Profiles: `neutral`, `spss`, `stata`.

Swamy-Arora feasible GLS: partial entity demeaning with theta from the variance components, then OLS.

## When to use it

Use it when entity effects are uncorrelated with the regressors and you want efficiency over the within estimator: Swamy-Arora feasible GLS quasi-demeans by theta_i and runs OLS on the transformed data, weighting the within and between information.

## Assumptions

- The effect is uncorrelated with every regressor; the Hausman test checks this.
- Variance components come from the within and between regressions (sigma2_u truncated at zero, which collapses the estimator to pooled OLS).
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 to 32 | any | number, whole number, true or false |
| Entity | `entity` | 1 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `coefficients` table lists the constant first, then each regressor. The `summary` adds sigma2_e (idiosyncratic), sigma2_u (effect), rho, and the smallest and largest theta_i across entities, beside the usual counts, RSS and R-squared.

## References

- Swamy, P. A. V. B., & Arora, S. S. (1972). The exact finite sample properties of the estimators of coefficients in the error components regression models. Econometrica, 40, 261. <https://doi.org/10.2307/1909405> Used for: Swamy-Arora variance components for feasible GLS.
- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels RandomEffects on balanced anchor: const -0.00035594 (SE 0.08503466), x1 2.39192881 (SE 0.05006010), x2 0.59665429 (SE 0.05843192), sigma2\_e 0.95166495, sigma2\_u 0.15670788, rho 0.14138553, theta 0.34309065; see docs/literature/econ-panel.md
