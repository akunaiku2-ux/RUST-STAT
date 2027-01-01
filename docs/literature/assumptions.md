# Normality and equal variances (C-103, C-203)

- Methods: `general.assumptions.shapiro_wilk`, `ks_lilliefors`, `levene`, `bartlett` (P1);
  `anderson_darling`, `brown_forsythe`, `mauchly_sphericity`, `box_m`, `mahalanobis_outliers`,
  `little_mcar` (P2, C-203).
- Code: `rust-core/stat-methods-basics/src/assumptions/`. Python twins of the P2 cores:
  `stats/methods_basics/assumptions.py` (tests in `tests/stats/`).

## Search log

| Date | Purpose | Sources opened | Verified |
|---|---|---|---|
| 2026-12-23 | Definitions | NIST e-Handbook 7.2.1.3, 1.3.5.10, 1.3.5.7; `GEAR.DAT` | W, Levene and Bartlett statistics, data of 10 groups |
| 2026-12-24 | Shapiro-Wilk, algorithm | Fortran port of AS R94 by A. Miller; tests of SciPy (BSD) | coefficients, limits of n, reference values |
| 2026-12-24 | Shapiro-Wilk, ties | Stata manual `swilk`; Statalist 2007-02 (Cox), output for nine variables of `auto`; `auto` data on GitHub | averaged ranks, W, V, z and p |
| 2026-12-24 | Lilliefors, p-value | abstract of Dallal and Wilkinson (1986); Abdi and Molin (2007), full text; statsmodels (BSD) and its test values from the R package `nortest` | both approximations, critical values, values far in the tail |
| 2026-12-24 | Levene, conventions | Stata manual `sdtest`/`robvar`; IBM documentation "Testing homogeneity of the variances" | centres, trimming of 5 percent at each end, adjusted df |
| 2026-12-24 | Use of pretests | Rochon, Gondan and Kieser (2012), full text | conditional error rates |
| 2026-12-23 | Anderson-Darling, definition | Anderson and Darling (1952), Stephens (1974, 1976); SciPy `anderson` documentation and source (BSD) | A2 with estimated parameters, adjustment factor, critical values |
| 2026-12-23 | Anderson-Darling, p-value | Minitab "Methods and formulas for the Normality Test"; Marsaglia and Tsang (2004) generator paper for the author | piecewise p approximation for the adjusted statistic |
| 2026-12-23 | Brown-Forsythe, choice of centre | Brown and Forsythe (1974); Conover, Johnson and Johnson (1981); NIST 1.3.5.10 | median centre, GEAR value F = 1.705918, ordinary df2 |
| 2026-12-23 | Mauchly, correction | Mauchly (1940); Box (1954); Greenhouse and Geisser (1959); Huynh and Feldt (1976) | Helmert form of W, chi-square correction factor, both epsilons |
| 2026-12-23 | Box's M, F forms | Box (1949, 1954); Rencher and Christensen (2012); R `biotools::boxM` documentation; statsmodels tests (main) with Stata 14 and R 4.5.2 values | c1 and c2 constants, both F forms, the M >= b bound |
| 2026-12-23 | Mahalanobis distance | Mahalanobis (1936, reprint Sankhya A 2018); McLachlan (1999) | D2 definition, sum identity, affine invariance |
| 2026-12-23 | Little's MCAR test | Little (1988); Rubin (1976); naniar `mcar_test` documentation and printed airquality result | EM estimates, statistic form, df = sum of pattern sizes - p |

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

## The P2 methods of C-203

No profile changes any number below: every option the descriptors expose has the same default
under `neutral`, `spss` and `stata`, except where the shared framework already differs (the
`missing` option inherited from the normality and comparison frames). Brown-Forsythe always
uses the median centre and the ordinary denominator degrees of freedom; the adjusted-df row
stays with Levene.

### Anderson-Darling (`anderson_darling`)

With the mean and the standard deviation (divisor `n - 1`) estimated from the sample and
`w_i = (x_(i) - mean)/s` in increasing order,

```text
A2  = -N - (1/N) sum_i (2i - 1) (ln F(w_i) + ln (1 - F(w_(N+1-i))))
A2* = A2 (1 + 0.75/N + 2.25/N^2)          (Stephens 1974)
```

Case weights are frequencies. Grouped by distinct values with cumulative weights `prev`
(before the group) and `cum` (including it), the statistic is

```text
A2 = -N - (1/N) sum_g [ (cum^2 - prev^2) ln F_g + w_g (2 (N - cum) + w_g) ln (1 - F_g) ]
```

which equals the expanded statistic for integer weights and extends it to fractional ones.
The p-value is the Marsaglia-Tsang piecewise approximation for `A2*` (coefficients as printed
by Minitab), with the argument capped at 153 in the last piece, where the quadratic turns
upward. At Stephens's critical values 0.561, 0.631, 0.752, 0.873, 1.035 the approximation
returns 0.147, 0.100, 0.050, 0.025, 0.010. At least five cases (counting weights) and positive
variance are required. `ln F` and `ln (1 - F)` use the lower tail directly for `z >= 0` /
the Mills-ratio form `ln phi(z) - ln z` far into the tails, so no log of a rounded 0 or 1
appears.

### Brown-Forsythe (`brown_forsythe`)

The median row of Levene's test above: an analysis of variance of `|x - group median|`, F
with `k - 1` and `N - k` degrees of freedom (Brown and Forsythe 1974; Conover, Johnson and
Johnson 1981 recommend the median centre when the shape is unknown). On the GEAR data it is
exact: F = 1.7059176930009012, df 9 and 90, p = 0.0990829755522.

### Mauchly's sphericity (`mauchly_sphericity`)

From the divisor-`n - 1` covariance `S` of the complete cases over `k >= 3` occasions, with
the orthonormal Helmert contrasts `C` (row `r`: `r` entries `1/sqrt(r(r+1))`, then
`-r/sqrt(r(r+1))`) and `M = C S C'`, `p = k - 1`:

```text
W     = det(M) / (tr(M)/p)^p
chi2  = -(n - 1 - c) ln W,   c = (2p^2 + p + 2) / (6p),   df = p(p+1)/2 - 1     (Box 1954)
epsGG = tr(M)^2 / (p tr(M^2))
epsHF = min(1, (n p epsGG - 2) / (p (n - 1 - p epsGG)))                          (Huynh-Feldt 1976)
```

`W` is computed through the log-determinant (Cholesky) so that a spherical covariance gives
`ln W = 0` instead of a ratio of two equal computed determinants. A singular contrast
covariance, a constant occasion, or `n <= k` leaves the test undefined; weighted data are
refused. The transformation was checked against three published worked examples
(`W` = .261, .312, .644 with their printed chi-square, p and Huynh-Feldt values) and the null
distribution by simulation.

### Box's M (`box_m`)

For groups `i = 1..g` with `p` variables, sizes `n_i`, covariances `S_i` (divisor `n_i - 1`)
and pooled `S_p`:

```text
M     = (N - g) ln|S_p| - sum_i (n_i - 1) ln|S_i|
c1    = [sum_i 1/(n_i - 1) - 1/(N - g)] (2p^2 + 3p - 1) / (6 (p+1) (g-1))
df    = (g-1) p (p+1) / 2,        chi2 = (1 - c1) M
c2    = [sum_i 1/(n_i - 1)^2 - 1/(N-g)^2] (p-1)(p+2) / (6 (g-1))
a1 = df,  a2 = (a1 + 2) / |c2 - c1^2|
c2 > c1^2:   F = (1 - c1 - a1/a2) M / a1,  denominator df a2
otherwise:   b = a2 / (1 - c1 + 2/a2),  F = a2 M / (a1 (b - M)),  M >= b gives F = inf, p = 0
```

(Box 1949, 1954; the constants in the form of Rencher and Christensen 2012, as used by
statsmodels `test_cov_oneway`.) The boundary `c2 = c1^2` is the limit of the second form:
`F = (1 - c1) M / a1` with infinite denominator degrees of freedom. Every group needs more
complete cases than variables; a singular group covariance is undefined. Anchors: the Stata
14 example reproduced in the statsmodels tests (chi2 = 13.55075120374669 on 10 df,
F = 1.354282822767436, df2 = 18377.68924302788), two R anchors for the second F form, the
univariate cases, and the Iris data (chi2(20) = 140.94). The test is notoriously sensitive
to non-normality; the method page says so.

### Mahalanobis outliers (`mahalanobis_outliers`)

`D2 = (x - xbar)' S^-1 (x - xbar)` per complete case (Mahalanobis 1936), with the
divisor-`n - 1` covariance, solved through its Cholesky factor; the p-value is the
chi-square survival function at `p` degrees of freedom. Two exact identities are tested:
the distances sum to `p (n - 1)`, and they are unchanged by affine transformations of the
variables. Incomplete cases are reported as missing, never screened; weighted data are
refused.

### Little's MCAR test (`little_mcar`)

The means and covariance are estimated by EM under multivariate normality with ignorable
missingness (Rubin 1976): patterns of observed variables, conditional means and covariances
of the missing part given the observed part, stopped when the observed-data log-likelihood
changes by at most `1e-12 (1 + |ll|)`. The start is the complete-case mean and covariance
when at least two complete cases determine a positive definite covariance, else the
available-case means and the diagonal of available-case variances. The statistic is
Little's (1988)

```text
chi2 = sum_j n_j (xbar_j - mu_j)' Sigma_j^-1 (xbar_j - mu_j),   df = sum_j k_j - p
```

over patterns `j` with at least one observed variable. Guards: every variable needs at
least two observed values with positive variance, the patterns must leave `df > 0`, no
missing values means no test, and weighted data are refused. On R's `airquality` data
(153 cases, 6 variables) it gives chi2 = 35.1061727190, df = 14, p = 0.0014177599, 4
patterns, as printed by naniar's `mcar_test` (35.1, 14, 0.00142, 4). Simulation: rejection
at 5% is 0.047 under MCAR (20% missing, n = 120) and 1.0 under the MAR mechanism where the
fourth variable is missing when the first exceeds 0.5.

### Values used in the tests of C-203

| Data | Statistic | Source | Value |
|---|---|---|---|
| 20 values `x1` | A2, A2*, p | SciPy `anderson` (statistic); Marsaglia-Tsang | 0.6793295266405224, 0.7086256124768949, 0.06440888904038121 |
| systolic block, n = 22 | A2, p | SciPy | 1.1862692941573165, 0.0033033091468756587 |
| exponential sample, n = 30 | A2, p | independent Python | 0.806004976360601, 0.03266124495167283 |
| grouped weights 2,4,4,1,2 | A2 = expanded | independent Python | 1.104513903031, p = 0.004366987577 |
| fractional weights | A2 | independent Python | 0.586983786412, p = 0.088759755958 |
| GEAR | Brown-Forsythe F, p | exact; SciPy `levene` median | 1.7059176930009012, 0.0990829755522 |
| custom 3 groups | Brown-Forsythe F, p | SciPy | 0.866681692680453, 0.4371621220198806 |
| covariance with W = .261/.312/.644 | chi2, df, p, epsHF | published examples | 10.7459/.00464/.6051; 11.6475/.00296/.6218; 9.6812/.00790/.7764 |
| designed covariance, k = 3, n = 12 | W, chi2, epsGG, epsHF | independent Python | 0.6918715830582197, 3.683549142006708, 0.7644509415504169, 0.8629845449516867 |
| designed covariance, k = 4, n = 18 | W, chi2, epsGG, epsHF | independent Python | 0.41847758188795575, 13.696130232613875, 0.6634032530585254, 0.7511491971234586 |
| Stata 14 covariances, n = 32+32 | M forms | statsmodels tests | chi2 = 13.55075120374669 (df 10), F = 1.354282822767436 (df2 18377.68924302788) |
| R anchors, n = 20+20 and 20+22 | F, df2, p | statsmodels tests (main) | 1.98568960651292, 259920.0, 0.113720517966170; 2.08925356145195, 420219.24, 0.0992871514342143 |
| Iris, 3 groups of 50 | M, chi2 | `heplots` example; independent Python | M = 146.6632492125, chi2(20) = 140.9430499235 |
| 10 cases, 2 variables | D2 (case 8), p | independent Python | 7.087971274685817, 0.02889792061926258 |
| 15 cases, 3 variables, outlier last | D2, p | independent Python | 12.725303890544414, 0.005269927522550404 |
| 18 cases, 3 variables, 5 patterns | Little chi2, df, p | independent Python | 7.655442006657, 7, 0.363954465818 |
| `airquality` | Little chi2, df, p, patterns | naniar printed values | 35.1061727190, 14, 0.0014177599, 4 |

The Python twins in `stats/methods_basics/` implement the same cores; the suites in
`tests/stats/` twin them against SciPy (`anderson`, `levene`) and statsmodels
(`test_cov_oneway`, contingency tables, kappa), which is the `reference_impl` evidence the
descriptors claim (with the published anchors above upgraded to T2 where they exist).
