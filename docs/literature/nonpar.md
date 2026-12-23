# Rank tests and goodness of fit (preparation for C-107)

- Status: prepared before C-107 starts; the task stays `TODO` and no code exists.
- Methods: `general.nonpar.mann_whitney`, `wilcoxon`, `kruskal_wallis`, `friedman`,
  `chi_square_goodness_of_fit` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 7.3.5, 7.4.1; Stata manuals `ranksum`, `signrank` | statistics, permutation variance |
| Recent changes | R-devel manual `wilcox.test` (4.7.0) | new handling of ties and zeros, see below |
| Zeros and misinterpretation | Crossref records of Pratt (1959) and Divine et al. (2018); SciPy manual `wilcoxon` | works exist; zero methods |
| Software conventions | SAS `NPAR1WAY` and SPSS (extracts); R manual `chisq.test` | continuity correction, Monte Carlo rule |
| Friedman and F form | search extracts | tie correction, Iman-Davenport F |

Not opened yet: the original papers and Divine et al. (2018).

## Mann-Whitney

`R1` is the rank sum of the first group with average ranks, `N = n1 + n2`:

```text
U1 = R1 - n1(n1+1)/2,   U2 = n1 n2 - U1,   E(U) = n1 n2 / 2
Var(U) = (n1 n2 / 12) [ (N+1) - sum (t^3 - t) / (N (N-1)) ]
P(X > Y) + P(X = Y)/2 = U1 / (n1 n2)
```

The tie-corrected variance equals `n1 n2 s^2 / N`, with `s^2` the sample variance of the joint ranks.
It is the exact variance of the permutation distribution. The exact test uses that distribution given
the observed ranks, ties included. Doubling the average ranks makes them integers, so a counting
recursion over sums is exact.

The result page describes the test as a comparison of `P(X > Y)`, not of medians. The Hodges-Lehmann
estimate is the median of all differences `x_i - y_j`; it is not the difference of the medians.

## Wilcoxon signed rank

Ranks of `|d_i|` with average ranks, `T+` the sum of positive ranks:

- Pratt: rank with the zeros included, then drop their ranks. `E(T+) = sum r_j / 2` and
  `Var(T+) = sum r_j^2 / 4` over the non-zero differences.
- Wilcoxon: drop the zeros first, then rank.

The two agree without zeros. The output states the rule and the number of zeros.

## Kruskal-Wallis and Friedman

```text
H = [ 12/(N(N+1)) sum R_i^2/n_i - 3(N+1) ] / [ 1 - sum (t^3-t)/(N^3-N) ]        ~ chi2(k-1)
epsilon^2 = H / (N - 1)

Friedman, n blocks and k treatments, ranks within blocks:
Q = [ 12/(n k (k+1)) sum R_j^2 - 3 n (k+1) ] / [ 1 - sum (t^3-t)/(n (k^3-k)) ]   ~ chi2(k-1)
F = (n-1) Q / ( n(k-1) - Q ),  df k-1 and (k-1)(n-1)                 (Iman and Davenport)
Kendall's W = Q / ( n (k-1) )
```

The F form is the recommended default for Friedman; the chi-squared form is always shown too.

## Chi-squared goodness of fit

`X2 = sum (O - E)^2 / E`, `df = k - 1 - (estimated parameters)`. Probabilities that do not sum to one
are an error unless the user asks for rescaling. Monte Carlo: `p = (1 + #{X2* >= X2}) / (B + 1)`,
with a comparison rule that is safe against rounding, and a fixed seed.

## Edge cases

- All values tied: variance zero, no test.
- All differences zero: no test.
- Friedman with `Q = n(k-1)`: F is infinite, p is 0 in the F form; report W = 1 and the exact p-value.
- Near-ties created by arithmetic (`0.3 - 0.2` and `0.2 - 0.1`) change ranks. R 4.7 ranks after
  rounding to 7 significant digits. The engine needs its own documented rule.

## Differences between profiles

| Item | SPSS | Stata | R released before 4.6 | R 4.7 manual (development) |
|---|---|---|---|---|
| Continuity correction | no | no | yes | yes |
| Exact p-value by default | not opened | N <= 200, ties included | n < 50 (ties: not checked) | n < 50, ties included |
| Zeros in signed rank | not opened | Pratt | removed | Pratt |

SAS `NPAR1WAY` applies the continuity correction by default. The profile named "R" must carry a
version, because the same data give different p-values before and after this change.

## Published values for T2

| Data | Values | Source |
|---|---|---|
| Stata `fuel` data (`ttest.md`), rank sum | T = 128, variance 295.96, z = -1.279, p = 0.2010, exact p = 0.2117 | Stata `ranksum` |
| Same, signed rank, one zero | sums 13.5 and 63.5, variance 160.62, z = -1.973, p = 0.0485, exact p = 0.0479 | Stata `signrank` |
| Same, sign test | two-sided p = 0.2266 | Stata `signrank` |
| NIST 7.3.5 wafers | U = 40, z = -1.346, without tie correction | NIST |
| NIST 7.4.1 | H = 13.678, without tie correction | NIST |
| `89 37 30 28 2`, p = `.40 .20 .20 .19 .01` | expected count in category 5 is 1.86 | R `chisq.test` |

Recomputed: all Stata values above. Dropping the zero instead gives z = -2.0135 and p = 0.0441, so this
example separates the two zero rules. The continuity correction gives p = 0.2114 for the rank sum.

NIST 7.4.1 data: `4.2 4.6 3.9 4.0`, `3.3 2.4 2.6 3.8 2.8`, `1.9 2.4 2.1 2.7 1.8`, `3.5 3.1 3.7 4.1 4.4`.
The value 2.4 is tied, and the corrected statistic is 13.690430. NIST 7.3.5 with the tie correction gives
z = -1.348037. Both printed values are reproduced only without the correction.
