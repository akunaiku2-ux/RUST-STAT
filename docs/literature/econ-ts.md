# Econometric time series (C-119 specification)

- Status: specification completed 2026-12-23 before implementation (B.3).
- Methods, in A.8 order: `econ.ts.unitroot_adf`, `econ.ts.unitroot_pp`,
  `econ.ts.unitroot_kpss`, `econ.ts.unitroot_zivot_andrews`,
  `econ.ts.filter_hp`, `econ.ts.stl`, `econ.ts.lag_selection`,
  `econ.ts.arima`, `econ.ts.sarimax`, `econ.ts.ardl_bounds`,
  `econ.ts.coint_engle_granger`, `econ.ts.coint_johansen`,
  `econ.ts.var`, `econ.ts.svar` (all P1, part 1 of 2; part 2 is C-120).
- The engine pieces already exist: `stat-ts` (lag polynomials,
  correlogram, exact-diffuse Kalman filter; specification
  `docs/literature/time-series.md`), `stat-linalg`, `stat-model`
  (OLS, HAC sandwich), `stat-optim` (Nelder-Mead, BFGS), `stat-math`
  (normal CDF). This task wires `stat-ts`, `stat-model` and
  `stat-optim` into `stat-methods-basics` and adds the methods.

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| ADF regression, lag search, MacKinnon p-values and critical values | Dickey & Fuller (1979); Said & Dickey (1984); MacKinnon (1994, JBES 12) Table 3/4 surfaces; MacKinnon (2010, QED WP 1227) Tables 2–4 finite-sample surfaces; statsmodels `adfuller` documentation and its stationarity notebook (sunspots and macrodata unemp printed values) | sunspots ADF −2.837781, p 0.053076, lags 8, nobs 300; crits −3.452337/−2.871223/−2.571929; autolag scans all lags 0..maxlag on one fixed sample with AIC/BIC, or walks down from maxlag for the t-stat rule with limit Φ⁻¹(0.95) = 1.6448536269514722 |
| Phillips–Perron test | Phillips & Perron (1988); R tseries `pp.test` documentation (constant+trend regression, Newey–West variance, Banerjee et al. (1993) interpolation tables) — the Banerjee tables themselves could not be transcribed | adopted instead the arch implementation's convention, whose statistics are the textbook Z(α) and Z(t) formulas and whose p-values/critical values come from simulation-fitted ADF-t/ADF-z response surfaces (arch, BSD); arch printed fixture inflation diff-log(cpi), lags 12: Z(t) −7.8076512, Z(α) −108.1552688 |
| KPSS test | Kwiatkowski et al. (1992); statsmodels `kpss` documentation and notebook (sunspots printed values) | sunspots: stat 0.669866, p 0.016285, lags 7 (auto); crits c: 0.347/0.463/0.574/0.739, ct: 0.119/0.146/0.176/0.216; p by linear interpolation, boundary-clamped |
| Zivot–Andrews test | Zivot & Andrews (1992); Reagan-era secondary reproductions of ZA Tables 2–4 (asymptotic critical values, agreeing across sources); arch test fixture from R urca `za.test` (printed values) | REAL_GNP (lags 8, model A) −5.57615; GNP_DEFLATOR (t-stat search ≤ 8, model A) −4.12155 at 5 lags; STOCK_PRICES (model C) −5.60689 at 1 lag; REAL_GNP_QTR (model B) −3.02761; asymptotics A −5.34/−4.80/−4.58, B −4.93/−4.42/−4.11, C −5.57/−5.08/−4.82 |
| Hodrick–Prescott filter | Hodrick & Prescott (1997); statsmodels `hpfilter` documentation; Stata printed expected array in the installed BSD test suite | macrodata realgdp, λ=1600: first cycle/trend (39.5119148, 2670.837085), …, last (−349.0478058, 13274.45771) |
| STL decomposition | Cleveland et al. (1990); statsmodels `STL` documentation (defaults, windows, iteration counts) | seasonal 7, trend = smallest odd ≥ ceil(1.5·period/(1−1.5/seasonal)), low_pass = smallest odd > period, degrees 1/1/1, robust off; inner iterations 5 (2 robust), outer 0 (15 robust) |
| VAR, lag-order criteria | Sims (1980); statsmodels VAR documentation and Stata printed results in the installed BSD test suite (diff-log macrodata, lag 2) | llf 1962.572126661708 (statsmodels recomputes 1962.570824), AIC −27.92943967967127, BIC −27.58301611618373, HQIC −27.78918768832157, FPE 7.421287668357018e-13, det Σ̂ = 6.01498432283e-13 |
| Structural VAR (AB model) | R `vars` printed results in the installed BSD test suite (`results_svar.py`): A unit lower-triangular, B diagonal, on diff-log macrodata with VAR(3) | A21 −0.506802245, A31 −5.536056520, A32 3.04117686; B diag 0.0075756676, 0.00512051886, 0.020708948 — reproduced exactly from the df-corrected VAR(3) covariance by the Cholesky closed form |
| ARDL bounds test | Pesaran, Shin & Smith (2001); Stata printed F-statistics in the installed BSD test suite (dane data, UECM y lags 3, x orders 1/3/2) | case 1: 0.7109023, case 2: 5.116768, case 3: 6.205875, case 4: 5.430622, case 5: 6.785325 |
| Engle–Granger cointegration | Engle & Granger (1987); statsmodels `coint` documentation; Stata `egranger` critical values in the installed BSD test suite (T=200) | trend ct, 1 regressor: crits −4.406102369132/−3.82866685109/−3.532082997903; trend c, 1 regressor: −3.952321293401682/−3.367006313729/−3.065831247948 |
| Johansen cointegration | Johansen (1988, 1991); MacKinnon, Haug & Michelis (1999) critical-value tables as embedded in the installed BSD `coint_tables` module; statsmodels `coint_johansen` documentation | det_order −1/0/1 trace and max-eigenvalue statistics and 90/95/99% critical values for 1..12 variables |
| ARIMA / SARIMAX | Box, Jenkins & Reinsel (2008); Durbin & Koopman (2012) state-space form and exact diffuse likelihood (engine: `stat-ts`); R `arima` printed airline fit and statsmodels SARIMAX printed WPI fit | airline ARIMA(0,1,1)(0,1,1)\[12\]: ma1 −0.3087, sma1 −0.1074, σ² 137.5 (R, CSS-ML); exact ML: −0.308677, −0.107449, 135.42, llf −507.501484. WPI ARIMA(1,1,1) trend c: intercept 0.094303, ar1 0.874227, ma1 −0.412045, σ² 0.525684, llf −135.351314, AIC 278.702628, BIC 289.951365 |

Prototype computations (Python, with the BSD-licensed statsmodels
and arch packages used only as oracles for documented conventions
and printed expectations) verified every formula and indexing
choice below against the printed values above. They are not
evidence for the printed anchors and are not committed.

## Common conventions

- One series is read from slot `response` (exactly one numeric
  variable); several series from slot `variables` (numeric);
  exogenous regressors for `sarimax` from slot `exog` (numeric,
  optional). Slot order within `variables` is request order and is
  the order of the system.
- Observations are the dataset rows in order, within each split
  group. Rows incomplete on any needed variable are omitted; the
  remaining rows are treated as one equally spaced consecutive
  series (documented on every page). Case weights are not
  supported: a weighted dataset is a validation error.
- Every result is repeated per split group, with the split columns
  as lead columns.
- `n` below is the length of the (complete-case) series in the
  group. Time indexes run 1..n in the order described per method.
- Undefined cells (a p-value beyond its table, critical values
  outside the tabulated range) carry the method's stated reason
  and a warning issue; the statistic itself is always reported.

## MacKinnon response surfaces (shared tables)

Critical values (MacKinnon 2010): for significance level with
coefficients (β∞, β1, β2, β3), the critical value at sample size T is

    c(T) = β∞ + β1/T + β2/T² + β3/T³        (a blank β3 is 0)

Levels are 1%, 5%, 10% in that order. `tau_nc`, `tau_c`, `tau_ct`,
`tau_ctt` for N=1 (ADF and PP):

| surface | 1% | 5% | 10% |
|---|---|---|---|
| tau_nc | −2.56574, −2.2358, −3.627, · | −1.94100, −0.2686, −3.365, 31.223 | −1.61682, 0.2656, −2.714, 25.364 |
| tau_c | −3.43035, −6.5393, −16.786, −79.433 | −2.86154, −2.8903, −4.234, −40.040 | −2.56677, −1.5384, −2.809, · |
| tau_ct | −3.95877, −9.0531, −28.428, −134.155 | −3.41049, −4.3904, −9.036, −45.374 | −3.12705, −2.5856, −3.925, −22.380 |
| tau_ctt | −4.37113, −11.5882, −35.819, −334.047 | −3.83239, −5.9057, −12.490, −118.284 | −3.55326, −3.6596, −5.293, −63.559 |

For Engle–Granger the tau_c and tau_ct surfaces extend to N = 12
(N = number of variables in the cointegrating regression). The full
N=1..12 coefficient tables are transcribed in the implementation
(`tables.rs`); they are MacKinnon (2010) Tables 2 and 3, with two
documented corrections to the values circulating in libraries
(N=2, 1%: β2 = −22.527; N=7, 10%: β2 = −6.922, β3 = 67.721).

P-values (MacKinnon 1994): with τ the statistic, N the number of
I(1) variables (1..6), and the surface selected by `τ ≤ τ*`
(small-p quadratic) or `τ > τ*` (large-p cubic),

    p = Φ(γ0 + γ1·τ + γ2·τ² [+ γ3·τ³]), clamped to 0 below τ_min
        and to 1 above τ_max.

The coefficients γ, switching points τ*, and bounds τ_min/τ_max for
`n`, `c`, `ct`, `ctt` × N=1..6 are MacKinnon (1994) Tables 3–4 as
published (full precision); they are transcribed in `tables.rs`.
τ* (N=1..6): n: −1.04, −1.53, −2.68, −3.09, −3.07, −3.77;
c: −1.61, −2.62, −3.13, −3.47, −3.78, −3.93;
ct: −2.89, −3.19, −3.50, −3.65, −3.80, −4.36;
ctt: −3.21, −3.51, −3.81, −3.83, −4.12, −4.63.
τ_min: n: −19.04, −19.62, −21.21, −23.25, −21.63, −25.74;
c: −18.83, −18.86, −23.48, −28.07, −25.96, −23.27;
ct: −16.18, −21.15, −25.37, −26.63, −26.53, −26.18;
ctt: −17.17, −21.10, −24.33, −24.03, −24.33, −28.22.
τ_max: n: ∞, 1.51, 0.86, 0.88, 1.05, 1.24;
c: 2.74, 0.92, 0.55, 0.61, 0.79, 1.00;
ct: 0.70, 0.63, 0.71, 0.93, 1.19, 1.42;
ctt: 0.54, 0.79, 1.08, 1.43, 3.49, 1.92.

## `econ.ts.unitroot_adf` — Augmented Dickey–Fuller test

Regression (Said & Dickey 1984), options `regression` ∈
{`c`, `ct`, `ctt`, `n`} (default `c`), `autolag` ∈ {`aic`, `bic`,
`t-stat`, `none`} (default `aic`), `max_lag` (default 0 = automatic):

    Δy_t = det_t + α·y_{t−1} + Σ_{i=1..p} γ_i·Δy_{t−i} + e_t

det_t is (nothing) / (1) / (1, t) / (1, t, t²) for `n`/`c`/`ct`/`ctt`;
the deterministic span is what matters, so the time origin is
immaterial. The statistic is the t-ratio of α; H0: α = 0 (unit
root). Maximum lag: if `max_lag` = 0, pmax = min(ceil(12·(n/100)^{1/4}),
n/2 − ndet − 1) with integer division, error if negative. The
regression sample is fixed by pmax: rows t = pmax+2..n (1-based y
times), nobs = n − pmax − 1, for every candidate lag. `autolag`
`none` uses p = pmax; `aic`/`bic` choose the p in 0..pmax minimising
nobs·log(RSS/nobs) + 2k (resp. + log(nobs)·k), k = number of
coefficients; `t-stat` starts at pmax and drops lags while
|t| of the highest lag coefficient < Φ⁻¹(0.95) = 1.6448536269514722
(5% one-sided normal limit), keeping the first lag whose highest
coefficient clears it. A constant series is an error.

Output `test` (one row): `statistic`, `p_value` (MacKinnon 1994,
N=1, regression surface), `used_lags`, `nobs`, `ic_best` (undefined
when `autolag` is `none`), `critical_1`, `critical_5`, `critical_10`
(MacKinnon 2010, T = nobs). Output `coefficients`: one row per
regression term (`const`, `trend`, `trend2`, `level`, `lag1_diff`,
…) with estimate, standard error and t-ratio.

Anchors: sunspots 1700–2008 (statsmodels notebook): stat −2.837781,
p 0.053076, lags 8, nobs 300, crits −3.452337/−2.871223/−2.571929;
macrodata unemp: stat −2.53646, p 0.10685, lag 9, nobs 193, 1% crit
−3.4646940755442612, 5% −2.8766348847254934.

## `econ.ts.unitroot_pp` — Phillips–Perron test

Regression y_t = det_t + ρ·y_{t−1} + e_t, options `trend` ∈
{`n`, `c`, `ct`} (default `ct`), `test_type` ∈ {`tau`, `rho`}
(default `tau`), `lags` (default 0 = automatic
ceil(12·(n/100)^{1/4}) on the series length n). With nobs = n−1
regression rows, k coefficients, residual variance s² = RSS/(nobs−k),
γ0 = RSS/nobs, Newey–West long-run variance λ² (Bartlett kernel,
lags as above, divisor nobs, no demeaning), and σ_ρ the OLS standard
error of ρ̂:

    Z(t) = sqrt(γ0/λ²)·t_ρ − ½·((λ²−γ0)/λ)·(nobs·σ_ρ/s)
    Z(α) = nobs·(ρ̂−1) − ½·(nobs²·σ_ρ²/s²)·(λ²−γ0)

Both statistics are always reported; `statistic` is the chosen type.
P-values and critical values for Z(t) use the ADF-t response
surfaces and for Z(α) the ADF-z surfaces (simulation-fitted
MacKinnon-type surfaces of the arch project, transcribed in
`tables.rs`): p = Φ(poly(stat)) with the small-p polynomial at or
below the switching point τ* (for ADF-z the small-p polynomial is
evaluated at log|stat|), no clamping (bounds at ±∞); critical
values from the finite-sample surfaces c(T) at T = nobs. Surface
coefficients (ascending powers), switching points and critical-value
surfaces for regressions `n`, `c`, `ct` are in `tables.rs`.

Output `test`: `statistic`, `p_value`, `statistic_tau`,
`statistic_rho`, `lags`, `nobs`, `critical_1/5/10` (for the chosen
type). Output `coefficients` as for ADF (terms `level`, `const`,
`trend`).

Anchors (arch fixtures, inflation = diff-log macrodata cpi,
n = 202): trend `c`, lags 12: Z(t) −7.8076512, Z(α) −108.1552688;
trend `c`, automatic lags (15): Z(t) −8.1356 (printed −8.13557848);
trend `ct`, automatic: Z(t) −8.2022, Z(α) −120.3271.

## `econ.ts.unitroot_kpss` — KPSS stationarity test

Options `regression` ∈ {`c`, `ct`} (default `c`), `lags` (default
0), `legacy` (default false). Residuals e from regressing y on
(1) for `c` or (1, t), t = 1..n for `ct`. Statistic
η = Σ(∂_t)²/n² with ∂_t = Σ_{s≤t} e_s, divided by the Bartlett
long-run variance σ̂² = (1/n)\[Σe² + 2·Σ_{i=1..l}(1 − i/(l+1))·Σ_t e_t e_{t−i}\].
Lag count l: `lags` > 0 fixed; else if `legacy`,
ceil(12·(n/100)^{1/4}); else the Hobijn–Otrok–Pesaran–Shin–Smith
plug-in (Newey–West 1994): with q = int(n^{2/9}),
s0 = γ0 + Σ_{i=1..q} 2γ_i, s1 = Σ_{i=1..q} i·2γ_i (γ_i the lag-i
autocovariance with divisor n), ŝ = s1/s0,
l = int(1.1447·ŝ^{2/3}·n^{1/3}), capped at n−1; if s0 ≤ 0 or s1 ≤ 0
then l = 0. H0: stationarity around the regression.

P-value: linear interpolation of (statistic → p) on the KPSS Table 1
points (10%: 0.347 `c` / 0.119 `ct`; 5%: 0.463/0.146; 2.5%:
0.574/0.176; 1%: 0.739/0.216). Outside the table the boundary p
(0.10 or 0.01) is returned with a warning issue.

Output `test`: `statistic`, `p_value`, `lags`, `nobs`,
`critical_10`, `critical_5`, `critical_2_5`, `critical_1`.

Anchors: sunspots `c` auto: 0.669866, p 0.016285, lags 7; `c`
legacy: 0.446646, p 0.057049, lags 16; macrodata unemp `c` auto:
0.231990, p 0.10 (boundary, warning), lags 9.

## `econ.ts.unitroot_zivot_andrews` — Zivot–Andrews break test

Options `model` ∈ {`a`, `b`, `c`} (default `a`), `method` ∈
{`fixed`, `t-stat`, `aic`, `bic`} (default `t-stat`), `lags`
(default 1; used when `method` is `fixed`), `max_lags` (default 0 =
automatic as in ADF with the `ct` regression), `trim` (default
0.15, 0 ≤ trim < 0.5). When `method` is not `fixed`, the lag count
is chosen first by running the ADF lag search of
`econ.ts.unitroot_adf` with `ct` deterministics and maximum lag
`max_lags` (automatic as above when 0), then held fixed while the
break is searched.

For each candidate break bp = int(n·trim)+1 .. n−int(n·trim), with
τ the 1-based time of y_{t−1} in regression row for Δy_t, the
regressions (Zivot & Andrews 1992, arch/urca convention) are

- model `a`: Δy_t = μ + θ·DU + β·t + α·y_{t−1} + Σ_{i=1..p} γ_i Δy_{t−i} + e,
  DU = 1{τ ≥ bp};
- model `b`: Δy_t = μ + β·t + θ·DT + α·y_{t−1} + …, DT = max(0, τ−bp+1);
- model `c`: both dummies, DT = (τ−bp+2) if τ ≥ bp else 0.

The statistic is the minimum over bp of the t-ratio of α (the
regression sample starts after p lags, as in ADF). P-values by
linear interpolation of (statistic → percent) on the simulated
quantile tables of the arch project (100,000 replications;
percentiles 0.001%..99.9%), inverted for critical values at 1/5/10%;
outside the table the boundary percent is clamped. Asymptotic
critical values (for reference in tests): A −5.34/−4.80/−4.58,
B −4.93/−4.42/−4.11, C −5.57/−5.08/−4.82. The tables are transcribed
in `tables.rs`.

Output `test`: `statistic`, `p_value`, `used_lags`, `nobs`,
`break_index` (the minimizing bp), `critical_1/5/10`.

Anchors (arch/urca, trim 0.15): REAL_GNP model `a` lags 8:
−5.57615, p 0.00312; GNP_DEFLATOR model `a`, t-stat ≤ 8: −4.12155,
p 0.28024, lags 5; STOCK_PRICES model `c`, t-stat ≤ 8: −5.60689,
p 0.00894, lags 1; REAL_GNP_QTR model `b`, t-stat ≤ 12: −3.02761,
p 0.63993, lags 12.

## `econ.ts.filter_hp` — Hodrick–Prescott filter

Option `lambda` (default 1600, ≥ 0). Trend τ solves
(I + λ·K′K)τ = y with K the (n−2)×n second-difference matrix,
computed by dense Cholesky (n ≤ 4096; larger n is an error asking
for a shorter series). λ = 0 returns trend = y, cycle = 0.

Output `components`: `index` (1..n), `observed`, `trend`, `cycle`.

Anchor: macrodata realgdp λ=1600 (Stata): first rows cycle/trend
(39.5119148, 2670.837085), (80.0885325, 2698.712468),
(48.8754551, 2726.612545), (30.5919326, 2754.612067),
(64.8826673, 2782.816332), (23.0402420, 2811.349758); last rows
(−349.0478058, 13274.45771), (−397.5570729, 13299.06107),
(−333.1152428, 13323.45428); tolerance 2e-3 (Stata's solve).

## `econ.ts.stl` — Seasonal-trend decomposition by LOESS

Cleveland et al. (1990) as implemented by statsmodels (BSD),
which is the reference behaviour: options `period` (required,
≥ 2; default 0 = unset, a validation error), `seasonal` (odd ≥ 3,
default 7), `trend` (odd ≥ 3 and > period, default 0 = smallest odd
≥ ceil(1.5·period/(1 − 1.5/seasonal))), `low_pass` (odd ≥ 3 and >
period, default 0 = smallest odd > period), `seasonal_deg`,
`trend_deg`, `low_pass_deg` ∈ {0, 1} (default 1; degree ≥ 1 is the
local-linear equivalent kernel of Cleveland's loess step),
`robust` (default false), `inner_iter` (default 0 = 5, or 2 when
robust), `outer_iter` (default 0 = 0, or 15 when robust). Jumps are
always 1 (every point fitted; the documented options of other
implementations are not exposed).

Algorithm: trend and seasonal start at 0; repeat `outer_iter + 1`
passes of `inner_iter` inner iterations (robust weights are used
from the second pass on, and are recomputed between passes from
|residuals| by the bisquare rule with cmad = 6·median|resid|
(weights 1 below 0.001·cmad, 0 above 0.999·cmad, (1−(u/cmad)²)²
between; all ones when cmad = 0). Each inner iteration:
detrended = y − trend; seasonal smooth C by loess (window
`seasonal`, degree `seasonal_deg`, robust weights when active)
within each of the `period` subseries, extended by one loess step
at each end of every subseries; low-pass f = MA3(MA_period(
MA_period(C))) (plain running means); L = loess(f, `low_pass`,
`low_pass_deg`, no robust weights); seasonal = C − L;
trend = loess(y − seasonal, `trend`, `trend_deg`, robust weights
when active). The loess step at position xs (1-based within the
array being smoothed) uses the sliding window of the reference
implementation: window length `len` (whole array when len ≥ n, with
h extended by (len−n)/2), otherwise the window starts at
[1, len] and slides right once xs passes (len+2)/2; bandwidth
h = max(xs − left, right − xs); tricube (1−(r/h)³)³ for
r ≤ 0.999h (weight 1 for r ≤ 0.001h), times robust weight when
active, normalised; for degree 1 the equivalent-kernel adjustment
w_j ← w_j·(1 + b·(j−a)) with a = Σw_j·j, b = (xs−a)/Σw_j(j−a)² when
sqrt(Σw_j(j−a)²) > 0.001·(n−1) (j 1-based); fitted value Σw_j·y_j,
falling back to y_xs when the weight sum is 0.

Output `components`: `index`, `observed`, `seasonal`, `trend`,
`resid` (observed = seasonal + trend + resid exactly).

Anchors: deterministic fixture y_t = 10 + 0.3t + 5·sin(2πt/12) +
ε_t, ε from RandomState(42) normal, t = 0..47, period 12, defaults:
resid[:4] = (−0.164147, 0.056077, 0.120829, 0.119899),
seasonal[:3] = (−0.048069, 1.970953, 4.185845), trend[:4] =
(10.460572, 10.703838, 10.947297, 11.191103); robust resid[:4] =
(−0.012105, 0.011215, 0.016395, 0.019587) (statsmodels 0.15.0
values, six decimals).

## `econ.ts.lag_selection` and `econ.ts.var` — VAR and lag order

VAR(p): y_t = c + Σ_{i=1..p} A_i·y_{t−i} (+ trend terms) + u_t,
estimated equation by equation by OLS (identical regressors).
Options: `trend` ∈ {`c`, `ct`, `t`, `ctt`, `n`} (default `c`;
columns (1), (1,t), (t), (1,t,t²), () with t = 1.. over the
regression sample), `lags` (default 0), `max_lag` (default 0).
For `lag_selection`, `lags` is absent; every order 0..pmax is fitted
on the common sample (nobs = n − pmax; the reference `select_order`
behaviour),
with pmax = `max_lag` or, when 0, round(12·(n/100)^{1/4}) capped at
the largest estimable order. With Σ̂ = RSS/T (divisor T = nobs),
k variables, m regressors per equation, free = k·m:

    llf  = −T/2 · (k·log(2π) + logdet Σ̂ + k)
    aic  = logdet Σ̂ + 2·free/T
    bic  = logdet Σ̂ + log(T)·free/T
    hqic = logdet Σ̂ + 2·log(log T)·free/T
    fpe  = ((T + m)/(T − m))^k · det Σ̂      (∞ when T ≤ m)

`lag_selection` output `criteria`: `lags`, `nobs`, `aic`, `bic`,
`hqic`, `fpe` per order; `selected`: `criterion`, `lags` (the
minimising order per criterion).

`var` output: `coefficients` (one row per equation and term:
`equation`, `term` (`const`, `trend`, `trend2`, `lag1_<var>`, …),
`estimate`, `std_error` from Σ_u = RSS/(T−m) ⊗ (X′X)⁻¹),
`sigma` (row, column, value of Σ̂), and `fit` (`lags`, `nobs`,
`log_likelihood`, `aic`, `bic`, `hqic`, `fpe`). When `lags` = 0 the
order is selected by BIC over 0..pmax as above.

Anchors (diff-log macrodata realgdp/realcons/realinv, trend `c`,
lag 2, Stata via statsmodels): llf 1962.572126661708 (recomputed
1962.5708240443246; tolerance 2e-3), AIC −27.92943967967127, BIC
−27.58301611618373, HQIC −27.78918768832157, FPE 7.421287668357018e-13,
det Σ̂ 6.01498432283e-13, nobs 200. Selected orders on the same data
(max_lag 12): AIC 3, BIC 1, HQIC 1, FPE 3.

## `econ.ts.svar` — Structural VAR, AB model

Reduced form is the VAR above (options `lags` (0 = BIC-selected),
`trend`, `max_lag` as in `var`); structural form A·y_t = … + B·ε_t
with diagonal unit-variance ε. Identification options:
`identification` ∈ {`cholesky`, `ab`} (default `cholesky`).

- `cholesky`: A unit lower-triangular, B diagonal, closed form from
  the df-corrected Σ_u = RSS/(T−m): with L the Cholesky factor of
  Σ_u, B = diag(L_ii), A = diag(L_ii)·L⁻¹ (so A·Σ_u·A′ = B·B′).
- `ab`: options `a_spec`, `b_spec` (text, default empty): each a
  comma-separated row-major list of k² tokens — a number fixes the
  entry, `E` is a free entry unique to its position, `E1`, `E2`, …
  share one parameter. The concentrated log-likelihood (up to a
  constant) −logdet(B⁻¹A·Σ_u·A′B⁻¹) is maximised over the free
  entries by Nelder–Mead from the Cholesky values. Fewer free
  entries than k(k+1)/2 is a validation error (under-identified);
  more is over-identified and allowed.

Output `matrices`: `matrix` (`A` or `B`), `row`, `column`, `value`.
Output `fit`: `lags`, `nobs`, `log_likelihood` =
−T/2·(k·log(2π) + logdet Σ_u + tr(Σ_u⁻¹·RSS)/T) evaluated at the
structural fit's implied Σ (for the exactly identified cases this
equals the reduced-form value with Σ_u).

Anchor (diff-log macrodata, VAR(3) trend `c`, cholesky): A =
[[1,0,0],[−0.506802245,1,0],[−5.536056520,3.04117686,1]], B diag
(0.0075756676, 0.00512051886, 0.020708948) (R `vars`, printed).

## `econ.ts.arima` and `econ.ts.sarimax` — ARIMA by exact ML

Model: with w_t = Δ^d·Δ_s^D·ỹ_t the differenced series,

    A(L)·w_t = B(L)·ε_t + β_tr′·X^tr_t,   ε_t ~ N(0, σ²)

where A(L) = φ(L)·Φ(L^s), B(L) = θ(L)·Θ(L^s) are the (multiplicative)
AR and MA polynomials, φ(L) = 1 − φ_1L − … − φ_pL^p,
θ(L) = 1 + θ_1L + … + θ_qL^q, similarly Φ, Θ. Deterministic trend
terms X^tr (options `trend` ∈ {`c`, `ct`, `t`, `ctt`, `n`}, values
(1), (1,t), (t), (1,t,t²), () at t = 1..n) enter the differenced
equation directly (the default is `c` for both methods).
`sarimax` additionally takes `exog` regressors as level regressors:
ỹ_t = y_t − X_t·β_ex (they are differenced once inside w). Orders
are options `p`, `d`, `q`, `seasonal_p`, `seasonal_d`, `seasonal_q`,
`seasonal_period` (all default 0; `seasonal_period` = 0 or 1 disables
the seasonal part, otherwise s ≥ 2).

Estimation: exact Gaussian likelihood of the state-space form by
the engine's exact diffuse Kalman filter (`stat-ts`), maximised
over (φ, θ, Φ, Θ, β_tr, β_ex, log σ²) by Nelder–Mead with a BFGS
polish (finite-difference gradient) and a final Nelder–Mead
restart; parameter values whose expanded AR or MA polynomial has a
root on or inside the unit circle are penalised (stationarity and
invertibility enforced). Start: AR/MA coefficients 0; β from the OLS
regression of w_t on (X^tr_t, Δ^dΔ_s^D X_t) over the differenced
sample; log σ² from that regression's residual variance.
Standard errors from the numerical Hessian of −loglik at the
optimum (σ² standard error by the delta rule from log σ²).

State-space form (per observation t): states are the ARMA block
[u_t, u_{t−1}, …, u_{t−r+1}, ε_t, …, ε_{t−Q*+1}] (r = max(P*,1),
P*/Q* the degrees of the expanded A/B), the d accumulator states
ξ_1..ξ_d with Δξ_i = ξ_{i+1}, Δξ_d = u, and D seasonal registers of
s slots each cascading z_j(t) = z_{j−1}(t) + z_j(t−s) from
z_0 = ξ_1 (or u when d = 0) to ỹ_t = z_D(t); observation
y_t = X_t·β_ex + ỹ_t (Z picks z_D; intercept X_t·β_ex). Transitions:
u_{t+1} = Σφ_i·u_{t+1−i} + Σθ_j·ε_{t+1−j} + ε_{t+1} + β_tr′X^tr_{t+1}
(the trend value enters the state intercept of the u row and of
every ξ row, at the advanced time); ξ_{i,t+1} = Σ_{j≥i}ξ_{j,t} +
u_{t+1}; register heads shift in z_j(t). State innovation
covariance σ²·rr′ with r = 1 at the u row, the first ε slot, and
every ξ row. Initialisation: ARMA block stationary (the marked
block does not depend on the diffuse states), ξ and register states
diffuse. The reported log-likelihood is the exact diffuse
log-likelihood over all n observations.

Output `coefficients`: `term` (`ar1`…, `ma1`…, `sar1`…, `sma1`…,
trend terms `const`/`trend`/`trend2`, exog variable names,
`sigma2`), `estimate`, `std_error`, `z`, `p_value` (normal).
Output `fit`: `log_likelihood`, `aic` = −2·llf + 2k,
`bic` = −2·llf + log(n_eff)·k, `hqic` = −2·llf + 2·log(log n_eff)·k
with k counting σ² and n_eff = n − (diffuse observations used for
the start, from the filter), `sigma2`, `nobs`, `n_params`.

Anchors: WPI (124 obs, statsmodels printed) ARIMA(1,1,1) trend `c`:
const 0.094303 (printed as mean 0.74982449 = const/(1−ar1)),
ar1 0.874227, ma1 −0.412045, σ² 0.525684, llf −135.351314,
AIC 278.702628, BIC 289.951365; standard errors (OIM) const-as-mean
0.292074, ar1 0.063778, ma1 0.122085 (tolerance 2%). Airline
ARIMA(0,1,1)(0,1,1)\[12\], trend `n`: ma1 −0.308677, sma1 −0.107449,
σ² 135.42, llf −507.501484, AIC 1021.003, BIC 1029.629 (exact-ML
printed values; R prints −0.3087/−0.1074/137.5/−507.5 by CSS-ML).
Stata realgdp AR(12) on diff-log levels (268 obs, trend `n`) is a
second ARIMA anchor: parameters (0.40725515, 0.18782621, −0.01514009,
−0.01027267, −0.03642297, 0.11576416, 0.02573029, −0.00766572,
0.13506498, 0.08649569, 0.06942822, −0.10685783), σ² 0.00007999607 —
verified instead by the filter log-likelihood at those parameters
(tolerance 1e-3 relative) to avoid re-estimation drift.

## `econ.ts.coint_engle_granger` — Engle–Granger two-step test

Options `trend` ∈ {`c`, `ct`, `ctt`, `n`} (default `c`), `autolag`
(default `aic`), `max_lag` (default 0 = automatic as in ADF).
Stage 1: OLS of `response` on [`variables`, deterministic terms].
Stage 2: ADF (no deterministics) on the residuals with the options
above. Statistic is the ADF t-ratio on the residual level; H0: no
cointegration. P-value: MacKinnon 1994 surface with trend surface
and N = 1 + number of regressors (undefined when N > 6, with a
note). Critical values: MacKinnon 2010 surface at the same N and
T = n − 1 (the reference convention matching Stata `egranger`);
undefined for trend `n` (no surfaces), with a note. A stage-1
R² ≥ 1 − 100·sqrt(machine epsilon) (almost perfect collinearity)
returns an undefined statistic with a warning instead of the
reference implementation's −∞.

Output `test`: `statistic`, `p_value`, `used_lags`, `nobs`
(residual ADF sample), `critical_1/5/10`. Output `coefficients`:
stage-1 terms (variable names, then `const`/`trend`/`trend2`) with
estimate and standard error.

Anchors: Stata `egranger` critical values at T=200 — trend `ct`,
1 regressor: −4.406102369132/−3.82866685109/−3.532082997903;
trend `c`, 1 regressor: −3.952321293401682/−3.367006313729/
−3.065831247948; trend `c`, 2 regressors: −4.367111915942/
−3.783961136005/−3.483501524709 (MacKinnon surfaces agree within
5e-4; tests use tolerance 1e-3 against these). Statistics on
macrodata (realcons on realgdp, trend `c`, autolag `aic`):
−1.830171, p 0.614955, crits −3.951479/−3.366545/−3.065513.

## `econ.ts.coint_johansen` — Johansen trace and max-eigenvalue tests

Options `det_order` ∈ {−1, 0, 1} (default 0), `k_ar_diff` (default
1, ≥ 0). Algorithm (reference implementation, statsmodels BSD —
the det_order = 1 variant detrends the levels first, which is the
behaviour the anchors pin): let f = det_order when det_order = −1
else 0. Detrend each level series by OLS on [1] (order 0) or
[1, t] (order 1), t = 1..n (the span is what matters), unless
det_order = −1. Diff dx; lagged differences z (k_ar_diff lags,
rows aligned with dx[k_ar_diff:]); detrend dx-slice, z, and the
level slice y_{t−1} by order f (demean when f = 0, identity when
f = −1). R0 = residuals of Δy on z; R1 = residuals of lagged levels
on z. Eigenvalues λ_1 ≥ … ≥ λ_k of S11⁻¹·S10·S00⁻¹·S01 (S the
cross-products divided by T, the common row count), clipped to
[0, 1). trace(r) = −T·Σ_{i>r} log(1−λ_i), maxeig(r) =
−T·log(1−λ_{r+1}), r = 0..k−1. Critical values: MacKinnon–Haug–Michelis
(1999) tables for n = k−r variables (1..12) and the chosen
det_order at 90/95/99% (transcribed in `tables.rs`); undefined when
k > 12, with a note.

Output `test`: one row per r: `rank`, `eigenvalue`, `trace`,
`trace_crit_90`, `trace_crit_95`, `trace_crit_99`, `max_eig`,
`max_eig_crit_90/95/99`.

Anchors: log macrodata levels (realgdp/realcons/realinv),
k_ar_diff 1 — det −1: trace (110.033, 12.304, 0.055), maxeig
(97.728, 12.250, 0.055); det 0: trace (28.868, 11.444, 2.591),
maxeig (17.425, 8.853, 2.591); det 1: trace (26.991, 9.229, 2.557),
maxeig (17.762, 6.672, 2.557) (statsmodels printed to 3 decimals).

## `econ.ts.ardl_bounds` — ARDL bounds test for cointegration

UECM regression (Pesaran et al. 2001):

    Δy_t = det_t + ρ·y_{t−1} + Σ_i θ_i·x_{i,t−1}
           + Σ_{j=1..p−1} φ_j·Δy_{t−j} + Σ_i Σ_{j=0..q_i} γ_ij·Δx_{i,t−j} + e_t

Options: `case` ∈ 1..5 (default 3), `y_lags` (p, default 0),
`x_lags` (text, default empty). Sample starts after
max(p, max_i (q_i+1)) lags (common sample also used for selection).
Cases: 1 — no deterministics, F tests ρ = θ = 0; 2 — const in the
UECM, F tests ρ = θ = const = 0; 3 — const, F tests ρ = θ = 0;
4 — const + trend, F tests ρ = θ = trend = 0; 5 — const + trend,
F tests ρ = θ = 0. F is the usual OLS F from the restricted
regression (deterministics included per case) with q = number of
restrictions and residual df from the unrestricted fit. The
`conclusion` text compares F with the case bounds: above the upper
bound at the chosen level ("cointegration" — reported at 5% from
the 95% bounds), below the lower bound ("no cointegration"),
between ("inconclusive"). Critical values: Pesaran–Shin–Smith
asymptotic tables as recomputed by the reference implementation
(32,000,000 simulations; BSD `pss_critical_values`) for at most 10
components (regressors ≤ 9) at 90/95/99/99.9%, lower (all I(0)) and
upper (all I(1)) bounds, transcribed in `tables.rs`; undefined for
more regressors with a note. Approximate p-value bounds
(Kripfganz & Schneider 2020 style response surfaces, same source):
with x = log F, p = 1 − Φ(poly(x)) using the cubic (large-p) surface
below the switching point stat* and the quadratic (small-p) surface
at or above it, evaluated on the I(0) surface (`p_lower`) and the
I(1) surface (`p_upper`); p = 1 when F ≤ 0.

Lag selection when defaults are used: if `x_lags` is empty, (p, q)
uniform over p ∈ 1..4, q ∈ 0..4 is chosen by AIC on the common
selection sample (hold-back = the largest start the grid needs,
max(p, q+1) over the grid); if `x_lags` is given
(a whole number uniform, or a comma list of per-variable orders
q_i ≥ 0) and `y_lags` = 0, p ∈ 1..4 is chosen by AIC with those
x orders. The regressor enters in levels and in differences of
lags 0..q_i — note the reference UECM requires q_i ≥ 1 in its
parameterisation (its q counts the level term); ours counts
differenced lags starting at 0, so q_i here corresponds to
q_i^ref − 1.

Output `test`: `f_statistic`, `p_lower`, `p_upper`, `nobs`,
`df_model` (restrictions), `df_resid`, `conclusion`. Output
`bounds`: `level`, `lower`, `upper` per significance level
(90, 95, 99, 99.9). Output `coefficients`:
UECM terms (`const`, `trend`, `level_response`, `level_<var>`,
`diff_response_lag1`…, `diff_<var>_lag0`…) with estimate and
standard error. The estimation itself (order p, q_i) is reported in
`test` (`y_lags`, `x_lags` as text).

Anchors (dane data — Pesaran's Danish adjustment example, 55 obs;
UECM p = 3, x orders (levels-inclusive) 1/3/2, i.e. our q =
(0,2,1); Stata via statsmodels): F case 1: 0.7109023, case 2:
5.116768, case 3: 6.205875, case 4: 5.430622, case 5: 6.785325.
Critical values case 3, k = 3: 90% (2.46, 3.52), 95% (2.88, 4.01),
99% (3.78, 5.05), 99.9% (4.99, 6.40).

Note on the ref q convention: statsmodels' UECM order q^ref_i
counts the level term, so q^ref_i = q_i + 1 in this specification;
the Stata example above uses q^ref = (1, 3, 2) = our q = (0, 2, 1).

## `econ.ts.vecm` — Vector error-correction model (C-120)

    Δy_t = Π·y_{t-1} + Σ_{i=1..k_ar_diff} Γ_i·Δy_{t-i} + det terms + ε_t,
    Π = α·β'

with β the (k × r) cointegrating matrix (augmented by any deterministic
terms inside the relation). Options: `rank` r (default 1, 0 ≤ r ≤ k),
`k_ar_diff` (default 1), `deterministic` ∈ {`n`, `co`, `ci`, `lo`, `li`,
`colo`, `cili`} (default `co`) with the reference placements (const/trend
outside `co`/`lo`, inside `ci`/`li`; `colo` = const outside + trend
outside, `cili` = const inside + trend inside). Estimation is the
reference ML reduced-rank regression on the sample after the presample
(p = k_ar_diff + 1 levels, T = n − p): residualise Δy and the augmented
lagged levels on Δx (lagged differences plus outside deterministics),
form S00, S01, S11, take the r largest generalized eigenvalues and
eigenvectors v, set β̃ = S11^{-1/2}v (top r×r block then normalised to
the identity), α = S01 β̃ (β̃'S11β̃)^{-1}, Γ and the outside-deterministic
coefficients from the regression of Δy − αβ̃'y_{t-1} on Δx, and
Σ_u = RSS/T. Trend timing inside the relation is j + p and outside
j + p + 1 at estimation index j = 0..T−1 (the reference convention).
Outputs: `alpha` (row = equation variable, column = cointegration
index 1..r, value), `beta` (row = variable or inside-deterministic term
(`const`/`trend`), column, value), `gamma` (equation, term
(`lag{i}_{var}`, `const`, `trend`), estimate), `fit` (`rank`,
`k_ar_diff`, `nobs`, `log_likelihood` with
llf = −T/2·(k·log 2π + logdet Σ_u + k)). Rank 0 reduces to a VAR in
differences (α and β tables empty).

Anchor (log macrodata levels realgdp/realcons/realinv, r = 1,
k_ar_diff = 1, deterministic `co`): α = (−0.0005697308, 0.0001281545,
−0.0071397585), β = (1, −20.0969063879, 15.6607698598), Γ row 1 =
(−0.3145163602, 0.741242671, 0.0609022066), outside const =
(−0.0270795592, 0.0131823264, −0.4000221732), llf = 1972.6571071290368,
T = 201.

## `econ.ts.granger` — Granger causality tests (C-120)

Generalisation of the reference bivariate tests: `response` is the
target series y, `variables` (≥ 1) are the candidate causes X. For each
lag order p = 1..`max_lag` (default 4), on the common sample of that
order, the unrestricted regression of y_t on the deterministics
(`trend`, default `c`) and p lags of (y, X) is compared with the
restricted regression without the X lags (df_num = p·|X|). Statistics:
the SSR F statistic, the SSR chi-square T·(RSS_r − RSS_u)/RSS_u, and
the Gaussian likelihood-ratio statistic −2(llf_r − llf_u), each with
its F or chi-square p-value (the reference's fourth, parameter-based F
test is numerically identical to the SSR F). A perfect unrestricted fit
(zero RSS) is an error, as in the reference. Output `test`: `lags`,
`f_statistic`, `f_p_value`, `chi2_statistic`, `chi2_p_value`,
`lr_statistic`, `lr_p_value`, `nobs`, `df_resid` per order.

Anchor (Δlog realgdp ← Δlog realcons, trend `c`): lag 1: F = 28.9969709,
χ² = 29.4363189, LR = 27.4705981 (df_resid 198); lag 4: F = 11.0070212,
χ² = 46.12466026, LR = 41.4635694 (df_resid 189).

## `econ.ts.garch`, `econ.ts.egarch`, `econ.ts.gjr_garch` (C-120)

Gaussian conditional-variance models on the residuals
ε_t = y_t − μ (μ estimated under `mean = constant`, the default, and
zero under `mean = zero`), estimated by maximum likelihood over all
observations and maximised by multi-start Nelder–Mead with a BFGS
polish on the constraint-penalised objective; standard errors from the
numerical Hessian of the unpenalised log-likelihood at the optimum.

- `garch` (`p`, `q` default 1): σ²_t = ω + Σ_{i=1..p} α_i ε²_{t-i} +
  Σ_{j=1..q} β_j σ²_{t-j}.
- `gjr_garch` (`p`, `o`, `q` default 1): adds
  Σ_{j=1..o} γ_j ε²_{t-j}·1[ε_{t-j} < 0].
- `egarch` (`p`, `o`, `q` default 1): log σ²_t = ω +
  Σ α_i (|z_{t-i}| − √(2/π)) + Σ γ_i z_{t-i} + Σ β_j log σ²_{t-j},
  z_t = ε_t/σ_t.

Startup (the reference convention): a backcast b = Σ_{i<min(75,n)} w_i
ε̃²_i with w_i ∝ 0.94^i from the *initial* residuals ε̃ (sample-mean
centred under `mean = constant`, raw y under `mean = zero`) is held
fixed during estimation; pre-sample ε² and σ² lags take the value b,
pre-sample GJR terms take γ·0.5·b, pre-sample EGARCH z terms are
omitted and pre-sample log σ² lags take log b. Constraints (penalised):
GARCH/GJR — ω > 0, α_i ≥ 0, γ_j ≥ −α_j for j ≤ p and γ_j ≥ 0 after,
β_j ≥ 0, Σα + ½Σγ + Σβ < 1; EGARCH — Σβ < 1. Outputs: `coefficients`
(term `const`, `omega`, `alpha1`…, `gamma1`…, `beta1`…; estimate,
std_error, z_value, p_value), `fit` (`log_likelihood`, `aic`, `bic`,
`nobs`, `n_params`), `variance` (`index`, `conditional_variance`).

Anchors (arch, BSD; y = 100·Δlog realgdp, n = 202, mean constant,
normal): GARCH(1,1): μ 0.85174873, ω 0.03322788, α 0.23643621,
β 0.74852538, llf −244.59051100550636. GJR(1,1,1): μ 0.87233896,
ω 0.05637906, α 0.1705032, γ 0.30347899, β 0.64910704,
llf −243.18561828321032. EGARCH(1,1,1): μ 0.85478153, ω −0.05251856,
α 0.48012854, γ −0.15456501, β 0.86292913, llf −240.64338283817273.

## `econ.ts.forecast_eval` — Forecast accuracy and Diebold–Mariano (C-120)

`response` holds the actuals y; `variables` (≥ 2) are competing
forecasts of the same length. Per forecast the `accuracy` table reports
mse, rmse, mae, bias (mean of y − f) and mape (mean |(y − f)/y|;
undefined when any actual is zero). The `dm_test` table compares the
first forecast (`forecast_a`) with each subsequent one (`forecast_b`)
under the loss `criterion` ∈ {`mse`, `mae`, `mape`, `poly`} (default
`mse`; `poly` uses |y − f|^`power`, `power` default 2): with the loss
differential d_t the statistic is d̄ over its Newey–West (Bartlett)
standard error with `lags` lags (default 0 = automatic
max(h − 1, ceil(T^{1/3})) at horizon `h` = `horizon`, default 1); under
`harvey_adj` (default false) the statistic is rescaled by
√((T + 1 − 2h + h(h − 1)/T)/T) and the p-value taken from t_{T−1},
otherwise from the standard normal (two-sided throughout).

Anchor (y = Δlog realcons, naive lag forecast vs constant-mean
forecast): DM (mse, plain) = 3.0889492693970673 (p 0.002008657349727996,
lags 6); DM (mae, HLN) = 3.555952950224637 (p 0.0004695963896414262).

## `econ.ts.acf_pacf` — Autocorrelations and partial autocorrelations (C-120)

ACF from the demeaned autocovariances with divisor n (`adjusted`
false, default) or n − k (`adjusted` true); ρ_k = γ_k/γ_0. Bartlett
confidence intervals at `alpha` (default 0.05): the lag-0 interval is
degenerate, lag 1 has variance 1/n, and lag k ≥ 2 has variance
(1/n)(1 + 2Σ_{j=1}^{k−1} ρ_j²). PACF by `pacf_method`: `ywadjusted`
(default) Yule–Walker on the adjusted autocovariances, `yw` on the
unadjusted ones (both via the Levinson–Durbin recursion), or `ols`
(per-order regression on a constant and the lags); intervals
±z_{1−α/2}/√n for lags ≥ 1. `lags` = 0 (default) selects
min(int(10·log10 n), n − 1) for the ACF and min(int(10·log10 n),
n//2 − 1) (at least 1) for the PACF; a requested PACF lag count above
n//2 is an error (the reference behaviour). Outputs: `acf` and `pacf`
tables (`lag`, `acf`/`pacf`, `ci_lower`, `ci_upper`).

Anchors (macrodata unemp, n = 203): ACF lags 1..3 = 0.95614769,
0.87964048, 0.79278695 (adjusted: 0.96088109, 0.88839312, 0.80467876);
PACF (ywadjusted) lags 1..3 = 0.96088109, −0.454966484, −0.00280073703;
PACF (ols) lag 1..3 = 0.98804418, −0.67997394, 0.0680482.

## Edge cases

- A series shorter than the method needs (regression degrees of
  freedom ≤ 0, HP n < 3, STL n ≤ period, VAR T ≤ m, ARIMA
  n ≤ diffuse states + parameters) is a validation error naming
  the missing observations; no partial tables are returned.
- Constant series: ADF/PP/ZA/KPSS error (the test is undefined);
  HP returns trend = series, cycle = 0 through the solve;
  STL proceeds (zero seasonal/residual structure).
- `max_lag`/`lags` above the feasible bound is a validation error,
  mirroring the reference implementations' checks.
- Perfect collinearity in any OLS stage: the engine's least-squares
  drops aliased columns (coefficients reported as dropped → cells
  undefined with the standard reason); for Engle–Granger stage 1
  the near-perfect-fit rule above applies instead.
- ARIMA/SARIMAX with a seasonal period but `seasonal_d` = 0 and
  q = P = Q = 0 is allowed (seasonal ARMA on the level);
  `seasonal_period` = 1 with any seasonal order > 0 is an error.
- Johansen/SVAR/VAR with one variable is allowed where the tables
  or algebra support it (Johansen n = 1 row exists); SVAR requires
  at least two variables.

## References

Bibliography entries (DOIs verified in
`docs/research/methods-bibliography.md`): Dickey & Fuller (1979),
Said & Dickey (1984), MacKinnon (1994, 2010), Phillips & Perron
(1988), Kwiatkowski et al. (1992), Zivot & Andrews (1992),
Hodrick & Prescott (1997), Cleveland et al. (1990), Sims (1980),
Pesaran, Shin & Smith (2001), Engle & Granger (1987),
Johansen (1988, 1991), MacKinnon, Haug & Michelis (1999),
Box, Jenkins & Reinsel (2008), Durbin & Koopman (2012),
Banerjee et al. (1993) (PP tables; context only).
