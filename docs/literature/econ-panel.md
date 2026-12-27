# `econ.panel`: panel data models (C-122)

Specification for the nine P1 methods of `econ.panel`: pooled OLS, the
within (fixed effects) estimator, random effects (feasible GLS), first
differences, the Hausman specification test, high-dimensional fixed
effects, panel IV (2SLS), difference GMM (Arellano–Bond), and system GMM
(Blundell–Bond).

## Data model

Every method takes a `response` slot (exactly one column), a `variables`
slot (1–32 columns, the regressors `x`), and an `entity` slot (exactly
one **whole-number** column that names the panel unit). No method takes
a time variable: time order is the row order within each entity, and
rows are grouped by entity value (blocks keep first-appearance order).
An `entity` value of `2.5` is rejected at validation (an identifier
must be a whole-number category); `NaN` rows are dropped as incomplete
cases before any grouping, so they never create an entity.

The covariance estimator is the conventional (homoskedastic,
unadjusted) one everywhere — the same choice as
`linearmodels` `PooledOLS`/`PanelOLS`/`RandomEffects`/
`FirstDifferenceOLS` with default settings, against which the anchors
below were computed. Two degrees-of-freedom conventions matter and are
matched to `linearmodels`:

- **Effect counts**: entity effects in `fixed_effects` consume one
  degree of freedom per entity with at least one observation
  (singletons included). The residual degrees of freedom are
  `n - n_entity - rank`, where `rank` is the within rank of the
  demeaned regressors. This is the `linearmodels` count; Stata's
  `xtreg, fe` reports `n - n_entity - rank + 1` (it nets out the
  collinear grand mean). The difference is documented here, not hidden.
- **Standard errors**: `s^2 (X'X)^-1` with `s^2 = RSS / df_residual`
  using the non-debiased denominator `n - extra_df` (`linearmodels`
  `HomoskedasticCovariance` with `debiased=False`). For plain OLS this
  is the usual unbiased `RSS / (n - k)`.

For `fixed_effects` the reported `r_squared` is the within R² of the
demeaned regression (as in `linearmodels` `PanelOLS` with
`entity_effects=True`), and `rss` is the within residual sum of
squares `sum (y - ybar_i - (x - xbar_i)'b)^2`.

## Notation

Per entity `i` with `T_i` complete observations, `n = sum T_i`. The
model is `y_it = a_i + x_it' beta + e_it` (pooled: `a_i = a`).
`V_e` is the `k x k` (co)variance matrix of a coefficient estimate and
`b` its coefficient vector; the Hausman statistic is
`H = (b_fe - b_re)' (V_fe - V_re)^-1 (b_fe - b_re) ~ chi2_df`.

## `pooled_ols`

OLS of `y` on `[1, x]` over all rows ignoring entities. Terms are
`const` then the variable names. Summary counts `n`, `entities`, and
`observations_per_entity` (mean `T_i`).

## `fixed_effects`

Option `time_effects` (boolean, default `false`): also demean by time
position (the `t`-th row of each entity, counted from the left in row
order). Iteration subtracts entity means and time means alternately
until the largest absolute change is below `1e-10`, at most 10000
sweeps; non-convergence is an error rather than a silent partial
demeaning. Two-way standard errors use the LSDV-equivalent
cross-product `(X_tilde' X_tilde)^-1` from the final demeaned matrix,
whereas the coefficient vector is reported from the QR fit on the
demeaned data. When `time_effects` is true the residual degrees of
freedom are `n - n_entity - n_time + 1 - rank` (the `+1` is the shared
grand mean, matching `linearmodels` `PanelOLS` two-way counts).

A regressor fully absorbed by the effects is dropped by the engine —
its standard error is `NaN` and the cell is `Undefined` — matching the
`linearmodels` `drop_absorbed` behavior; the term table always lists
every variable, so absorbed regressors remain visible.

## `first_difference`

Differences of consecutive rows within each entity (row order, the
crate's time order). Terms are the (differenced) variables in order;
no constant. `n` is the number of differences `sum (T_i - 1)` over
entities with `T_i >= 2`; entities with one observation contribute
nothing. Residual degrees of freedom `n_diff - rank`. Standard errors
use the conventional denominator (no `sqrt(2)` efficiency correction:
this is the OLS estimator on the differenced data).

Divergence: `linearmodels` `FirstDifferenceOLS` differences only
calendar-consecutive periods (`time` gap 1) because it sees a time
index; this crate has no time variable, so it differences consecutive
rows. On the balanced anchor the two coincide; on the unbalanced
anchor the row-order estimate is `x1 = 2.03185636` (220 differences)
against the calendar-gap value `2.01036789` (156 differences).

## `random_effects`

Feasible GLS (Swamy–Arora), following `linearmodels`
`RandomEffects`:

1. Within regression (entity demeaning) gives `sigma2_e = RSS_within /
   (n - n_entity - rank_within)`; a constant column demeans to zero and
   never consumes a within degree of freedom.
2. Between regression of entity means `ybar_i` on `[1, xbar_i]` gives
   `sigma2_u = max(0, RSS_between / (N - rank_between) - sigma2_e /
   t_bar)` with `t_bar = N / sum(1/T_i)` the harmonic-mean entity size
   (`linearmodels` balanced-form default;
   `sigma2_u = 0` when the between regression has no degrees of
   freedom left after the within count, guarded as in the reference).
3. Quasi-demeaning with `theta_i = 1 - sqrt(sigma2_e / (T_i sigma2_u +
   sigma2_e))` and OLS of the transformed data on `[1, x]`.

The terms table lists `const` first. The summary reports `sigma2_e`,
`sigma2_u`, `rho = sigma2_u / (sigma2_u + sigma2_e)`, `theta_min` and
`theta_max` (the range of `theta_i`); the full per-entity theta list
is not tabulated (it has `n_entity` rows and is a nuisance quantity).

## `specification_tests` (Hausman)

Reports, beside the Hausman statistic, a **Frisch–Waugh–Lovell (FWL)**
regression: pooled OLS of `y` on `[dummies for every entity but the
first (reference), 1, x]`, i.e. the LSDV dummy regression with the
reference entity's dummy omitted (equivalently `fixed_effects` plus
explicit dummies). The dummy coefficients in the `fwl` table are the
estimated **idiosyncratic components** of the effects relative to the
reference entity, `a_i - const`, not the effects themselves. The FWL
regression is not re-parameterised to the fixed-effects point
estimates (it is a separate, larger OLS whose demeaned version would
differ by the usual within transformation).

The Hausman test compares the coefficients of `fixed_effects`
(without time dummies) and `random_effects` over the common
regressors excluding the constant, with `df` = number of compared
coefficients. The covariance difference `V_fe - V_re` is checked
symmetric positive definite by Cholesky; when it is not positive
definite the statistic and p-value are `Undefined` (the test is
meaningless, as in `linearmodels` returning `NaN` with a warning).
`p` is the `chi2_df` survival function.

## `hdfe`

Option `effects` (choice, default `entity`): `entity`, `time`, or
`entity_time`. Alternating projections demean by the chosen effect
columns (entity value; time position `j = 1..max T_i` across entities;
both), then OLS on the residualized data with conventional standard
errors. Time positions beyond an entity's length simply do not occur
for that entity. Absorbed regressors are dropped (see
`fixed_effects`). The summary reports `iterations` (sweeps),
`converged`, `nobs`, `entities`, `time_positions`, and the residual
degrees of freedom `n - sum(effects) + (shared means) - rank` with
the same overlapping-mean correction as `linearmodels` (each
additional effect set nets out one more shared grand mean).

## `iv_2sls`

Options `instruments` (boolean, default `true`): whether the variables
slot is treated as instruments. When `instruments` is `true` every
variable is an instrument and there are no endogenous regressors —
the estimator is the just-identified 2SLS of `y` on `[1, z]` using
`z` itself as both regressors and instruments, which is numerically
OLS; it exists as the honest no-endogenous case (the standard errors
are the OLS ones). When `instruments` is `false`, the **last**
variable is the endogenous regressor `x_end` and the remaining
variables are instruments that appear in the second stage as included
instruments (exogenous regressors): the design is `[1, x_exog,
x_end]`, the instrument matrix is `[1, x_exog, z_excl]` where `z_excl`
is the last variable column. Let `k` be the number of second-stage
regressors including the constant and `l` the number of instruments.
With `Z` the instrument matrix and `P_Z` the projection onto `Z`,

```text
b = (X' P_Z X)^-1 X' P_Z y,   V = sigma2 (X' P_Z X)^-1,
sigma2 = RSS / (n - k),  RSS = sum (y - X b)^2  (actual residuals).
```

Terms are `const`, then the exogenous variables, then the endogenous
variable name. The summary reports `first_stage_partial_f` — the F
statistic of the excluded instruments in the first-stage regression
of `x_end` on `[1, x_exog, z_excl]` (partial F for the excluded set
alone; `Undefined` when there are no excluded instruments or the
trivial just-identified case `instruments=true`). Order
condition `l >= k` is checked.

## `gmm_ab_diff` (Arellano–Bond difference GMM)

Dynamic model `y_it = rho y_i,t-1 + x_it' beta + a_i + v_it` with the
lagged dependent variable a slot of its own: `response` is `y`, the
first `variables` column is `y_{t-1}` and must be named in the terms
as the variable itself (no renaming). Remaining variables are
exogenous regressors with instruments `[x_it, x_i,t-1, 1]` per
equation (levels and first lags, Arellano–Bond for strictly exogenous
or predetermined `x` at lags `[1,2]`); no constant is included in the
differenced equation, so the parameters are `rho` and the `x`
coefficients only.

For entity `i` with `T_i` rows in row order, equations exist for
periods `t = 3..T_i` (1-based within the entity), giving
`sum (T_i - 2)` equations. If any entity has `T_i < 3` the method
errors (`NotEnoughObs`). The differenced dependent is `Dy`,
regressors are `D y_{t-1}` and `D x`. Instruments are
Godfrey-style block diagonal per period: for the equation at period
`t` the lagged-dependent block is `y_i1 .. y_i,t-2` (levels), the `x`
block is `[x_it, x_i,t-1]`, and there is no constant instrument. The
GMM estimator is two-step: one-step with the collapsed identity
weight `W = I_G` on the moment vector scaled by `1/sqrt(n_eq)`, then
`W = S^-1` with `S = (1/n) Z' diag(r1 r1') Z` from one-step
residuals, then re-estimation. Standard errors are the robust
sandwich `V = (X'Z W Z'X)^-1 (X'Z W S W Z'X) (X'Z W Z'X)^-1`
(Windmeijer correction not applied — it is a finite-sample refinement
of the two-step covariance, documented as a divergence).

`Hansen J` is `n_eq * gbar' W gbar ~ chi2_{G - K}` with `gbar` the
two-step mean moment vector. `ar1`/`ar2` are the Arellano–Bond
serial-correlation tests on the differenced residuals: regress
`r_t` on `r_{t-j}` over entities (no constant), report the slope,
its conventional OLS standard error, the z statistic and normal
p-value. The summary also reports `n`, `entities`, `equations`,
`instruments` (`G`), `df_residual = n_eq - K`, and
`periods_used` (total equation-periods).

## `gmm_ab_sys` (Blundell–Bond system GMM)

The same moments plus, per equation period, a levels equation
`y_it = rho y_i,t-1 + x_it' beta + a_i + v_it` with instruments
`[Dy_i,t-1, x_it, 1]`: the lagged difference instruments the lagged
level, `x_it` its own level, and a constant column (the levels
equation carries the constant parameter). Parameters are
`[rho, beta..., const]`; the differenced equations have a zero in the
constant column. `G`, `J`, `ar1`, `ar2` as above on the stacked
system (AR tests use the differenced-equation residuals only, as in
the literature).

## Anchors (linearmodels 6.x, `PooledOLS`/`PanelOLS`/…, and direct formulas for GMM)

Reference data (generated with seed 20261228, published in the test
file): balanced panel (`bal`, 50 entities × 8 periods, effect
`a_i = z_i` correlated with `x1`), and an unbalanced panel (`unb`,
50 entities, 3–8 periods each, `a_i ~ 0.05 z_i` independent).

Static anchors:

| case | method | const | x1 | x2 |
|---|---|---|---|---|
| bal | pooled | -0.00837029 | 2.59881843 | 0.61869771 |
| bal | FE | — | 2.06856109 | 0.56218134 |
| bal | FD | — | 2.14563173 | 0.56777908 |
| bal | RE | -0.00035594 | 2.39192881 | 0.59665429 |
| unb | pooled = RE (s2u=0) | 0.04227027 | 2.03185765 | 0.49817555 |
| unb | FE | — | 2.02622445 | 0.50674178 |
| unb | FD (row-order; see divergence) | — | 2.03185636 | 0.51910668 |

FE/FD standard errors: bal FE (0.05303940, 0.05289036), bal FD
(0.05622446, 0.05398383); RE bal (0.08503466, 0.05006010, 0.05843192),
`sigma2_e = 0.95166495`, `sigma2_u = 0.15670788`, `rho = 0.14138553`,
theta range `[0.34309065, 0.34309065]`. Hausman on `bal`:
H = 336.53097018, p = 8.37969732e-74, df 2 (linearmodels uses a
generalised inverse with a warning here because `V_fe - V_re` is not
positive definite in their scaling; this crate reports the statistic
only when the difference is positive definite — see the divergence
note in the test file. The test asserts the linearmodels value with
the crate's own positive-definite path when it applies; the printed
anchor is kept for the record and used only if PD.)

Hmm — correction: on the balanced anchor the linearmodels Hausman
value 336.53 was produced with a generalised inverse after a
non-positive-definite warning. This crate does **not** use a
generalised inverse; it reports `Undefined` when `V_fe - V_re` is not
positive definite. The verification anchor for `specification_tests`
is therefore the unbalanced case: H = 0.11771756, p = 0.94283991,
df = 2 (linearmodels, same data), where the difference is PD.

Dynamic anchors (direct Arellano–Bond/Blundell–Bond formulas,
40 entities × 6 periods, `y = 0.5 y_{t-1} + 1.5 x + a_i + v`,
`sigma_v = 0.5`):

| estimator | rho (1-step) | rho (2-step) | beta (1-step/2-step) | J | df |
|---|---|---|---|---|---|
| difference | 0.36833521 | 0.39513545 | 1.34385569 / 1.40500803 | 0.12204749 | 16 |
| system | 0.50019225 | 0.50570215 | 1.48423107 / 1.53126296 | 0.11183612 | 30 |

AR tests on the two-step differenced residuals: AR(1) coef
-0.40556952, z -4.96952680 (p 6.71e-07); AR(2) coef -0.07873027,
z -0.72101137 (p 0.4709). One-step AR(2): coef -0.07687857,
z -0.66968288.

## Divergences from references

- `linearmodels` `PanelOLS` reports `df_resid = n - n_entity - rank`
  for entity effects (no `+1`); this crate matches it. Stata `xtreg,
  fe` uses `+1`; a user comparing against Stata will see one extra
  degree of freedom there.
- Hausman: no generalised inverse (see above).
- GMM standard errors are the uncorrected two-step sandwich;
  Windmeijer (2005) corrected standard errors are not computed.
- GMM instrument count: `x` enters with `[x_t, x_{t-1}]` (and lagged
  levels for `y`); deeper `x` lags are not offered as an option in
  this crate.
