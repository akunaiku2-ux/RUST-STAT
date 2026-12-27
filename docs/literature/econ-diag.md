# `econ.diag` — regression diagnostics and stability tests (C-121)

Common frame: `response` y (1 column) and `variables` X (the regressors,
possibly empty where stated). The regression is OLS of y on a constant and
X over the complete cases; k denotes the number of design columns
(1 + |X|). Case weights are an error. Every method first fits that
regression and works on its residuals e (or on the design itself for the
stability tests). Per split group the computations repeat.

## `econ.diag.breusch_godfrey` — serial-correlation LM test

Auxiliary regression of e on the original design and the first `nlags`
lags of e, over rows nlags+1..n (zero-padded lags trimmed, the reference
convention). `nlags` defaults to min(10, n div 5). Statistics:
LM = `(n - nlags) * R^2` of the auxiliary regression, chi-square with
`nlags` df; F = (R^2/nlags) / ((1-R^2)/(n - nlags - k - nlags)) with
F(nlags, n - nlags - k - nlags). Requires n - nlags > k + nlags.
Output `test`: `lm`, `lm_p_value`, `f_statistic`, `f_p_value`, `nlags`,
`nobs` (the auxiliary sample size).

Anchor (diff-log macrodata: y = DL realgdp on DL realcons, DL realinv,
n = 202, k = 3; statsmodels `acorr_breusch_godfrey`): nlags 4:
LM 8.193671614419673 (p 0.08473590239460035), F 2.0610343043508124
(p 0.08742767560977663); nlags 2: LM 0.7462358640700684,
F 0.3652315916996476.

## `econ.diag.arch_lm` — Engle ARCH LM test

The Breusch-Godfrey machinery applied to e^2: auxiliary regression of
e^2 on a constant and its `nlags` lags (default min(10, n div 5));
LM = (n - nlags - ddof) times R^2 (option `ddof`, default 0), chi-square
(`nlags`); F as above from the auxiliary regression. Output `test`:
`lm`, `lm_p_value`, `f_statistic`, `f_p_value`, `nlags`, `ddof`, `nobs`.

Anchor (same regression; statsmodels `het_arch`): nlags 4, ddof 0:
LM 8.391908654898604 (p 0.07823219474693549), F 2.1355079824198597
(p 0.07793170688552518); ddof 3: LM 8.264758523763776.

## `econ.diag.breusch_pagan` — heteroskedasticity LM test

Auxiliary regression of e^2 on the design. With `robust` true (default,
the Koenker studentization) LM = n times R^2, chi-square with |X| df. With
`robust` false (the original Breusch-Pagan normalization) the auxiliary
regression uses e^2 / mean(e^2) and LM = ESS/2. The F statistic is the
overall-slopes F of the auxiliary regression in both cases. Output
`test`: `lm`, `lm_p_value`, `f_statistic`, `f_p_value`, `nobs`.

Anchor (same regression; statsmodels `het_breuschpagan`): robust:
LM 2.693647338198094 (p 0.2600650026298696), F 1.3447534740927416
(p 0.2629615950141781); non-robust: LM 5.472602243369465
(p 0.06480962701030603).

## `econ.diag.jarque_bera` — normality of the residuals

With central moments m2, m3, m4 of e (divisor n), skewness S = m3/m2^1.5
and kurtosis K = m4/m2^2: JB = n (S^2 + (K-3)^2/4), chi-square(2).
`variables` may be empty, in which case e is y less its mean. Output
`test`: `statistic`, `p_value`, `skewness`, `kurtosis`, `nobs`.

Anchor (same regression; statsmodels `jarque_bera` on the residuals):
JB 43.35127260428388 (p 3.8582535302992605e-10), skewness
0.4725661442403374, kurtosis 5.063339818664199.

## `econ.diag.durbin_watson` — Durbin-Watson statistic

d = sum_{t>=2} (e_t - e_{t-1})^2 / sum e_t^2. No p-value is reported
(the exact null distribution depends on the design; the classical
bounds are not reproduced). Output `test`: `statistic`, `nobs`.

Anchor (same regression; statsmodels `durbin_watson`): 1.934681362433784.

## `econ.diag.ljung_box` — portmanteau tests on the residuals

Autocorrelations rho_j of e (demeaned, divisor n, as in the reference
`acf`). For each h = 1..`lags` (default min(10, n div 5)):
Q_LB(h) = n (n+2) sum_{j<=h} rho_j^2/(n-j) and Q_BP(h) = n sum rho_j^2,
each chi-square with h - `model_df` df (option `model_df`, default 0;
p-value undefined when h - model_df <= 0). Output `test`: `lag`,
`lb_statistic`, `lb_p_value`, `bp_statistic`, `bp_p_value`, `df`, `nobs`.

Anchors (same regression; statsmodels `acorr_ljungbox`, model_df 0):
h=1: LB 0.164506, BP 0.162087; h=4: LB 8.331701 (p 0.080156),
BP 8.102994; h=10: LB 14.382455 (p 0.156250); h=20: LB 26.851740
(p 0.139487), BP 25.368059. With model_df 2, h=10: LB p 0.072326.

## `econ.diag.chow` — Chow break test at a given point

`break_fraction` (default 0.5) puts the break after
b = floor(fraction times n) observations (the second regime starts at
observation b+1,
1-based); b > k and n - b > k are required. With pooled RSS_p and
regime RSS_1, RSS_2: F = ((RSS_p - RSS_1 - RSS_2)/k) /
((RSS_1 + RSS_2)/(n - 2k)), F(k, n-2k). Output `test`: `statistic`,
`p_value`, `break_index`, `df_num`, `df_resid`, `nobs`.

Anchor (same regression, break_fraction 0.5, b = 101): F 1.4053175160
(p 0.242485), RSS_p 0.00201975, RSS_1 0.00133203, RSS_2 0.00064520.

## `econ.diag.quandt_andrews` — supF test for an unknown break

For every split with first segment length tau in [h, n-h],
h = ceil(trim times n), `trim` default 0.15, the Chow F(tau); supF is the
maximum, supWald = k times supF. The break index reported is tau+1
(1-based first observation of the second regime) at the maximum.
P-values and critical values use the Andrews (1993) asymptotic
distribution, tabulated by simulation (see below) for trim in
{0.05, 0.10, 0.15, 0.20, 0.25} and k = 1..8; off-grid trims or k > 8
leave the p-value and critical values undefined with their reason.
Output `test`: `statistic` (supF), `p_value`, `sup_wald`, `break_index`,
`crit_01`, `crit_05`, `crit_10`, `nobs`.

Simulation of the table: the limiting process
sup_tau ||B_k(tau) - tau B_k(1)||^2 / (k tau (1-tau)) over
tau in [eps, 1-eps] was simulated with 100000 replications on a
2000-point Brownian grid (seed 20261227); quantiles at survival
probabilities 0.5, 0.4, ..., 0.001 are stored in
`econ_diag/tables.rs`. P-values invert the quantile grid by log-log
interpolation (extrapolated on the end segments, clipped to (0, 1)).
The grid discretisation slightly understates the continuous supremum.

Anchor (same regression, trim 0.15): supF 3.24195497 at tau = 32, i.e.
break_index 33 (first segment 32 observations).

## `econ.diag.bai_perron` — multiple structural breaks

Exact global minimisation (Bai-Perron dynamic programming) of the total
SSR over m breaks, m = 0..`max_breaks` (default 5), every segment at
least h = ceil(trim times n) observations (`trim` default 0.15). Segment
SSRs come from prefix Gram matrices. Per m the BIC is
n log(SSR_m/n) + ((m+1)k + m) log n; the selected model minimises it.
The supF(1|0) test of the first break reuses the Quandt-Andrews
machinery at the same trimming. Outputs: `models` (`breaks`, `ssr`,
`bic`, `selected` 1/0, `nobs`), `breaks` (`breaks`, `break_number`,
`break_index` 1-based), `test` (supF statistic, p-value, break_index).
Segment counts that leave a segment of length <= k are not admitted
(h must exceed k, else an error).

Anchors (same regression, trim 0.15, h = 31): m=0: SSR 0.0020197544,
BIC -2309.710703; m=1: SSR 0.0019242688, break at 33, BIC -2298.260466;
m=2: SSR 0.0018284328, breaks 33 and 64, BIC -2287.346939. BIC selects m = 0 here (the m=0 BIC is
the smallest). On a synthetic series with level shifts at observations
71 and 141 (n = 210), BIC selects m = 2 with breaks 71 and 141.

## `econ.diag.cusum` — recursive-residual CUSUM (Brown-Durbin-Evans)

Recursive residuals w_t for t = k+1..n: with beta_{t-1} the OLS
coefficients on the first t-1 observations,
w_t = (y_t - x_t'beta_{t-1}) / sqrt(1 + x_t'(X_{t-1}'X_{t-1})^{-1}x_t);
the first k design rows must be full rank. With m = n-k and
sigma2 = sum w_t^2/(m-1), the process is W_j = sum_{t<=j} w_t/sigma,
j = 1..m, against the 5% BDE boundary lines
+/- 0.948 (sqrt(m) + 2(j-1)/sqrt(m)). Output `cusum` (`index`
1-based observation number k+j, `cusum`, `lower`, `upper`) and `test`
(`max_ratio` = max_j |W_j|/bound_j, `crosses` 1/0, `first_crossing`
1-based observation index or undefined, `nobs`).

Anchor (same regression): sigma 0.00319387, W_1 0.06897356 (at
observation 4), W_m -19.49076007, max_ratio about 0.707 (no crossing;
exact value in the tests).

## `econ.diag.cusumsq` — recursive-residual CUSUMSQ

With the same recursive residuals, S_j = sum_{t<=j} w_t^2 / sum w_t^2
and D_j = S_j - j/m. The statistic is `sqrt(m) * max_j |D_j|`; under the
null sqrt(m) D converges to a Brownian bridge, so the p-value uses the
Kolmogorov (two-sided Brownian-bridge supremum) survival function
P(sup|BB| > x) = 2 sum_{j>=1} (-1)^{j-1} exp(-2 j^2 x^2), evaluated by
the reflection series for small x. Critical values at 1%, 5%, 10% are
1.6276, 1.3581, 1.2238. Output `cusumsq` (`index`, `cusumsq`,
`expected`, `deviation`) and `test` (`statistic`, `p_value`, `crit_01`,
`crit_05`, `crit_10`, `nobs`).

Anchor (same regression): S_1 0.00002403, max|D| 0.18077667,
statistic 2.55016870.

## Reference mapping

- breusch_godfrey: Breusch (1978), Godfrey (1978); statsmodels
  `acorr_breusch_godfrey`.
- arch_lm: Engle (1982); statsmodels `het_arch` / `acorr_lm`.
- breusch_pagan: Breusch & Pagan (1979), Koenker (1981); statsmodels
  `het_breuschpagan`.
- jarque_bera: Jarque & Bera (1980, 1987); statsmodels `jarque_bera`.
- durbin_watson: Durbin & Watson (1950); statsmodels `durbin_watson`.
- ljung_box: Ljung & Box (1978); statsmodels `acorr_ljungbox`.
- chow: Chow (1960) formula (no reference implementation needed).
- quandt_andrews: Andrews (1993); p-values per Hansen (1997) programme,
  tabulated by the simulation documented above.
- bai_perron: Bai & Perron (1998, 2002) dynamic programming.
- cusum, cusumsq: Brown, Durbin & Evans (1975); recursive residuals as
  in statsmodels `recursive_olsresiduals`.
