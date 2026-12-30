# `causal.sdid`: synthetic difference-in-differences (C-126)

Specification for `causal.sdid.synthetic_did` (Arkhangelsky,
Athey, Hirshberg, Imbens, Wager 2021). Slots: `response`, `unit`,
`time`, `first_treat` (0 = never treated). No covariates.

## Estimator

For each treated cohort `g` the method runs the classic
single-adoption synthetic DiD with the never-treated units as the
control pool and periods before `g` as pre-periods:

- Unit weights `omega` over never-treated units solve the
  ridge-regularised simplex problem

  ```text
  min  sum_{t<g} (sum_i omega_i Y_it - mean_tr Y_t)^2
       + zeta^2 ||omega||^2,   omega >= 0, sum omega = 1,
  ```

  with `zeta^2 = sqrt(N_tr * T_post) * sigma2`, where `sigma2` is
  the mean squared first difference of treated outcomes over
  pre-periods.

- Time weights `lambda` over pre-periods solve analogously

  ```text
  min  sum_i omega_i (sum_{t<g} lambda_t Y_it - mean_post Y_i)^2
       + zeta^2 ||lambda||^2,  lambda >= 0, sum lambda = 1,
  ```

  over the never-treated units with their unit weights.

- With `lambda_tilde` equal to `-lambda_t` on pre-periods and
  `1/T_post` on post-periods, and `u_i = sum_t lambda_tilde_t
  Y_it`, the cohort effect is
  `tau_g = mean_tr(u) - sum_co omega_i u_i`.

Only units observed at every period enter a cohort estimation; a
cohort needs at least two pre-periods. The `aggregation` option
(`simple` default, `group`) reports either one overall effect
weighted by treated observations per cohort, or one row per
cohort. Standard errors treat the weights as fixed and use the
stacked influence functions over the never-treated plus treated
units (a documented simplification of the placebo/permutation
inference of the original implementation).

## Anchors

The `causal.did` synthetic panel (48 units x 6 periods; cohorts
4, 5, 6 and 12 never-treated), values from a direct scipy (SLSQP)
implementation of the problems above:

- Cohort effects: tau(4) `1.77544397` (SE `0.22100971`), tau(5)
  `1.20572035` (SE `0.20579473`), tau(6) `1.57099617` (SE
  `0.31820813`).
- Overall (treated-observation weighted): `1.55146146`
  (SE `0.15413301`).

## Divergences

- Staggered adoption is handled cohort by cohort against the
  never-treated pool; the original estimator assumes a single
  adoption time.
- Weights are held fixed in the standard errors; placebo
  permutation and jackknife inference are not implemented.
- Only complete units over all periods enter each cohort
  estimation; covariates are not supported.
