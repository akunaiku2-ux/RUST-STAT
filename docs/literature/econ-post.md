# `econ.post`: postestimation tests and combinations (C-124)

Specification for the five P1 methods of `econ.post`: Wald tests of
coefficient restrictions, linear and nonlinear combinations of
coefficients, likelihood-ratio tests against a restricted model,
and information criteria. Each method refits the underlying model
internally (the crate pattern, as in `econ.micro.margins`) on the
complete cases, with the `model` option choosing `ols` (default),
`logit`, `probit`, or `poisson`. The covariance is the conventional
one: `sigma2 (X'X)^-1` for OLS, the inverse observed information
otherwise.

Shared slots: `response` (1), `predictors` (1 or more numeric), and
for the test/combination methods `terms` (1 or more numeric
columns). The `terms` slot names predictor columns; implementations
require every term to appear in `predictors`.

## `wald_test`

Joint test that the coefficients of the `terms` columns are all
zero. With `b_R` the subvector and `V_R` its covariance block,

```text
W = b_R' V_R^-1 b_R.
```

For OLS the statistic is reported as `F = W / q` on `(q, n - k)`
degrees of freedom (the Stata `test` convention; `statsmodels`
`wald_test(use_f=True)` agrees); for the likelihood models `W` is
reported against a chi-squared distribution on `q` degrees of
freedom (`statsmodels` `wald_test`).

Outputs: `coefficients` (the underlying fit) and `wald_test`
(statistic, numerator df, denominator df — the residual df for OLS,
the numerator df again otherwise — and p-value).

## `lincom`

Linear combination `w'b` of the coefficients. The `terms` slot
lists the slope columns; the `weights` text option gives
comma-separated weights aligned with `terms` (empty means all
ones), and the `intercept_weight` float option (default 0) weights
the intercept. The standard error is `sqrt(w' V w)`.

Outputs: `coefficients`, `combination` (estimate, standard error,
z, p), and `summary` (`n`, `parameters`).

## `nlcom`

Nonlinear combination `g(b)` given by the `expression` text option
in a small calculator grammar: decimal numbers, coefficient names
(any `terms` column or `predictors` column), `const` for the
intercept (also accepted as `_cons`), the operators `+ - * / ^`
(`^` right-associative, unary minus supported), parentheses, and
the functions `exp`, `log`, `sqrt`, `abs`. The standard error uses
the delta method with a central finite-difference gradient over
all parameters (the same device as `econ.micro.margins`), matching
the usual `nlcom` linearization.

Outputs: as `lincom`.

## `likelihood_ratio_test`

Nested comparison dropping the `terms` columns. The statistic is
`2 (ll_full - ll_restricted)` for the likelihood models and
`n log(RSS_restricted / RSS_full)` for OLS, referred to a
chi-squared distribution on `q` degrees of freedom (the number of
dropped columns).

Outputs: `lr_test` (statistic, df, p-value) and `summary` (`n`,
`loglik_full`, `loglik_restricted`, `df`).

## `information_criteria`

With `k` the number of mean parameters (the Gaussian error
variance of the OLS log-likelihood is treated as a nuisance
parameter, exactly as in `statsmodels`, whose AIC is
`-2 ll + 2k` and BIC `-2 ll + k log n`):

```text
AIC  = -2 ll + 2k
BIC  = -2 ll + k log n
AICc = AIC + 2k(k+1) / (n - k - 1)     (when n > k + 1)
```

Outputs: `coefficients` and `summary` (`n`, `parameters`,
`loglik`, `aic`, `bic`, `aicc`).

## Anchors

The `econ.micro` anchor data (n=400, predictors `a`, `b`, binary
`d`), values from `statsmodels`:

- OLS on `cnt`: beta `(0.68054510, 0.30121617, 0.24059517,
  0.19133748)`, ll `-521.69939172`, AIC `1051.39878345`, BIC
  `1067.36464164`.
- Wald (a = b = 0, OLS): F `37.27400804` on (2, 396); chi2 form
  `74.54801609`. Logit: chi2 `45.61668919`.
- Lincom (OLS, weights const 0.5, a 2, b -1): estimate
  `0.70210972`, SE `0.10696562`. Logit (a - d): `0.07136587`,
  SE `0.24088325`.
- Nlcom (OLS, `a^2 + b`): estimate `0.33132636`, SE `0.05134095`.
  Logit (`exp(a)`): `2.21309986`, SE `0.28648566`.
- LR (OLS drop b): `28.88636538` on 1 df. Logit drop (b, d):
  `24.80711420` on 2 df. Poisson drop a: `42.97174443` on 1 df.
- IC (logit): ll `-244.30634484`, AIC `496.61268967`, BIC
  `512.57854786`. Poisson: ll `-438.51303463`, AIC
  `885.02606927`, BIC `900.99192746`.

## Divergences

- Restrictions are limited to whole coefficients set to zero
  (`wald_test`) and dropped columns (`likelihood_ratio_test`);
  general linear restriction matrices and stored estimates from a
  previous command are out of scope.
- `nlcom` supports a small expression grammar (no conditionals,
  no power of a variable to a variable-valued exponent beyond the
  usual right-associative reading, no user functions).
- The models are refitted internally; there is no cross-command
  estimate storage.
