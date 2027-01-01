# t tests (C-104, C-204)

- Methods: `general.ttest.one_sample`, `independent`, `paired` (P1); `equivalence_tost`,
  `one_proportion_z`, `two_proportions_z`, `exact_binomial_test`, `variance_ratio_f`,
  `hotelling_t2` (P2, C-204).
- Code: `rust-core/stat-methods-basics/src/ttest/`.

## Search log

| Date | Purpose | Sources opened | Verified |
|---|---|---|---|
| 2026-12-23 | Definitions | NIST e-Handbook 1.3.5.2, 1.3.5.3, 7.3.1 | one-sample, pooled and Welch tests |
| 2026-12-23 | Software conventions | Stata manual `ttest` | two formulas for the degrees of freedom, printed examples |
| 2026-12-24 | Effect size for unequal variances | Delacre et al. (2021), manuscript source of the authors; vignette of the R package TOSTER; blog of G. Cumming | definition, degrees of freedom, noncentrality, objections |
| 2026-12-24 | Effect size conventions of SPSS | Peter (2024), *Statistics: Open for Everyone*, sections 8.6 and 9.4 | d, g, Glass's delta, their divisors and intervals |
| 2026-12-24 | Effect size conventions of Stata | manual `esize`; Stata blog (2013); Shaw, output of `esize ..., unequal` | formulas, printed values, degrees of freedom |
| 2026-12-24 | Recent corrections, paired data | Goulet-Pelletier and Cousineau (2018) and their erratum (2020); abstract of Fitts (2020); blog of G. Cumming | intervals for the average standard deviation are wrong for paired data |
| 2026-12-24 | Published values | output of R for `sleep` on two teaching sites | t, df, p, intervals |
| 2026-12-23 | Equivalence (TOST) | Schuirmann (1987) and Lakens (2017), records checked in Crossref; statsmodels `ttost_ind` | two one-sided tests, pooled and Welch variants, interval duality |
| 2026-12-23 | Proportions, z forms | R `prop.test` values reproduced in the tests of statsmodels (main branch); statsmodels `proportions_ztest`, `confint_proportions_2indep` | score z with Wilson interval; pooled z with unpooled Wald interval |
| 2026-12-23 | Exact binomial | R `binom.test(51, 235, 1/6)` values reproduced in the tests of statsmodels; SciPy `binomtest` | p-values by probability ordering; Clopper-Pearson limits |
| 2026-12-23 | Variance ratio, Hotelling | Box (1953) and Hotelling (1931), records checked in Crossref; ICSNP `HotellingsT2` documentation | F statistic and interval; T2 to F transform |

Queries of 2026-12-24: non-pooled Hedges' g*s with Welch's test and its degrees of freedom; effect sizes in the
independent-samples and paired-samples output of SPSS; Stata `esize` and `esizei` with `unequal` and the noncentral t
distribution; Goulet-Pelletier and Cousineau (2018) with corrections; `sleep` data in R.

Welch (1947), Satterthwaite (1946), Hedges (1981) and Cumming and Finch (2001) were not opened. Their content comes from
the sources above; their records were checked in Crossref.

## Tests

```text
One sample  t = (mean - mu0) / (s / sqrt(n)),                    df = n - 1
Pooled      t = (m1 - m2) / ( sp sqrt(1/n1 + 1/n2) ),            df = n1 + n2 - 2
Welch       t = (m1 - m2) / sqrt(v1 + v2),  v_i = s_i^2 / n_i
            df = (v1 + v2)^2 / ( v1^2/(n1-1) + v2^2/(n2-1) )               (Satterthwaite)
            df = (v1 + v2)^2 / ( v1^2/(n1+1) + v2^2/(n2+1) ) - 2           (Stata option welch)
Paired      one-sample test on the differences
```

Degrees of freedom are not rounded. Stata `unequal` uses Satterthwaite's formula, which is what most software calls
"Welch"; Stata `welch` uses the second one. The option `df` chooses.

**Defaults.** `neutral` shows the test of Welch only, `spss` both tests, `stata` the pooled test. Missing values are left
out variable by variable (or pair by pair), as SPSS and Stata do. The effect-size standardizer follows the same split:
the average-variance root under `neutral`, the pooled standard deviation under `spss` and `stata`. Numerical effect
(verified in C-035, `tests/suite/profiles.rs`): for groups with means 5.0 (n = 4) and 4.2 (n = 5) the Welch degrees of
freedom are 6.367560 in all profiles and Cohen's d is 0.27965647 with the average standardizer against 0.28084380 with
the pooled one. See `profiles.md`.

## Effect sizes

```text
J(m)  = Gamma(m/2) / ( sqrt(m/2) Gamma((m-1)/2) ) = sqrt(2 pi/m) / B((m-1)/2, 1/2),     g = J d

                 d                               scale k = t/d                df of the interval   m
one sample       (mean - mu0) / s                sqrt(n)                      n - 1                n - 1
paired (d_z)     mean(diff) / sd(diff)           sqrt(n)                      n - 1                n - 1
pooled           (m1 - m2) / sp                  sqrt(n1 n2/(n1 + n2))        n1 + n2 - 2          n1 + n2 - 2
average          (m1 - m2) / sqrt((s1^2+s2^2)/2) sqrt((s1^2+s2^2)/2/(v1+v2))  Welch                D
Glass, group c   (m1 - m2) / s_c                 see below                    n_c - 1              none

D = (n1-1)(n2-1)(s1^2+s2^2)^2 / ( (n2-1) s1^4 + (n1-1) s2^4 )
```

The interval contains all `delta` for which `d k` is between the `alpha/2` points of the noncentral t distribution with
noncentrality `delta k`. The interval of `g` is that of `d` times `J`, as SPSS and Stata print it.

- `J` is exact, through the beta function, so that it keeps its digits for large `m`. `1 - 3/(4m - 1)` is not used.

- **Pooled.** SPSS and Stata agree. If only the test with unequal variances is asked for, Stata keeps `d`, `k` and `J` of
  the pooled standard deviation but takes the degrees of freedom of the unequal test for the interval. The same is done
  here; the printed values of `auto` settle it.

- **Average** is the default of `neutral` (d* of Delacre et al.). The interval uses the degrees of freedom of Welch's test
  instead of `D`: `d* k` is exactly the statistic of Welch, so the interval and the test agree. `D` belongs to the bias of
  `d*` and is used for `J`. Cumming objects that no population has this standard deviation; the pooled one has the same
  problem when variances differ, and it also changes with the sizes of the groups.

  A simulation during development (40,000 samples for each of 7 designs with standard deviations 1:1 to 3:1 and group
  sizes 5 to 60, and true differences 0, 0.5 and 1.5) gave these error rates per tail, nominally .025. It is a check of
  the choice, not part of the tests.

  | Interval | Lowest | Highest |
  |---|---|---|
  | average, Welch's degrees of freedom (used) | .020 | .031 |
  | average, `D` | .022 | .037 |
  | pooled, `n1 + n2 - 2` | .006 | .086 |

- **Glass.** With the pooled standardizer `k` is that of the pooled row, as in SPSS and Stata. With the average one the
  other variance is not assumed equal: `k = 1 / sqrt(1/n_c + s_o^2 / (n_o s_c^2))` (Delacre et al.).

- **Paired, average standard deviation.** Goulet-Pelletier and Cousineau (2018) gave an interval with `2(n - 1)` degrees of
  freedom. Fitts (2020) showed that the right number depends on the correlation in the population and that the coverage is
  off. The value is shown without an interval.

## Edge cases

- Welch needs two cases in each group; the pooled test needs three in total. A group of one case has no variance.
- `g` needs `m > 1`, so more than two cases in one sample.
- A standard deviation of at most `16 eps max|x|` counts as zero: the values are equal but for rounding. For paired data
  `max|x|` is taken over both measurements, because each difference carries their rounding. Without variation there is a
  difference but no test.
- One-sided intervals have one infinite limit, which stays empty with a note. Effect size intervals stay two-sided.
- With split groups, a group variable may have only one value in some of them; that row says so.

## Published values in the tests

| Data | Values | Source |
|---|---|---|
| `auto`, mpg against 20 | se .6725511, t 1.9289, df 73, p .0576, .9712, .0288, CI 19.9569 to 22.63769 | Stata `ttest` |
| n 24, mean 62.6, sd 15.8 against 75 | t -3.8448, CI 55.92825 to 69.27175 | Stata `ttesti` |
| `fuel`, pooled | t -1.4280, df 22, p .1673, CI -4.291568 to .7915684 | Stata `ttest` |
| `fuel`, option `welch` | df 23.2465, p .1666, CI -4.28369 to .7836902 | Stata `ttest` |
| `fuel`, paired | t -2.2444, df 11, p .0463, CI -3.46614 to -.0338602 | Stata `ttest` |
| `sleep`, Welch | t -1.8608, df 17.776, p .07939, CI -3.3654832 to .2054832 | R `t.test` |
| NIST 7.3.1 assembly times | Welch t 2.269, df 15.53 | NIST e-Handbook |
| 15 pairs of children | t -2.073, df 14, p .057, CI -2.44183 to .04183; d -.535 (-1.070, .016), g -.506 (-1.011, .015) | SPSS, course note (cliffsnotes.com, 34455864) |
| `sleep`, paired | t -4.0621, df 9, p .002833, CI -2.4598858 to -.7001142 | R `t.test` |
| `fuel` | d -.5829654 (-1.394934, .2416105), g -.5628243 (-1.34674, .2332631) | Stata `esize` |
| 30, 13, 2.74 and 30, 11, 2.24 | d .7991948 (.2695509, 1.322465), g .7888081 (.2660477, 1.305277) | Stata `esizei` |
| 15, 70, 12.5 and 15, 80, 7 | d -.9871279 (-1.739873, -.2187839), Glass 1 -.8 (-1.561417, -.0143276) | Stata blog |
| `auto`, mpg by foreign, `unequal` | df 30.5463; d -.9234449 (-1.466436, -.3679697); g; Glass 1 and 2 | Shaw |
| 5 and 5, difference 2, sd 1.58114 | d 1.2649 (-.147, 2.615), g 1.1418 (-.133, 2.361), Glass (-.285, 2.716) | SPSS, Peter |
| 10 pairs, mean .2, sd 1.61933 | d .124 (-.502, .742), g .113 (-.459, .679) | SPSS, Peter |

The average standardizer has no published interval to compare with. The tests check it against the test of Welch (the
interval leaves out zero exactly if the test rejects), and every noncentrality limit against the tails of the distribution.

## The P2 methods of C-204

```text
TOST (independent)   diff = m1 - m2 with the SE and df of the pooled or Welch test
                     t_low = (diff - low)/SE, p_low = P(T > t_low)
                     t_upp = (diff - upp)/SE, p_upp = P(T <= t_upp)
                     p_tost = max(p_low, p_upp); equivalence at level alpha iff p_tost < alpha,
                     iff the 100(1-2alpha)% interval diff +/- t_{1-alpha,df} SE lies in (low, upp)
One proportion       z = (phat - pi0) / sqrt(pi0 (1-pi0) / n)     (score z, as R prop.test correct=FALSE)
                     interval: Wilson score interval (inverts the score test, as R prop.test reports)
Two proportions      z = (p1 - p2) / sqrt(pbar (1-pbar) (1/n1 + 1/n2)), pbar pooled under the null
                     interval: diff +/- z SE with the unpooled SE (as statsmodels confint_proportions_2indep wald)
Exact binomial       p_less = P(X <= x), p_greater = P(X >= x)
                     p_two = sum of P(k) over the k with P(k) <= P(x) (1 + 1e-7)   (R binom.test)
                     interval: Clopper-Pearson; one-sided limits for the one-sided alternatives
Variance ratio       F = (s1^2/s2^2)/rho0 with df (n1-1, n2-1);
                     interval [(s1^2/s2^2)/F_{1-alpha/2}, (s1^2/s2^2)/F_{alpha/2}]
Hotelling T2         T2 = n (xbar-mu0)' S^{-1} (xbar-mu0);  F = (n-p)/(p (n-1)) T2 ~ F(p, n-p)
```

Conventions and guards:

- The proportion methods count a category of a categorical variable, chosen with the option
  `success` (`last`, `first`, or `value` with `success_value`), as in
  `general.descriptives.proportion_confidence_intervals`. Case weights are frequencies; the exact
  binomial test requires unweighted integer counts and leaves other cases undefined with a reason.
- TOST needs `lower_bound < upper_bound` and a confidence level above 50 percent: the level gives
  alpha, and the equivalence interval has level 100(1-2alpha) percent.
- One proportion needs `0 < pi0 < 1`. Two proportions needs a pooled proportion strictly between
  0 and 1 so that the pooled standard error exists.
- The variance ratio needs `ratio0 > 0` and variation in both groups.
- Hotelling's test takes one scalar `test_value` for every variable (the option cannot hold a
  vector), complete cases only, more cases than variables, and an unweighted, non-singular
  covariance. Weighted data are refused, as in Mauchly's test and Box's M.

| Data | Values | Source |
|---|---|---|
| `sleep`, TOST Welch, bounds -0.5 to 0.5 | p_tost .890110, t_low 2.449678, t_upp 1.271948, df 17.776474 | statsmodels `ttost_ind` |
| `sleep`, TOST pooled, bounds -3 to 3 | p_tost .055871, df 18; Welch bounds -3 to 3: p_tost .055979 | statsmodels `ttost_ind` |
| 73 of 86 against 0.9 | z^2 2.501292, p .113753, Wilson CI .758364 to .909479 | R `prop.test` via statsmodels tests |
| 5 of 83 and 12 of 99 | z -1.407830, p .159181, CI -.143150 to .021208 | statsmodels (R `prop.test` values) |
| binomial 51 of 235, p = 1/6 | less .982023 [0, .265946]; greater .026544 [.173525, 1]; two-sided .043748 [.166063, .275268] | R `binom.test` via statsmodels tests |
| `fuel` variances 10.568182 and 7.454545 | ratio 1.417683, p .572475, CI .408119 to 4.924604 | SciPy `f` (independent) |
| hand data 10 by 3, mu0 = 0 | T2 279.624079, F 72.495131, p .0000123 | NumPy (independent) |

Simulation checks during development: at the boundary of the equivalence interval the TOST
declaration rate is .049-.050 at a nominal .05 (800-2000 replicates); the Hotelling F test rejects
.046 of 2000 true nulls (n = 20, p = 3). The Python twins in `stats/methods_basics/ttest.py` are
tested against these values in `tests/stats/test_implementations_ttest.py`.
