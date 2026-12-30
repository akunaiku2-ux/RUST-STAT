# `causal.matching`: propensity and doubly robust adjustment (C-127)

Specification for the three P1 methods of `causal.matching`.
Common slots: `response` (outcome), `treatment` (binary 0/1
column), `covariates` (1 or more numeric columns). Rows are
complete cases. The propensity score is a logit of treatment on
the covariates (with intercept unless the `intercept` option is
off, where supported).

## `psm`

One-to-one nearest-neighbour matching on the propensity score
with replacement: each treated unit takes the control with the
closest distance, ties broken by control order. The `distance`
option (`logit` default, `propensity`) chooses the linear
predictor or the fitted probability as the distance. The
`caliper` float option (default 0 = no caliper) drops treated
units whose closest control is farther than `caliper` sample
standard deviations of the treated distances. The ATT is the mean
matched outcome difference; its standard error is the naive
paired-difference standard error treating matches as fixed (the
Abadie–Imbens variance is not implemented).

Outputs: `effect` (ATT, SE, z, p) and `summary` (n, treated,
matched treated, controls, unique controls used).

## `aipw`

Augmented inverse-probability weighting for the ATE
(Bang–Robins): arm-specific linear outcome regressions (OLS on
the covariates, with intercept per the `intercept` option) plus
the logit propensity score give pseudo-outcomes

```text
phi_i = mu1(x_i) - mu0(x_i)
        + T_i (Y_i - mu1(x_i)) / e(x_i)
        - (1 - T_i) (Y_i - mu0(x_i)) / (1 - e(x_i)),
```text

with fitted propensities clipped to `[1e-10, 1 - 1e-10]`. The
ATE is the mean of `phi_i` and its standard error the
influence-function (sample) standard error of that mean.

Outputs: `effect` (ATE, SE, z, p) and `summary` (n, treated,
controls).

## `balance_diagnostics`

For each covariate, standardised mean differences and variance
ratios between treated and control units, before matching and
after the internal one-to-one nearest-neighbour propensity match
(controls weighted by how often they are used as a match). The
SMD uses the pooled standard deviation
`sqrt((s_t^2 + s_c^2)/2)`; weighted variances are the
frequency-weighted population variances.

Outputs: `balance` (covariate, SMD before/after, variance ratio
before/after) and `summary` (largest absolute SMD before and
after).

## Anchors

Synthetic cross-section (n=300, seed 777): covariates standard
normal; assignment logit `0.55 x1 - 0.35 x2 + 0.3 x3` (intercept
-0.2); outcome `1 + 0.5 x1 + 0.8 x2 - 0.3 x3 + T (2 + 0.3 x1) +
noise`. Values from `statsmodels` logit fits and direct numpy
implementations of the formulas above (122 treated, 178
controls):

- PSM (logit distance): ATT `2.01532212`, SE `0.17158178`, all
  122 treated matched to 67 unique controls.
- Balance: x1 SMD `0.65852966` before, `-0.06582475` after
  (variance ratios `0.89366073`, `0.77771906`); x2 `-0.35706027`,
  `-0.12060638`; x3 `0.13199391`, `0.14226504`.
- AIPW: ATE `1.97062441`, SE `0.12351341`.

## Divergences

- Matching is 1:1 nearest-neighbour with replacement only (no
  kernel, radius, optimal, exact, or bias-adjusted matching);
  the PSM standard error ignores match uncertainty and
  propensity estimation (no Abadie–Imbens correction).
- The AIPW outcome models are linear in the covariates and the
  propensity model is logit-linear; no trimming beyond the
  numerical propensity clip, and no cross-fitting.
- `balance_diagnostics` always uses the internal logit-distance
  match without a caliper.
