# Heckman two-step selection

Method ID: `econ.micro.heckman_two_step`. Profiles: `neutral`, `spss`, `stata`.

Heckman two-step selection correction: participation probit, then outcome regression with the inverse Mills ratio on the selected sample.

## When to use it

Use it when the outcome is observed only for a selected subsample and selection is related to the outcome error: wages observed only for workers, subsample regressions with nonrandom response. The first-stage probit models participation; the inverse Mills ratio in the outcome equation corrects the selection bias. An exclusion restriction, a selection predictor that is not an outcome predictor, strengthens identification.

## Assumptions

- A row is selected exactly when its response value is present; the probit sample is every row complete on the selection predictors.
- Selection and outcome errors are jointly normal; the lambda coefficient estimates their correlation times the outcome error scale.
- Outcome standard errors are the naive OLS ones from the second stage. Corrected two-step standard errors are a documented divergence and are not reported.
- Case weights are not supported. The selection equation always has an intercept; the intercept option governs only the outcome equation.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Outcome | `response` | 1 or more | any | number, whole number, true or false |
| Outcome predictors | `predictors` | 1 or more | any | number, whole number, true or false |
| Selection predictors | `selection` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |

## Output

The `coefficients` table lists the outcome equation plus the lambda row, with estimates, naive standard errors, t and p-values. The `selection` table lists the probit coefficients with observed-information standard errors. The `summary` table reports the probit sample size, the selected count, the probit log-likelihood and iterations, the outcome sigma and the raw rho ratio (lambda coefficient over sigma).

## References

- Heckman, J. J. (1979). Sample selection bias as a specification error. Econometrica, 47, 153. <https://doi.org/10.2307/1912352> Used for: Two-step selection correction with the inverse Mills ratio.

## Verification

T2, compared with published values.

- statsmodels Probit + manual OLS on anchor (n=300, 183 selected): gamma 0.44898530, 0.87618207, 0.57716921, outcome beta 1.99081029, 1.24068666, lambda 0.50980371, sigma 0.99290200, naive SE 0.17280836, 0.11957255, 0.27228800; see docs/literature/econ-micro.md
