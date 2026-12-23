# Probability distributions and special functions (C-008)

- Implementation: `rust-core/stat-math`, modules `special`, `distribution`, `quadrature`, `root` and
  `random` (ADR `METHODS-0001`).
- Convention: `eps = 2^-52` (`f64::EPSILON`).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions and expansions | DLMF 1.2.9: 5.5.2, 5.11.1, 5.15.5, 7.12.1, 8.7.1, 8.9.2, 8.17.4, 8.17.22, 8.17.23 | formulas below |
| Recent corrections | DLMF errata for 8.17(v), effective 15 December 2026 | bracketing claim removed, see "Incomplete beta ratio" |
| Binomial and Poisson probabilities | Loader (2002), report on the R project site (extract); Apache Commons Statistics pull request 144 | saddle point form; series for `abs(v) < 0.5`; accuracy of the Stirling series |
| Beta continued fraction | Boost.Math 1.60 header `beta.hpp` (Boost licence, extract), which names Didonato and Morris (1992); certification of Algorithm 708 (abstract) | even part of the fraction with `lambda` |
| Noncentral t | Witkovsky, arXiv 1306.5294 (extract); Boost.Math issue 1524 (October 2026) | integral without cancellation; two test values |
| Noncentral chi-squared | Boost.Math documentation, which describes Benton and Krishnamoorthy (2003) and Patnaik (1949) | sum outwards from the largest weight; power table |
| Integration | Trefethen and Weideman (2014) (extract) | geometric convergence of the trapezoidal rule |
| Root finding | Chandrupatla (1997) (abstract and a published description) | switching criterion |
| Random variates | Devroye (1987), full text on the author's site; Marsaglia and Tsang (2000) (abstract and steps) | both algorithms |
| Studentized range density | SciPy 1.18.0 documentation, `scipy.stats.studentized_range` | density, infinite-df rule, printed quantile |
| Published quantiles | NIST/SEMATECH e-Handbook 1.3.6.7.2, 1.3.6.7.3, 1.3.6.7.4 and 7.4.7.1 | t, F, chi-squared and one studentized range value |
| Accuracy of other software | R manual page `Tukey`; Boost.Math noncentral t accuracy table | see "Known limits of other software" |

Not opened and not used: AS 190, AS 241, AS 243, AS 275, and Gil, Segura and Temme (2012). Each was
replaced by a method that can be derived from the definition and tested against closed forms. Algorithm
708 itself was not opened; its continued fraction is used as described above.

## Rule for all tails

Every distribution returns the pair `P(X <= x)`, `P(X > x)`. The smaller one is computed directly and
the other one is its complement. Small p-values therefore keep their relative accuracy. The tests require
between 1e-15 and 1e-11, depending on the distribution; the studentized range is the least accurate.

Exception: for a gamma shape far below 1 the smaller tail can still be a complement. Its absolute error is
then a few `eps`, but its relative error grows. A prototype gave 1.6e-8 for a shape of `1e-8`.

## Weights

All densities and incomplete integrals share two factors, computed in Loader's form:

```text
delta(a)   = ln Gamma(a + 1) - ln(sqrt(2 pi a) (a/e)^a)
D(x, m)    = x ln(x/m) + m - x
Poisson:     ln p = -delta(a) - D(a, x) - ln(2 pi a)/2
binomial:    ln p = delta(n) - delta(x) - delta(y) - D(x, np) - D(y, nq) + ln(n / (2 pi x y))/2
```

- `delta` uses seven terms of DLMF 5.11.1 for `a >= 16` and the recurrence
  `delta(a) - delta(a+1) = (a + 1/2) ln(1 + 1/a) - 1` below.
- `D` uses a series in `v = (x - m)/(x + m)` for `abs(v) < 0.5`. The difference `x - m` is a separate
  argument. For the binomial it is `x - n p` with a compensated product; for the hypergeometric it is an
  exact integer divided by `N`; for t and F it is a formula in the test statistic.

## Incomplete gamma ratio

`P(a, x) + Q(a, x) = 1`, with `a > 0` and `x >= 0`.

- `a < 100`, `x < a + 1`: the series DLMF 8.7.1.
- `a < 100`, `x >= a + 1`: the even part of the continued fraction DLMF 8.9.2.
- `a >= 100`: with `t = x (1 -+ z)` the tails become

```text
P(a, x) = x^a e^-x / Gamma(a) * integral over 0 < z < 1 of (1 - z)^(a-1) e^(x z)
Q(a, x) = x^a e^-x / Gamma(a) * integral over z > 0     of (1 + z)^(a-1) e^(-x z)
```

The integrand is 1 at `z = 0` and its logarithm is concave. It is cut where it falls below `e^-40` and
integrated with a Gauss-Legendre rule of 3 times 32 points. The cost does not depend on `a`.

## Incomplete beta ratio

`I_x(a, b) = 1 - I_y(b, a)` with `y = 1 - x` (DLMF 8.17.4). Both `x` and `y` are arguments, so nothing is
lost near `x = 1`. With `lambda = a y - b x`, the lower tail is computed for `lambda >= 0` and the upper
tail otherwise.

The odd form DLMF 8.17.22 starts with `1 - (a + b) x / (a + 1)`. For `a = 5e6`, `b = 0.5` this cancels and
leaves an error of 3e-10. Its even part contains `lambda` instead:

```text
I_x(a, b) = x^a y^b / B(a, b) / (B_0 + A_1/(B_1 + A_2/(B_2 + ...)))
A_n = (a+n-1)(a+b+n-1) n (b-n) x^2 / (a+2n-1)^2
B_n = n + n (b-n) x / (a+2n-1) + (a+n)/(a+2n+1) (lambda + 1 + n (1 + y))
```

If both shapes are at least 1000, the integral with `t = x (1 - v)` is used, as for the gamma ratio.

**Stopping rule.** Handbooks that follow Abramowitz and Stegun 26.5.8 state that successive convergents
bracket the value. DLMF removed that sentence on 15 December 2026. Iteration stops on the relative
change of the convergent.

| Distribution | Lower tail | Upper tail |
|---|---|---|
| Chi-squared, `v` df | `P(v/2, x/2)` | `Q(v/2, x/2)` |
| Student t, `v` df, `t > 0` | complement | `I_z(v/2, 1/2)/2`, `z = v/(v + t^2)` |
| F, `d1` and `d2` df | `I_z(d1/2, d2/2)`, `z = d1 x/(d1 x + d2)` | `I_{1-z}(d2/2, d1/2)` |
| Binomial | `I_q(n - k, k + 1)` | `I_p(k + 1, n - k)` |
| Poisson | `Q(k + 1, m)` | `P(k + 1, m)` |
| Negative binomial, size `r` | `I_p(r, k + 1)` | `I_q(k + 1, r)` |

The hypergeometric tail is a sum of probabilities by recurrence, from `k` away from the mean.

## Normal distribution

`P(Z > z) = erfc(z / sqrt 2) / 2`. The rounding error of `z / sqrt 2` changes the result by a factor of
about `z^2 eps`, so it is removed to first order. For `z >= 30` the logarithm of the tail uses DLMF 7.12.1.

The quantile solves `ln P(Z <= x) = ln p` by Halley's method from `x = -sqrt(-2 ln p)`. The start lies
left of the solution, where the iteration is monotone.

## Quantiles

`ln(tail) = ln(p)` is solved for the smaller tail with Chandrupatla's method, in the coordinate `ln x` for
positive variables and `ln(x/(1-x))` for the beta distribution. The tolerance is relative. An absolute
tolerance on `x` would fail near zero. `quantile(1 - q)` cannot represent a small `q`; critical values use
`upper_quantile(q)`.

Discrete quantiles are the smallest `k` with `P(X <= k) >= p`, found by bisection on the integers.

## Distributions defined by integrals over the sample standard deviation

`S = sqrt(chi2_v / v)`. In `u = ln S` its density is

```text
g(u) = 2 sqrt(a / (2 pi)) e^(-delta(a)) exp(-(v/2) (e^(2u) - 1 - 2u)),   a = v/2
```

**Noncentral t**, `T = (Z + d)/S`:

```text
P(T <= t) = integral of g(u) P(Z <= t e^u - d) du
P(T >  t) = integral of g(u) P(Z >  t e^u - d) du
```

Both integrands are positive, so either tail can be computed without cancellation. The formula of
Witkovsky is the same integral in the other order. `t e^u - d` is formed as `(t - d) + t expm1(u)` only for
`u >= -ln 2`. For smaller `u` that form cancels and its error grows with `abs(t)`: with 1 df it left a
relative error of 1e-11 at `t = 4e6` and 3e-6 at `t = 1e12` (Issue 31, found by a property test).

**Studentized range**, `k` groups, `w = q e^u`:

```text
P(range <= w) = k * integral of phi(m - w/2) [Phi(m + w/2) - Phi(m - w/2)]^(k-1) dm
P(range >  w) = k * integral of phi(z) (Q(z)^(k-1) - [Q(z) - Q(z + w)]^(k-1)) dz,   Q = 1 - Phi
```

The difference in the second line is formed as `-Q(z)^(k-1) expm1((k-1) log1p(-Q(z+w)/Q(z)))`. An
infinite `v` drops the outer integral. For `w > 40` only one pair can be that far apart, so
`P(range > w) = k (k - 1) Q(w / sqrt 2)` up to a relative error near `k e^(-w^2/12)`.

**Integration.** The logarithm of each integrand has one peak. The peak is bracketed, the ends are placed
where the integrand is below `e^-42` of it, and the trapezoidal rule is refined until two results agree to
`1e-9` plus `16 eps` times the logarithm of the peak. Halving the step squares the error, so the last result
is limited by rounding. Without the second term the refinement never ended for logarithms near `-1e9`.

## Noncentral chi-squared and F

Poisson mixtures of central tails with mean `lambda/2`. The sum starts at the largest product of weight and
component, not at the largest weight, and goes outwards. The upper tail is a mixture of upper tails. No
term is negative.

## Random variates

| Distribution | Method |
|---|---|
| Uniform | midpoints of `2^52` cells, never 0 or 1 |
| Normal | polar method (Marsaglia and Bray 1964), second value discarded |
| Gamma | Marsaglia and Tsang (2000) in logarithms; `U^(1/a)` factor for a shape below 1 |
| Beta, F, t, chi-squared, noncentral | from gamma, normal and Poisson values |
| Binomial, Poisson, hypergeometric | rejection for log-concave distributions (Devroye 1987) |
| Negative binomial | Poisson value with a gamma mean |

## Known limits of other software

- R documents `qtukey` as accurate to the fourth decimal and `ptukey` as "not much more than about 8
  digits".
- Boost.Math reports errors up to `5e15` machine epsilons (no correct digits) for the noncentral t of
  Rmath 3.2.3 in some regions. That is an old release; current behaviour was not checked.
- Boost.Math issue 1524: a negative probability for the noncentral t with 97.39 df, `d = 2`, `t = -19.55`.
- The certification of Algorithm 708 (Brown and Levy 1994) found results with only 9.64 correct digits
  for large, nearly equal shapes.

Printed values from such software are compared only at the precision their source claims.

## Published values used as tests

| Quantity | Value | Source |
|---|---|---|
| `t(0.975; 10)` | 2.228 | NIST 1.3.6.7.2 |
| `chi2(0.95; 5)` | 11.070 | NIST 1.3.6.7.4 |
| `F(0.95)` for seven pairs of df | 3 decimals | NIST 1.3.6.7.3 |
| `q(0.95; 5, 10)` | 4.65 | NIST 7.4.7.1 |
| `q(0.999; 3, 10)` | 7.41058083802274 | SciPy 1.18.0 documentation |
| noncentral t, `P(T <= 5)`, 100 df, `d = 15` | 2.640405806735035e-21 | arXiv 1306.5294 |
| noncentral t, `P(T <= -19.55)`, 97.39 df, `d = 2` | 5.21e-44 | Boost.Math issue 1524 |
| power of the chi-squared test, three cases | 3 digits | Boost.Math documentation after Patnaik (1949) |

Published tables have few digits. The tolerance of `1e-10` rests on the exact tests in
`rust-core/stat-math/tests/identities.rs`: closed forms, sums in integer arithmetic, and pairs of
distributions computed by different algorithms (noncentral F against noncentral t, studentized range of
two groups against t, sums of probabilities against integrals).

## Limits

- Constructors reject counts above `2^53`.
- `StudentT` returns 0 for the tail beyond `abs(t) = 1.3e154`, where `t^2` overflows.
- The multivariate normal, multivariate t and Wishart distributions are added with the first method that
  needs them.
- Speed is not measured yet (C-036).
