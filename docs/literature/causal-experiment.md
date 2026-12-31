# `causal.experiment`: randomised experiments (C-129)

Specification for the P1 method of `causal.experiment`. Common
slots: `response` (outcome), `treatment` (assignment, 0/1).
Rows are complete cases. No options.

## `difference_in_means`

The difference-in-means estimator for a completely randomised
experiment (Imbens & Rubin 2015, chapters 9-11): the average
treatment effect is estimated by

```text
tau_hat = mean(Y | T = 1) - mean(Y | T = 0),
```

and its standard error by the Neyman estimator

```text
SE = sqrt(s_1^2 / n_1 + s_0^2 / n_0),
```

where `s_1^2` and `s_0^2` are the within-arm sample variances
(ddof = 1). The Neyman variance is conservative: it overstates
the true assignment-based variance by the (unobservable)
heterogeneity term, which is the standard textbook choice.
With fewer than two observations in an arm the standard error
is undefined; the point estimate is still reported. The
treatment column must contain only 0 and 1, and both arms must
be present.

Outputs: `effect` (ATE, SE, z, p) and `summary` (n, treated,
controls, mean treated, mean control).

## Anchors

Synthetic completely randomised experiment (n=200, seed 99):
baseline `Y0 = 2 + 0.5x + noise`, individual effect
`1 + 0.3x`, assignment Bernoulli(0.5) (93 treated, 107
controls). Direct numpy implementation of the formulas above
(identical point estimate from a `statsmodels` OLS of Y on
[1, T], whose HC0 standard error `0.15815136` is slightly
smaller, as theory predicts):

- Mean treated `2.87219727`, mean control `2.25450501`.
- ATE `0.61769226`, Neyman SE `0.15895714`.

## Divergences

- No covariate adjustment (that is
  `causal.experiment.lin_regression_adjusted`, P2), no
  stratification or blocking, no randomisation inference, and
  no cluster-randomised variance.
- Inference uses the normal approximation (z, p) on the
  Neyman standard error; no t reference distribution.
