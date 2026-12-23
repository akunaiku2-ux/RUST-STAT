# Probability distributions and special functions (specification for C-008)

- Status: prepared before C-008 starts. Covers the incomplete gamma and beta functions and the
  distributions built on them. Discrete distributions, generators and multivariate probabilities are
  added during C-008.
- Implementation target: `rust-core/stat-math` (ADR `METHODS-0001`).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions and expansions | DLMF 1.2.9: 8.7.1, 8.9.2, 8.17.4, 8.17.22, 8.17.23 | formulas below |
| Recent corrections | DLMF errata for 8.17(v), effective 15 December 2026 | bracketing claim removed, see "Stopping rule" |
| Studentized range density | SciPy 1.18.0 documentation, `scipy.stats.studentized_range` | density, infinite-df rule, printed quantile |
| Published quantiles | NIST/SEMATECH e-Handbook 1.3.6.7.2, 1.3.6.7.4 and 7.4.7.1 | t, chi-squared and one studentized range value |
| Accuracy of other software | R manual page `Tukey`; Boost.Math documentation, noncentral t accuracy table | see "Known limits of other software" |

Not opened yet: the algorithm papers AS 190, AS 241, AS 243, AS 275, TOMS 708 and Gil, Segura and
Temme (2012). Their DOIs are verified in `docs/research/methods-bibliography.md`. C-008 must read the
ones it uses.

## Incomplete gamma ratio

`P(a, x) + Q(a, x) = 1`, with `a > 0` and `x >= 0`.

- Series (DLMF 8.7.1): `P(a, x) = x^a e^-x * sum_{k>=0} x^k / Gamma(a + k + 1)`. Used for `x < a + 1`.
- Continued fraction (DLMF 8.9.2):
  `Q(a, x) = x^(a-1) e^-x / Gamma(a) * 1/(1+ c_1/(1+ c_2/(1+ ...)))`, where
  `c_{2k-1} = (k - a)/x` and `c_{2k} = k/x`. Used for `x >= a + 1`.
- Both converge slowly for large `a` near `x = a`. C-008 decides on a uniform expansion from the
  2012 paper after reading it.

The smaller of `P` and `Q` is always computed directly. The other one is its complement, so upper tail
probabilities keep full relative accuracy.

## Incomplete beta ratio

`I_x(a, b) = 1 - I_{1-x}(b, a)` (DLMF 8.17.4), and (DLMF 8.17.22, 8.17.23)

```
I_x(a, b) = x^a (1-x)^b / (a B(a, b)) * 1/(1 + d_1/(1 + d_2/(1 + ...)))
d_{2m}   =  m (b - m) x / ((a + 2m - 1)(a + 2m))
d_{2m+1} = -(a + m)(a + b + m) x / ((a + 2m)(a + 2m + 1))
```

The fraction converges rapidly for `x < (a+1)/(a+b+2)`. Otherwise the symmetric form is used.

**Stopping rule.** Handbooks that follow Abramowitz and Stegun 26.5.8 state that successive
convergents bracket the value. DLMF removed that sentence on 15 December 2026. Iteration therefore
stops on the relative change of the convergent, never on bracketing.

## Distributions derived from them

| Distribution | Lower tail | Upper tail |
|---|---|---|
| Chi-squared, `v` df | `P(v/2, x/2)` | `Q(v/2, x/2)` |
| Student t, `v` df, `t > 0` | `1 - I_z(v/2, 1/2)/2` | `I_z(v/2, 1/2)/2`, with `z = v/(v + t^2)` |
| F, `d1` and `d2` df | `I_z(d1/2, d2/2)`, with `z = d1 x/(d1 x + d2)` | `I_{1-z}(d2/2, d1/2)`, with `1 - z = d2/(d1 x + d2)` |

`1 - z` is formed from its own expression, not by subtraction. This avoids the loss that affects small
degrees of freedom.

Quantiles use a bracketing root finder on the logarithm of the smaller tail, with a relative tolerance
on `x`. An absolute tolerance on `x` would fail near zero.

## Studentized range

`k` means, `v` degrees of freedom, `phi` and `Phi` the standard normal density and distribution
function:

```
H(w)    = k * integral over z of phi(z) [Phi(z) - Phi(z - w)]^(k-1) dz
f_S(s)  = 2 (v/2)^(v/2) / Gamma(v/2) * s^(v-1) exp(-v s^2 / 2)
P(Q<=q) = integral over s > 0 of f_S(s) H(q s) ds
```

`f_S` is the density of `sqrt(chi2_v / v)`. Differentiating `P(Q <= q)` in `q` gives the density
printed in the SciPy documentation.

Exact identity for tests: for `k = 2`, `P(Q <= q) = P(|T_v| <= q / sqrt(2))`.

## Noncentral t

From the definition `T = X/S`, with `X ~ N(delta, 1)` independent of `S`:

```
P(T <= t) = integral over s > 0 of f_S(s) Phi(t s - delta) ds
```

The integral is the reference definition for T3. The production algorithm (AS 243 or a mixture of beta
functions) is chosen in C-008 after reading the paper. Required checks: `delta = 0` gives Student t,
and `P(T <= t; delta) = 1 - P(T <= -t; -delta)`.

## Known limits of other software

- R documents `qtukey` as accurate to the fourth decimal and `ptukey` as "not much more than about 8
  digits".
- Boost.Math reports errors up to `5e15` machine epsilons (no correct digits) for the noncentral t of
  Rmath 3.2.3 in some regions. That is an old release; current behaviour was not checked.

Printed values from such software are compared only at the precision their source claims.

## Published values available for T2

| Quantity | Value | Source |
|---|---|---|
| `t(0.975; 10)` | 2.228 | NIST 1.3.6.7.2 (full table for 1 to 100 df, 3 decimals) |
| `chi2(0.95; 5)` | 11.070 | NIST 1.3.6.7.4 (full table, 3 decimals) |
| `q(0.95; 5, 10)` | 4.65 | NIST 7.4.7.1 |
| `q(0.999; 3, 10)` | 7.41058083802274 | SciPy 1.18.0 documentation, printed example |

## Formula check

The formulas on this page were evaluated in a throwaway script outside the repository against an
independent numerical library, only to catch transcription errors. The three expansions agreed to a
few machine epsilons at the points tried. The double integral gave 0.999 at the SciPy quantile with an
error near 1e-15 and matched the `k = 2` identity. It placed 0.95 between `q = 4.645` and `q = 4.655`
for `(5, 10)`, consistent with the NIST value. This is not verification evidence for the engine, which
comes only from CI.
