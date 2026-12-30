# Likelihood-ratio test

Method ID: `econ.post.likelihood_ratio_test`. Profiles: `neutral`, `spss`, `stata`.

Likelihood-ratio test against the restricted model dropping the terms columns, chi-squared on the restriction degrees of freedom.

## When to use it

Use it to compare the fitted model against the nested model that drops the `terms` columns: a likelihood-ratio test of their joint exclusion. Choose the underlying model with the `model` option (OLS by default, or logit, probit, Poisson).

## Assumptions

- The restricted model drops exactly the `terms` columns; every term must also be a predictor, and at least one column must remain.
- For OLS the statistic is `n log(RSS restricted / RSS full)`; for the likelihood models it is `2 (ll full - ll restricted)`. Both are referred to a chi-squared distribution on the number of dropped columns.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |
| Test terms | `terms` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Model | `model` | `ols`, `logit`, `probit`, `poisson` | `ols` |

## Output

The `lr_test` table reports the statistic, degrees of freedom and p-value. The `summary` table reports n, both log-likelihoods and the degrees of freedom.

## References

- Wilks, S. S. (1938). The large-sample distribution of the likelihood ratio for testing composite hypotheses. The Annals of Mathematical Statistics, 9, 60. <https://doi.org/10.1214/aoms/1177732360> Used for: The likelihood-ratio test against the restricted model.

## Verification

T2, compared with published values.

- Manual 2(llf-llr) / n log(RSS) on anchors (n=400): OLS drop b 28.88636538 (1 df), logit drop b,d 24.80711420 (2 df), Poisson drop a 42.97174443 (1 df); see docs/literature/econ-post.md
