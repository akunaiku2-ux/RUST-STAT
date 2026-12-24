# Time series core (C-014)

- Implementation: `rust-core/stat-ts`.
- Convention: `n` observations, `p` series, `m` states, times counted from 0. A missing observation is `NaN`.

## Search log (2026-12-23)

| Purpose | Query | Source | Verified |
|---|---|---|---|
| Diffuse filter, primary source | exact initial Kalman filter, univariate treatment | Koopman and Durbin, preprint of the 2000 paper (search extract, equations 14-17); Helske, `arXiv 1612.01907` (search extract) | recursions for `F_inf > 0` and `F_inf = 0`, diffuse likelihood |
| Corrections | diffuse likelihood | extract of Helske on Francke, Koopman and De Vos (2010); notes in the statsmodels tests (BSD, opened) | when the diffuse likelihood depends on parameters; KFAS leaves out a constant |
| Correlogram: conventions | partial autocorrelation, Bartlett, Stata | Stata manual `tscorrgram` (search extract) | regression is the default, Yule-Walker the alternative; formulas; McCullough's warning |
| Published values | Nile local level model; exact diffuse tests | statsmodels documentation by Fulton and its test suite (BSD, opened) | log-likelihood values; output of Stata and KFAS |

The smoothing recursions were derived here from the filter and checked against the direct definition below;
no source text for them was available. Works known from extracts or metadata only are named in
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
and observations enter one by one. With row `z`, error variance `h`:

```text
v = y - z a,  K = P z',  F = z K + h,  b = B' z'
if b != 0:   k = B b,  f = b'b
             a <- a + k v / f
             P <- (I - k z / f) P (I - k z / f)' + h k k' / f^2
             B <- B with the direction b removed (one column less, by a reflection)
             log L -= (log 2 pi + log f) / 2
else:        a <- a + K v / F
             P <- (I - K z / F) P (I - K z / F)' + h K K' / F^2
             log L -= (log 2 pi + log F + v^2 / F) / 2
```

This equals the published recursions with `P_inf = B B'`. Keeping `B` instead of `P_inf` avoids the
cancellation in `P_inf - k k' / f`: regressors such as calendar years lose half of the digits otherwise. It
also gives the number of diffuse directions left without a tolerance on a matrix.

- `b` counts as zero if `|b| <= 1e-10 sum_j |z_j| |B_j|`.
- `F` counts as zero if `F <= 1e-13` times the size of its terms, with the largest variance that each state
  had so far. The observation is then implied by earlier ones: it is skipped and counted, or refused if
  `|v| > 1e-6 (|y| + sum_j |z_j a_j|)`.
- The likelihood includes `log 2 pi` for every observation, as in Stata. KFAS 1.3.1 omits it for the
  observations that end the diffuse phase.
- The diffuse likelihood may be compared between parameters only if `B`, and `Z` and `T` in its directions,
  do not depend on them (Francke, Koopman and De Vos 2010).

### Smoother

Backward from `r0 = r1 = 0`, `N0 = N1 = N2 = 0`. Between times `r <- T' r` and `N <- T' N T`. For each
observation in reverse order, with `l = I - k z / f` and `g = (k F / f - K) z / f`:

```text
b != 0:  r1 <- z' v / f + g' r0 + l' r1
         r0 <- l' r0
         N2 <- -z'z F / f^2 + l' N2 l + l' N1' g + g' N1 l + g' N0 g
         N1 <- z'z / f + l' N1 l + l' N0 g
         N0 <- l' N0 l
else, with l = I - K z / F:
         r0 <- z' v / F + l' r0,   r1 <- l' r1
         N0 <- z'z / F + l' N0 l,  N1 <- l' N1 l,  N2 <- l' N2 l
state    = a + P r0 + B B' r1
variance = P - P N0 P - P N1 B B' - B B' N1' P - B B' N2 B B'
```

The right-hand sides use the old values. `N1` is not symmetric: it belongs to the pair `(r0, r1)`.

If diffuse directions are left at the end, some states are not identified. Their estimates are arbitrary
and their variances infinite; the result counts these directions.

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

- No smoothed disturbances, covariances between neighbouring states or simulation smoother yet; they
  belong to the methods and to C-013.
- No shortcut for models that reach a steady state; speed is measured in C-036.
