# Normality and equal variances (C-103)

- Methods: `general.assumptions.shapiro_wilk`, `ks_lilliefors`, `levene`, `bartlett` (P1).
- Code: `rust-core/stat-methods-basics/src/assumptions/`.

## Search log

| Date | Purpose | Sources opened | Verified |
|---|---|---|---|
| 2026-12-23 | Definitions | NIST e-Handbook 7.2.1.3, 1.3.5.10, 1.3.5.7; `GEAR.DAT` | W, Levene and Bartlett statistics, data of 10 groups |
| 2026-12-24 | Shapiro-Wilk, algorithm | Fortran port of AS R94 by A. Miller; tests of SciPy (BSD) | coefficients, limits of n, reference values |
| 2026-12-24 | Shapiro-Wilk, ties | Stata manual `swilk`; Statalist 2007-02 (Cox), output for nine variables of `auto`; `auto` data on GitHub | averaged ranks, W, V, z and p |
| 2026-12-24 | Lilliefors, p-value | abstract of Dallal and Wilkinson (1986); Abdi and Molin (2007), full text; statsmodels (BSD) and its test values from the R package `nortest` | both approximations, critical values, values far in the tail |
| 2026-12-24 | Levene, conventions | Stata manual `sdtest`/`robvar`; IBM documentation "Testing homogeneity of the variances" | centres, trimming of 5 percent at each end, adjusted df |
| 2026-12-24 | Use of pretests | Rochon, Gondan and Kieser (2012), full text | conditional error rates |

Royston (1992, 1995), Dallal and Wilkinson (1986, beyond the abstract), Brown and Forsythe (1974), Conover, Johnson and
Johnson (1981) and Zimmerman (2004) were not opened. Their content comes from the sources above; their records were
checked in Crossref. Abdi and Molin (2007) is a chapter without a verified DOI and is cited by its address.

## Shapiro-Wilk

Algorithm AS R94. With `m_i = Phi^-1((i - 3/8)/(n + 1/4))`, `S = sum m_i^2` and `u = 1/sqrt(n)`:

```text
a_n     = m_n/sqrt(S)     + 0.221157 u - 0.147981 u^2 - 2.07119 u^3  + 4.434685 u^4 - 2.706056 u^5
a_(n-1) = m_(n-1)/sqrt(S) + 0.042981 u - 0.293762 u^2 - 1.752461 u^3 + 5.682633 u^4 - 3.582633 u^5   (n > 5)
a_i     = m_i / sqrt(phi) otherwise,  phi such that sum a_i^2 = 1,  a_(n+1-i) = -a_i
W       = squared correlation of a_i and x_(i)
```

For `n = 3`, `a = (-1, 0, 1)/sqrt(2)` and `p = (6/pi)(asin(sqrt W) - pi/3)` exactly. Otherwise `z = (y - mu)/sigma` is
compared with the upper tail of the standard normal distribution:

```text
4 <= n <= 11   y = -ln(gamma - ln(1 - W)),  gamma = -2.273 + 0.459 n
               mu = 0.5440 - 0.39978 n + 0.025054 n^2 - 0.0006714 n^3
               ln sigma = 1.3822 - 0.77857 n + 0.062767 n^2 - 0.0020322 n^3
n >= 12        y = ln(1 - W),  L = ln n
               mu = -1.5861 - 0.31082 L - 0.083751 L^2 + 0.0038915 L^3
               ln sigma = -0.4803 - 0.082676 L + 0.0030302 L^2
```

`1 - W` is computed as a product of a difference and a sum, so it keeps its digits near `W = 1`. `V` is `1 - W` divided by
its median for normal data, `exp(mu)` or `exp(gamma - exp(-mu))`. The range is 3 to 5,000 cases, as in SPSS; outside it no
number is given. Stata limits `swilk` to 4 to 2,000 cases.

### Ties

Under `spss` and `neutral` the weights ignore ties. Stata averages the ranks of equal values first. Its manual gives no
formula. The following rule was found by comparing variants with printed output, not by reading its source: `m_i` comes
from the mean rank, `S = sum m_i^2` over these scores, `a_n` and `a_(n-1)` come from the two largest values, and `a_1`,
`a_2` are their negatives even if the smallest values are tied. It reproduces W, V, z and p of all nine variables printed
by Cox (2007), with one exception: p of `rep78` is .4176057 here and .41760 there. Three other variants fail for at least
one variable in W itself.

This rule is not symmetric. For `headroom` in the `auto` data p is .331, for its negative .838. It is therefore an option
that is the default only under `stata`, and the table says so. When heavy ties leave no valid weights, W is not defined.
Numerical effect (verified in C-035, `tests/suite/profiles.rs`): on a tied sample of 12 the ignored-ties weights give
W = 0.81431657, p = 0.01369242, while the averaged ranks give W = 0.82100761, p = 0.01640175. See `profiles.md`.

## Lilliefors

`D` is the largest distance between the empirical distribution and the normal distribution with the mean and the standard
deviation (divisor `n - 1`) of the sample, on both sides of each jump. Case weights are frequencies.

Dallal and Wilkinson (1986) give an approximation for `p < .10`:

```text
p = exp( -7.01256 D^2 (n + 2.78019) + 2.99587 D sqrt(n + 2.78019)
         - 0.122119 + 0.974598/sqrt(n) + 1.67997/n ),  n from 5 to 100
n > 100:  replace D by D (n/100)^0.49 and n by 100
```

One web page misprints 2.78019 as 2.789019. The two values of `nortest` far in the tail confirm 2.78019.

For larger p, Abdi and Molin (2007) approximate the whole distribution, "accurate for at least the first two significant
digits":

```text
A = ( -(b1 + n) + sqrt( (b1 + n)^2 - 4 b2 (b0 - 1/D^2) ) ) / (2 b2)
b0 = 0.37872256037043,  b1 = 1.30748185078790,  b2 = 0.08861783849346
p = -.37782822932809 + 1.67819837908004 A - 3.02959249450445 A^2 + 2.80015798142101 A^3 - 1.39874347510845 A^4
    + .40466213484419 A^5 - .06353440854207 A^6 + .00287462087623 A^7 + .00069650013110 A^8
    - .00011872227037 A^9 + .00000575586834 A^10
```

The printed formula has lost the power 1 of `A` in the second term; the example `D = .1030`, `n = 50`,
`p = .19840103775379` confirms the version above. Our own simulation (20,000 to 200,000 samples, n from 5 to 5,000; a
check, not evidence) found an error of at most .03 between .10 and .90. Above about .93 the polynomial rises beyond 1.
The rule:

1. The value of Dallal and Wilkinson if it is at most .10.
2. Otherwise Abdi and Molin, but at least .10, so that p never increases with D.
3. If that is above .90, no number; the note says "greater than .90".

SPSS prints `.200*` as "a lower bound of the true significance" where this rule gives an estimate. As an alternative,
`p = (1 + #{D* >= D})/(B + 1)` from `B` normal samples of the same size, for at most 100,000 cases with whole weights.

## Levene

One-way analysis of variance of `z_ij = |x_ij - c_i|`, with `k` groups and `N` cases:

```text
F = [ sum n_i (zbar_i - zbar)^2 / (k - 1) ] / [ sum u_i / (N - k) ],  u_i = sum_j (z_ij - zbar_i)^2
```

`c_i` is the mean (Levene), the median (Brown and Forsythe) or a trimmed mean. SPSS trims 5 percent at each end. Stata
calls its version "10% trimmed mean" and does not say whether this is the total; the example cannot be recomputed without
its data. The default is 5 percent at each end under every profile.

For the median SPSS adds a row with adjusted denominator degrees of freedom "based on a Satterthwaite approximation". The
opened page has no formula. Satterthwaite's formula for a sum of `u_i` with `n_i - 1` degrees of freedom each is

```text
df = (sum u_i)^2 / sum( u_i^2 / (n_i - 1) )
```

which is what the engine uses. **No printed SPSS value has confirmed this row.**

All versions are shown. The page advises the median and to choose before seeing the results. The median version is
somewhat conservative in small samples (Stata manual, after Conover et al. 1981).

## Bartlett

```text
T = [ (N - k) ln s_p^2 - sum (n_i - 1) ln s_i^2 ] / C ~ chi2(k - 1)
C = 1 + ( sum 1/(n_i - 1) - 1/(N - k) ) / (3 (k - 1))
```

The numerator is computed as `sum (n_i - 1) ln(s_p^2 / s_i^2)`. The test is sensitive to non-normality.

## Pretests

The methods describe data; they do not choose the next test. Rochon et al. (2012): for exponential data with n = 30 the
error rate of the t test among samples that passed Shapiro-Wilk was 10.8 to 17.0 percent instead of 5, against 4.7
percent without a pretest. Zimmerman (2004) reports the same problem for variance tests, according to Rochon et al.

## Edge cases

- Constant data: W, D and Bartlett are not defined, with the reason.
- Bartlett needs at least two cases and some variation in every group. For Levene a group with one case contributes no
  error; the median version ignores it in the adjusted degrees of freedom.
- If the distances do not vary within any group, F is not defined. With two cases in each group they are equal by
  construction and differ only by rounding, so differences up to `16 eps max|x|` count as none. This threshold is ours.
- Shapiro-Wilk needs whole case weights. It repeats each case; the other statistics use the weights directly.

## Values used in tests

| Data | Statistic | Source | Value |
|---|---|---|---|
| 20 values `x1` | W, p | SciPy | .900473, .042090 |
| 20 values `x2` | W, p | SciPy | .959027, .52460 |
| 25 values `x4` | W, p | original paper, through SciPy | .83467, .00091 |
| 3 values | W, p | R, through SciPy | .86468431705371, .2805581751566 |
| `auto`, nine variables; five in the tests | W, V, z, p | Stata, Cox (2007) | see the test |
| D = .1030, n = 50 | p | Abdi and Molin (2007) | .19840103775379 |
| critical values at .20, .15, .10, .05, .01 | p | Abdi and Molin (2007), table of 100,000 samples | within .01; within .013 for n = 5 |
| D = .301311621898024, n = 202 | p | R `nortest`, through statsmodels | 1.004305736618051e-51 |
| D = .0723390908786589, n = 202 | p | R `nortest`, through statsmodels | .01204113540102896 |
| GEAR | Levene, median | exact from the data | 1.7059176930 |
| GEAR | Levene, mean | exact from the data | 2.1594598565 |
| GEAR | Bartlett | exact from the data; SciPy | 20.7858734281, p = .0136358632781 |

The tests of SciPy compare p of `x1` and `x4` to six and five decimals only, because older versions of AS R94 used a less
accurate normal quantile; the same digits are used here.

**A published value that is not used.** The example of Abdi and Molin (20 residuals, D = .250) takes the distance
`|S(z_i) - N(z_(i-1))|` between the wrong pair of points. The distance before a jump is `|S(z_(i-1)) - N(z_i)|`; with it
D is .149. Their critical values follow the usual definition, as our simulation shows.

NIST prints 1.705910 and 20.78580 for GEAR. These miss the exact values by more than half a unit in the last digit. The
exact values are the reference, computed with rational arithmetic; the tolerance is not loosened. `n = 202` was found as
the only sample size from 200 to 203 that gives both `nortest` values.
