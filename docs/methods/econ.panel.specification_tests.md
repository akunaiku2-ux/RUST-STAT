# Panel specification tests (Hausman)

Method ID: `econ.panel.specification_tests`. Profiles: `neutral`, `spss`, `stata`.

Hausman test of fixed against random effects over the common coefficients excluding the constant, with the FWL dummy (LSDV) regression.

## When to use it

Use it to choose between fixed and random effects: the Hausman statistic compares the within and GLS slopes over the common regressors, and the FWL dummy regression shows the LSDV form with every non-reference entity dummy estimated explicitly.

## Assumptions

- The constant is excluded from the Hausman comparison (it is not identified in the within model).
- When the covariance difference is not positive definite the statistic is undefined rather than computed through a generalised inverse.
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

The `hausman` table reports the statistic, degrees of freedom and p-value. The `fwl` table lists each entity dummy except the reference entity, then the constant, then each regressor, with estimates and conventional standard errors; dummy coefficients are effect components relative to the reference entity.

## References

- Hausman, J. A. (1978). Specification tests in econometrics. Econometrica, 46, 1251. <https://doi.org/10.2307/1913827> Used for: The Hausman specification test for fixed against random effects.
- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels hausman on unbalanced anchor: H 0.11771756, p 0.94283991, df 2; balanced anchor H 336.53097018 via generalised inverse (this crate reports Undefined when V\_fe - V\_re is not positive definite); see docs/literature/econ-panel.md
