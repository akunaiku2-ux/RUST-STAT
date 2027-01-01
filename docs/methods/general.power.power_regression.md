# Power of a regression

Method ID: `general.power.power_regression`. Profiles: `neutral`, `spss`, `stata`.

Power of the overall regression F test for f squared and the number of predictors, from the noncentral F distribution.

## When to use it

Use it to plan a multiple regression: the total number of cases needed so that the overall R-squared F test detects an assumed f squared with the chosen probability.

## Assumptions

- f squared is R-squared over 1 minus R-squared for the population value assumed; the errors are about normal and independent.
- Power is exact from the noncentral F distribution with predictors degrees of freedom, residual degrees of freedom N-p-1, and noncentrality N f squared.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Target power | `target_power` | number, 0.01 to 0.999 | `0.8` |
| Sample size | `sample_size` | whole number, 1 to 10000000 | `50` |
| Effect size f squared | `effect_f2` | number, 0 to 1000 | `0.15` |
| Predictors | `predictors` | whole number, 1 to 10000 | `3` |

## Output

- `power`: one row with f squared, the number of predictors, the supplied total N, achieved power, required total N, the critical value, the noncentrality, and both degrees of freedom.
- The supplied N must exceed the number of predictors plus one; otherwise achieved power is undefined with a reason.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect sizes d, f, and f squared and sample-size tables.
- Faul, F., Erdfelder, E., Buchner, A., & Lang, A.-G. (2009). Statistical power analyses using G\*Power 3.1: Tests for correlation and regression analyses. Behavior Research Methods, 41(4), 1149-1160. <https://doi.org/10.3758/BRM.41.4.1149> Used for: Correlation and regression power.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 ncf: f2 = 0.15 with p = 3 requires total N = 77; power at N = 50 is 0.582130.
