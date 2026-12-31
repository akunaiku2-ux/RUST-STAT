# `causal.rdd`: regression discontinuity (C-128)

Specification for the two P1 methods of `causal.rdd`. Common
slots: `response` (outcome), `running` (running variable); the
fuzzy method adds `treatment` (actual treatment taken, 0/1).
Rows are complete cases. Options: `cutoff` (float, default
`0.0`), `bandwidth` (float, default `0.0` = data-driven rule
below), `kernel` (`triangular` default, `uniform`,
`epanechnikov`).

## `sharp`

Local-linear regression discontinuity at the cutoff (Imbens &
Lemieux 2008; Hahn, Todd & van der Klaauw 2001). On each side
of the cutoff, fit a kernel-weighted linear regression of the
outcome on `[1, r - c]` using observations with `|r - c| <= h`;
the estimate is the difference of the two intercepts (right
minus left). The standard error is the heteroskedasticity
robust (HC0) sandwich standard error of the intercept
difference, computed from the per-observation influence
contributions

```text
psi_i = s_i w_i e_i (inv00 + inv01 u_i),
```

where `s_i` is +1 on the right of the cutoff and -1 on the
left, `w_i` the kernel weight, `e_i` the local-linear residual,
`u_i = r_i - c`, and `inv` the inverse of `X'WX` on that side.
The variance is `sum psi_i^2` (no degrees-of-freedom
correction).

Outputs: `effect` (jump at cutoff, SE, z, p) and `summary`
(n, observations left/right of the cutoff within the
bandwidth, bandwidth used, cutoff).

## `fuzzy`

The fuzzy (Wald-ratio) regression discontinuity (Hahn, Todd &
van der Klaauw 2001): the same local-linear jump is estimated
for the outcome (reduced form) and for the actual treatment
(first stage) with the same bandwidth and kernel, and the
local average treatment effect at the cutoff is their ratio
`tau = jump_Y / jump_T`. The standard error comes from the
delta method on the joint influence functions,

```text
psi_i(tau) = (psi_i(Y) - tau psi_i(T)) / jump_T,
```

with variance `sum psi_i(tau)^2`. The treatment column must
contain only 0 and 1.

Outputs: `effect` (LATE, SE, z, p) and `summary` (n,
observations left/right within the bandwidth, bandwidth used,
cutoff, reduced-form jump, first-stage jump).

## Default bandwidth

With `bandwidth = 0`, both methods use the Silverman rule of
thumb on the running variable,

```text
h = 0.9 min(sd, IQR / 1.349) n^(-1/5),
```

with the sample standard deviation (ddof = 1) and linearly
interpolated quartiles.

## Anchors

Synthetic cross-section (n=400, seed 4242): running variable
uniform on [-1, 1]; conditional mean `1 + 2r + 1.5r^2`, outcome
noise with heteroskedastic standard deviation `0.7 + 0.4|r|`.
Sharp outcome adds `1.5` above the cutoff. Fuzzy treatment
takes values 1 with probability 0.85 above the cutoff and 0.25
below; the fuzzy outcome adds `2T`. Direct numpy
implementations of the formulas above (cutoff 0, bandwidth
0.5, 103 observations left and 105 right within the band):

- Sharp, triangular kernel: jump `1.20911687`, SE `0.22311828`.
- Sharp, uniform kernel: jump `1.21945599`, SE `0.21015425`.
- Sharp, epanechnikov kernel: jump `1.19857046`, SE
  `0.21750759`.
- Fuzzy, triangular kernel: reduced-form jump `1.37715481`,
  first-stage jump `0.83401897`, LATE `1.65122721`, SE
  `0.26843619`.
- Default bandwidth (Silverman): `0.15575878`; sharp
  triangular jump at that bandwidth `1.28796036`, SE
  `0.41252042`.

## Divergences

- Local linear only: no local quadratic bias correction and
  no robust bias-corrected confidence intervals (Calonico,
  Cattaneo & Titiunik 2014), and no MSE-optimal bandwidth
  selector; the default is the Silverman rule of thumb.
- Standard errors are the HC0 sandwich form above, without
  nearest-neighbour variance estimation or clustering.
- The fuzzy ratio uses one common bandwidth for the outcome
  and treatment jumps.
- Sides with fewer than two positively weighted observations,
  or a singular weighted design, report an undefined estimate
  rather than failing.
