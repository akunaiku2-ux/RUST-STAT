# Information criteria

Method ID: `econ.post.information_criteria`. Profiles: `neutral`, `spss`, `stata`.

Log-likelihood and the AIC, BIC, and AICc information criteria of the fitted model.

## When to use it

Use it to record the log-likelihood and information criteria of a fitted model for comparison across specifications on the same data. The `model` option chooses the fit (OLS by default, or logit, probit, Poisson).

## Assumptions

- The parameter count `k` is the number of mean parameters; for OLS the error variance is treated as a nuisance parameter in the Gaussian log-likelihood, matching statsmodels. AIC and BIC follow `-2 ll + 2k` and `-2 ll + k log n`; AICc adds the small-sample correction and is undefined when `n <= k + 1`.
- The model is refitted internally on the complete cases. Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Model | `model` | `ols`, `logit`, `probit`, `poisson` | `ols` |

## Output

The `coefficients` table repeats the underlying fit. The `summary` table reports n, the parameter count, the log-likelihood, AIC, BIC and AICc.

## References

- Akaike, H. (1974). A new look at the statistical model identification. IEEE Transactions on Automatic Control, 19, 716. <https://doi.org/10.1109/TAC.1974.1100705> Used for: The Akaike information criterion.
- Schwarz, G. (1978). Estimating the dimension of a model. The Annals of Statistics, 6, 461. <https://doi.org/10.1214/aos/1176344136> Used for: The Schwarz Bayesian criterion.

## Verification

T2, compared with published values.

- statsmodels aic/bic on anchors (n=400): OLS ll -521.69939172, AIC 1051.39878345, BIC 1067.36464164; logit AIC 496.61268967; Poisson AIC 885.02606927; see docs/literature/econ-post.md
