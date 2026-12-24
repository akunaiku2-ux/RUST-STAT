# Time series core (C-014)

- Implementation: `rust-core/stat-ts`.
- Convention: `n` observations, `p` series, `m` states, times counted from 0. A missing observation is `NaN`.

## Search log (2026-12-23)

| Purpose | Query | Source | Verified |
|---|---|---|---|
| Diffuse filter, primary source | exact initial Kalman filter, univariate treatment | Koopman and Durbin, preprint of the 2000 paper (search extract, equations 14-17); Helske, `arXiv 1612.01907` (search extract) | recursions for `F_inf > 0` and `F_inf = 0`, diffuse likelihood |
| Accuracy of the diffuse phase, alternative | diffuse Kalman filter, augmented filter, collapse | de Jong and Chu-Chun-Lin (2003) (search extract, equations 1-7) | augmented recursions, collapse, smoothing with the augmented part |
| Corrections | diffuse likelihood | extract of Helske on Francke, Koopman and De Vos (2010); notes in the statsmodels tests (BSD, opened) | when the diffuse likelihood depends on parameters; KFAS leaves out a constant |
| Correlogram: conventions | partial autocorrelation, Bartlett, Stata | Stata manual `tscorrgram` (search extract) | regression is the default, Yule-Walker the alternative; formulas; McCullough's warning |
| Published values | Nile local level model; exact diffuse tests | statsmodels documentation by Fulton and its test suite (BSD, opened) | log-likelihood values; output of Stata and KFAS |

The smoothing recursions and the treatment of equations without error were derived here and checked against
the direct definition below. Works known from extracts or metadata only are named in
`docs/research/methods-bibliography.md`. No GPL source was opened: from KFAS only stored output was used.

## Lag polynomials

`c(L) = c_0 + c_1 L + ... + c_k L^k` with `c_0 != 0`. Autoregressions are written `1 - phi_1 L - ...`, moving
averages `1 + theta_1 L + ...`, differences `(1 - L)^d (1 - L^s)^D`.

- Inverse roots are the eigenvalues of the companion matrix of `c / c_0` without trailing zeros. The
  polynomial is stable if all have a modulus below 1.
- A quotient `a(L) / b(L)` is expanded by long division: `q_j = (a_j - sum_{i=1..j} b_i q_{j-i}) / b_0`.
- Differenced forecasts return to levels through `x_t = (w_t - sum_{i>=1} c_i x_{t-i}) / c_0`.

## Correlogram

```text
R(k)    = 1/n sum_t (x_t - mean)(x_{t+k} - mean),   r_k = R(k) / R(0)
se(r_k) = sqrt((1 + 2 sum_{j<k} r_j^2) / n)                          Bartlett, MA(k-1)
Q_k     = n (n + 2) sum_{j<=k} r_j^2 / (n - j)                       Ljung and Box
r_xy(k) = 1/n sum_t (x_t - mean_x)(y_{t+k} - mean_y) / sqrt(R_x(0) R_y(0))
```

Partial autocorrelations, standard error `1/sqrt(n)`:

- regression (default of Stata): last coefficient of `x_t` on a constant and `x_{t-1}..x_{t-k}`, `n - k`
  observations. It can exceed 1;
- Yule-Walker: Durbin-Levinson recursion on `r_k`. Always within `[-1, 1]`, but biased for nearly
  nonstationary series.

Series with missing values or without variation are refused.

## State space model

```text
y_t     = d_t + Z_t a_t + e_t,       e_t ~ N(0, H_t)
a_{t+1} = c_t + T_t a_t + u_t,       u_t ~ N(0, V_t)
a_0     = mean + B delta + N(0, P),  delta diffuse, B has one column per diffuse direction
```

All matrices may vary with time. `V` is the full covariance `R Q R'`.

### Filter

Missing entries are removed; the rest is transformed by `H = L D L'` so that the errors are independent,
and observations enter one by one. The unknown `delta` is carried along as a regression coefficient
(Rosenberg; de Jong 1991): the state has mean `a + A delta` and covariance `P` given `delta`, starting with
`A = B`. With row `z`, error variance `h`:

```text
v = y - z a,  W = z A,  K = P z',  F = z K + h          prediction error v - W delta
a <- a + K v / F,   A <- A - K W / F
P <- (I - K z / F) P (I - K z / F)' + h K K' / F^2
least squares for delta: one more equation  W / sqrt(F) delta = v / sqrt(F)
log L = -1/2 (sum (log 2 pi + log F) + log det X'X + residual sum of squares)
```

`X` holds the equations. Rotations keep its triangular factor `R`, so no cross product is formed. With the
estimate `d` and its covariance `S = (R'R)^-1`, the reported states are `a + A d` with covariance
`P + A S A'`.

- **Equations without error** (`F = 0`, such as the first values of a differenced series): `W delta = v` is
  imposed exactly. The remaining directions are orthogonal to `W`, the likelihood gets
  `-1/2 (log 2 pi + log W W')`.
- **Directions without information**: an orthonormal basis `G` of them is kept, together with `B = A G`,
  which only the transitions change. An observation finds a new direction if `|z B| > 1e-10` times the size
  of its terms. Unknown directions count as zero in the estimate. The result is the limit of a normal
  distribution of `delta` whose variance grows, without the part that grows.
- `F` counts as zero if `F <= 1e-13` times the size of its terms, with the largest variance that each state
  had so far. An equation without error and without effect on `delta` is implied by earlier ones: it is
  skipped and counted, or refused if its error exceeds `1e-6` of its terms.
- The likelihood includes `log 2 pi` for every observation, as in Stata. KFAS 1.3.1 omits it for the
  observations that end the diffuse phase.
- The diffuse likelihood may be compared between parameters only if `B`, and `Z` and `T` in its directions,
  do not depend on them (Francke, Koopman and De Vos 2010).

### Smoother

Backward from `r = 0`, `Q = 0`, `N = 0`; between times `r <- T' r`, `Q <- T' Q`, `N <- T' N T`. For each
observation with `F > 0` in reverse order, with `l = I - K z / F`:

```text
r <- z' v / F + l' r,   Q <- z' W / F + l' Q,   N <- z'z / F + l' N l
J        = A - P Q
state    = a + P r + J d
variance = P - P N P + J S J'
```

If unknown directions are left at the end, some states are not identified. Their estimates are arbitrary
and their variances infinite; the result counts these directions.

### Why not the recursions of Koopman and Durbin

The first version used the exact initial filter of Koopman and Durbin (2000, 2003). It passed all published
values but failed the comparison with the definition on 20,000 random models. Each step divides by the
diffuse variance `f` of a single observation, and smoothed variances lose about `eps / f^2`. If one
observation is nearly useless for the start, `f` is tiny although the whole series determines `delta` well:
with `f = 3e-8` a variance of 44 was wrong by 30, without any sign of it. The regression depends only on
the condition of the whole problem. On the same 18,764 models the largest error of a variance fell from 30
to `3e-12`.

De Jong and Chu-Chun-Lin (1994, 2003) replace the regression by the ordinary filter as soon as `delta` is
determined. That saves time but brings the problem back, so it is not done.

### Starting values

- Stationary: `mean = (I - T)^-1 c`, and `P = T P T' + V` by doubling: `P <- P + A P A'`, `A <- A A`, from
  `P = V`, `A = T`. It needs all eigenvalues of `T` inside the unit circle.
- Partly stationary: the marked states must not depend on the others; the others are diffuse.
- ARMA models use the form of Harvey with `max(p, q + 1)` states.

## Reference values

| Value | Source | Tolerance |
|---|---|---|
| 40 lags of `r`, bounds, `Q`, both partial autocorrelations for real GDP | Stata | half the last printed digit |
| local level and local linear trend, also with a missing value: likelihood, states, variances | KFAS, constant added | 1e-10 |
| states after the diffuse phase of the local linear trend | Koopman (1997), closed form | 1e-12 |
| Nile, variances 15099 and 1469.1, starting variance `1e6`, first term left out: -632.537695048 | Fulton | half the last printed digit |
| ARMA(1,1) of the differenced price index: -135.35131 | Stata | half the last printed digit |

Stata's diffuse likelihoods (-23.93526031, -22.97437558) differ from KFAS and from the exact limit
(-23.93526038, -22.97437545) by about `1e-7`, because Stata uses another algorithm. They are not used as
strict references.

Every result is also compared with its definition: all states and observations as one normal vector, and
`delta` estimated by generalised least squares.

## Limits

- The regression is carried through the whole series, which costs `q` extra columns per observation.
- No smoothed disturbances, covariances between neighbouring states or simulation smoother yet; they
  belong to the methods and to C-013.
- No shortcut for models that reach a steady state; speed is measured in C-036.
