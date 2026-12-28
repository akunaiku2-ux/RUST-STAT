# `econ.micro`: microeconometric estimators (C-123)

Specification for the four P1 methods of `econ.micro`: marginal
effects after a fitted model, the Tobit (Type-I censored normal)
regression, the Heckman two-step selection correction, and quantile
(L1) regression.

Shared conventions mirror `econ.panel`: unweighted complete cases,
the conventional homoskedastic/OIM covariance, and terms named by
the `predictors` slot (with `(Intercept)` first when an intercept is
fitted, following the `reg` crate's term labels).

## `quantile_regression`

Option `quantile` (float, default 0.5): values at or outside the
unit interval are rejected. Estimation replicates `statsmodels`
`QuantReg.fit` (the crate's reference implementation):

1. Start from `beta = 1` (vector of ones) and weights from the
   residual sign rule below; iterate weighted least squares with
   `xstar_i = x_i / a_i`, where residuals below `1e-6` in absolute
   value are first snapped to `sign(r) * 1e-6` and
   `a_i = |r_i| q` when `r_i < 0`, else `|r_i| (1 - q)`. The loop
   stops when the largest coefficient change falls to `1e-6` or
   after 1000 iterations.
2. The minimized check loss is `V(b) = sum rho_q(y - Xb)` with
   `rho_q(u) = u (q - 1[u < 0])`.

Standard errors use the `statsmodels` robust (Greene) sandwich:
with Hall–Sheather probability bandwidth
`h_q = n^(-1/3) Phi^-1(0.975)^(2/3) (1.5 phi(z_q)^2 / (2 z_q^2 + 1))^(1/3)`,
`z_q = Phi^-1(q)`, the residual scale
`h = min(sd(y), IQR(e)/1.34) (Phi^-1(q + h_q) - Phi^-1(q - h_q))`
(`sd` population, IQR by linear-interpolation percentiles), Epanechnikov
density `f0 = (1/(n h)) sum K(e_i / h)`, `K(u) = 0.75 (1 - u^2)` for
`|u| <= 1`, weights `d_i = (q/f0)^2` for `e_i > 0` else
`((1-q)/f0)^2`, and `V = (X'X)^-1 (X' diag(d) X) (X'X)^-1`.

Outputs: `coefficients` (estimate, SE, z, p); `summary` with `n`,
`rank`, `iterations`, `objective` (the minimized check loss),
`pseudo_r2` (Koenker–Machado, against the intercept-only fit whose
residuals use the empirical q-quantile of `y`), `bandwidth` (`h`),
and `sparsity` (`1/f0`).

## `tobit`

Censored regression with lower censoring at 0 (Type I):
`y_i = max(0, x_i'b + sigma e_i)`, `e ~ N(0, 1)`. The
log-likelihood over `theta = (b, log sigma)` is

```text
ll = sum_{y>0} [ -log sigma + log phi((y - x'b)/sigma) ]
   + sum_{y=0} log Phi(-x'b / sigma),
```

maximized by Newton steps with step halving (the crate `maximise`
driver), starting from OLS on the uncensored rows (all rows when
that is degenerate) with `log sd(residuals)`. Analytic gradient and
observed information are used. Standard errors are the inverse
observed information at the optimum; for `sigma` the delta method
gives `se(sigma) = sigma * se(log sigma)`.

Outputs: `coefficients` for the intercept (when fitted) and slopes;
`summary` with `n`, `censored` count, `censored_share`, `loglik`,
`sigma`, `sigma_se`, `iterations`, and `parameters` (`k + 1`).

## `heckman_two_step`

Slots: `response` (outcome, missing when unselected), `predictors`
(outcome regressors `w`), and `selection` (selection regressors
`z`). The selection equation always carries its own intercept; the
`intercept` option governs only the outcome equation. A row is
selected exactly when its response value is present (not `NaN`):
the probit sample is every row complete on `selection`; the outcome
sample is selected rows complete on `predictors` and `selection`.

Step 1 fits probit `P(selected) = Phi(z'g)`. Step 2 regresses `y` on
`[w, lambda]` over the outcome sample with
`lambda_i = phi(z_i'g) / Phi(z_i'g)`; the `lambda` coefficient
estimates `rho * sigma_e`. Outputs: `coefficients` for the outcome
equation plus the `lambda` row; a `selection` table with the probit
coefficients and OIM standard errors; `summary` with `n_probit`,
`n_selected`, `probit_loglik`, `sigma`
(`sqrt(RSS/(n_sel - k_w - 1))`), `rho` (the raw ratio
`lambda_coef / sigma`), and probit `iterations`.

Standard errors in step 2 are the naive outcome-equation OLS
standard errors (no Heckman corrected covariance): documented
divergence, standard textbook two-step practice.

## `margins`

Option `model` (choice `ols`/`logit`/`probit`/`poisson`, default
`logit`), `at` (choice `average`/`mean`, default `average`), and
`method` (choice `dydx`/`eyex`, default `dydx`). The model is fitted
by the crate's existing engines (OLS, logit, Poisson) or the probit
Newton in this module; only numeric predictors are supported (the
`predictors` slot must be numeric). A predictor whose complete-case
values are only 0 and 1 is binary.

Effects per non-intercept predictor `j`:

- continuous, `dydx`: the analytic derivative — `beta_j` (OLS),
  `beta_j mu(1-mu)` (logit), `beta_j phi(eta)` (probit),
  `beta_j mu` (Poisson);
- binary, `dydx`: the discrete change `mu(x_j=1) - mu(x_j=0)`;
- `at=average` averages over observations; `at=mean` evaluates once
  at the column means (binary columns still contrast 1 against 0);
- `eyex` multiplies each continuous observation's derivative by
  `x_ij / mu_i` before averaging (at the mean point, analogously);
  for binary columns `eyex` scales the discrete change by
  `mean(x_j) / mean(mu)`.

Standard errors are delta-method: the gradient of the effect with
respect to **all** fitted parameters (intercept included) is taken
by central finite differences and combined with the full parameter
covariance (OIM inverse for logit/probit/Poisson, `sigma2 (X'X)^-1`
for OLS), matching `statsmodels` `get_margeff` up to finite
differencing.

Outputs: `margins` (term, effect, SE, z, p), `coefficients` (the
underlying fit, for reference), and `summary` with `n`,
`parameters`, `mean_fitted`, `at_mean` (0/1), and `eyex` (0/1).

## Anchors

Generated data (seeds 20261229 and 11, published in the test file),
reference values from `statsmodels` (Tobit by direct BFGS on the
likelihood above with a numerical Hessian):

Tobit (n=300, 32% censored at 0): beta
`(0.99104306, 1.61477355, -0.69422780)`, sigma `1.26406465`,
loglik `-391.69374100`; SEs `(0.08405068, 0.08938844, 0.08681745)`,
`se(sigma) 0.06426068`.

Heckman (n=300, 183 selected): probit gamma
`(0.44898530, 0.87618207, 0.57716921)`, probit loglik
`-141.81359881`; outcome beta `(1.99081029, 1.24068666)`, lambda
coefficient `0.50980371`, sigma `0.99290200`, rho `0.51344816`;
naive SEs `(0.17280836, 0.11957255, 0.27228800)`.

Quantile regression (n=300, heteroskedastic noise):
q=0.5 beta `(0.96232783, 1.93416914, 0.63285795)`, SE
`(0.05614463, 0.05478750, 0.06037805)`, pseudo-R2 `0.6512601142`;
q=0.25 beta `(0.42028627, 1.95388559, 0.53253842)`;
q=0.75 beta `(1.40747985, 1.91574713, 0.62828513)`.

Margins (n=400): logit beta
`(-0.22228477, 0.79439418, -0.42437746, 0.72302831)`, overall dydx
`(0.16818736, -0.08984825, 0.15307794)` (third discrete), at-mean
`(0.19731963, -0.10541115, 0.17959306)`; Poisson beta
`(-0.49528438, 0.38660971, 0.31306564, 0.21863527)`, overall dydx
`(0.29962253, 0.24262587, 0.16944234)`, at-mean
`(0.26263588, 0.21267513, 0.14852567)`. OLS margins equal the slopes.

## Divergences

- Heckman: naive (uncorrected) second-step standard errors.
- Quantile regression: the `statsmodels` IRLS estimator and its
  robust sandwich only; no bootstrap or rank-inversion inference,
  and the Epanechnikov/Hall–Sheather defaults are fixed (no kernel
  or bandwidth options).
- Margins: analytic derivatives with finite-difference gradients
  (`statsmodels` finite-differences `eyex`); numeric predictors
  only.
- Tobit: lower censoring at 0 only (no two-limit option).
