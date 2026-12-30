# `causal.did`: difference-in-differences with staggered adoption (C-125)

Specification for the eight P1 methods of `causal.did`. All methods
read a patient panel: `response` (outcome), `unit` (panel unit id),
`time` (period), `first_treat` (first treated period of the unit;
0 = never treated), and, for the regression-based methods,
`covariates` (0 or more numeric columns). Unit and time values must
be whole numbers. Rows are complete cases over all role columns.
Treatment is absorbing: a unit is treated in period `t` when
`first_treat > 0` and `t >= first_treat`. The relative period is
`e = t - first_treat`. Cohorts are the distinct positive
`first_treat` values.

## `twfe_classic`

Two-way fixed-effects regression of the response on unit and time
effects, the treatment indicator, and the covariates, by the
within (demeaning) transformation over both effects. The ATT
coefficient carries conventional standard errors with the residual
degrees of freedom `n - U - T + 1 - rank`, where `U` and `T` are the
numbers of units and periods. Output: `effect` (estimate, SE, z,
p) and `summary` (n, units, periods, treated units).

## `event_study`

The TWFE specification with one dummy per relative period `e`
present in the data except `e = -1` (the omitted reference period),
plus covariates. Output: `coefficients` with one row per relative
period (estimate, SE, z, p), using the same degrees-of-freedom
correction as `twfe_classic`.

## `parallel_trends_pretest`

Joint Wald F test that all pre-treatment coefficients (`e <= -2`)
of the event study are zero, on `(q, df_resid)` degrees of
freedom. Output: `pretest` (statistic, numerator df, denominator
df, p) and `summary`.

## `callaway_santanna`

Group-time effects `ATT(g,t) = (Ybar_g,t - Ybar_g,g-1) -
(Ybar_C,t - Ybar_C,g-1)` for `t >= g`, computed over units observed
at both `t` and `g - 1`. The `control_group` option chooses the
never-treated (`never`, default) or the not-yet-treated at `t`
(`not_yet`) controls. Standard errors come from the stacked
influence functions of the cells (the analytic equivalent of the
multiplier bootstrap). The `aggregation` option (`dynamic`
default, `simple`, `group`, `calendar`) selects the aggregated
rows: by event time, one overall average weighted by cohort size
per post cell, one row per cohort (averaged over its post periods)
weighted by cohort size in the overall, or one row per calendar
period. Output: `group_time` (cohort, period, estimate, SE, z, p)
and `aggregate`.

## `sun_abraham`

Saturated regression with unit and time effects and a dummy per
(cohort, relative period) cell `e != -1`; the never-treated units
(or, if none, the last cohort) are the reference cohort and carry
no dummies, so each coefficient is a cohort-average causal
response `CATT(g,e)`. Dynamic effects aggregate the `CATT(g,e)`
over cohorts with shares proportional to cohort sizes. Standard
errors are the conventional regression ones (same degrees-of-
freedom correction). Output: `cohort_effects` (cohort, relative
period, estimate, SE, z, p) and `dynamic`.

## `imputation_borusyak`

The Borusyak–Jaravel–Spiess imputation estimator: fit unit and
time effects by least squares on the untreated observations only
(alternating projections), impute the untreated potential outcome
for every treated observation, and average the residuals (the
outcome minus its imputed untreated potential outcome). The
`aggregation` option (`dynamic`
default, `simple`, `group`, `calendar`) averages by event time,
overall, by cohort, or by calendar period. Standard errors are
unit-clustered second-stage standard errors treating the imputed
effects as data (a documented simplification of the efficient
Borusyak–Jaravel–Spiess variance). Output: `aggregate` and
`summary`.

## `lp_did`

Local-projection DiD (Dube, Girardi, Jordà, Taylor): for each
horizon `h = 0..max_horizon` (integer option, default 2) regress
`Y_{i,s+h+1} - Y_{i,s}` on `D_{i,s+h+1} - D_{i,s}` with a full set
of baseline-period effects, over the units observed at both ends
of the window. Output: `horizons` (horizon, estimate, SE, z, p, n)
with conventional standard errors.

## `honest_did`

Sensitivity of the event-study post coefficients to parallel-trends
violations on the Rambachan–Roth relative-magnitude scale, in the
plug-in form: with `M_pre` the largest absolute pre-treatment
coefficient (`e <= -2`) of the event study and `Mbar` the `mbar`
float option (default 1), the sensitivity interval for a post
coefficient `b_e` is `b_e +/- (Mbar * M_pre + z_0.975 * SE_e)`. The
reported breakdown value for the `horizon` option (default 0) is
the smallest `Mbar` for which the interval covers zero,
`max(0, (|b_e| - z * SE_e) / M_pre)`. This plug-in form is a
documented simplification of the sharp Rambachan–Roth conditional
confidence sets. Output: `sensitivity` (horizon, estimate, SE,
lower, upper) and `summary` (max pre-treatment coefficient, mbar,
breakdown mbar).

## Anchors

Synthetic balanced panel: 48 units (12 never-treated; cohorts
g = 4, 5, 6 with 12 each), periods 1..6, dynamic effects
(1.0, 1.6, 2.2) by horizon scaled by cohort (1.0, 0.8, 1.2), a
time-varying covariate with coefficient 0.3, unit effects, time
effects, and noise (seed 20261228). Values below were computed by
direct numpy implementations of the formulas above (the TWFE,
event-study, Sun–Abraham and LP designs as explicit dummy OLS
equivalent to the within transformation by Frisch–Waugh–Lovell):

- TWFE (with covariate): ATT `1.45433198`, SE `0.14844395`.
- Event study (with covariate): e=-2 `-0.21925349`, e=0 `1.32267425`
  (SE `0.16723074`), e=1 `1.62979211`, e=2 `2.04448305`.
- Pretest: F `0.69756556` on (4, 227), p `0.59435029`.
- Callaway–Sant'Anna (never-treated): ATT(4,4) `1.40687960`,
  ATT(6,6) `1.17742661`; dynamic e=0 `1.22877731` (SE `0.16361246`),
  e=1 `1.52092974`, e=2 `1.90137610`; simple `1.43826125`
  (SE `0.17697417`).
- Sun–Abraham: CATT(4,0) `1.40687960` (SE `0.41010919`);
  dynamic e=0 `1.22877731` (SE `0.19332733`), e=1 `1.52092974`,
  e=2 `1.90137610` (SE `0.41010919`).
- Borusyak imputation: dynamic e=0 `1.30227905` (SE `0.12317815`),
  e=1 `1.45437638`, e=2 `1.96063062`; simple `1.46270342`
  (SE `0.12647792`).
- LP-DiD: h=0 `1.15607269` (SE `0.18875980`), h=1 `1.36673284`,
  h=2 `1.36138358`.
- HonestDiD (plug-in, Mbar=1): max pre `0.28827567`; e=0 interval
  (`0.70663235`, `1.93871615`); breakdown at e=0 `3.45123821`.

## Divergences

- No covariates in `callaway_santanna`, `sun_abraham`,
  `imputation_borusyak`, or `lp_did`; no anticipation effects
  (the base period is always `g - 1`); no repeated cross-sections.
- `event_study` includes every relative period present in the
  data except -1 (no endpoint binning); relative periods with no
  observations are omitted.
- Standard errors are conventional (TWFE, event study, Sun–
  Abraham, LP-DiD), influence-function (Callaway–Sant'Anna),
  second-stage unit-clustered (Borusyak imputation), and the
  Rambachan–Roth sets are the plug-in relative-magnitude form
  described above, not the sharp conditional sets.
- Group-time cells need units observed at both `t` and `g - 1`;
  cohort-period cells without such units are omitted.
