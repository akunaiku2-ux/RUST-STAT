# Contingency tables (preparation for C-102)

- Status: prepared before C-102 starts; the task stays `TODO` and no code exists.
- Methods: `general.crosstabs.association`, `general.crosstabs.risk_odds_ratio` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definition | NIST e-Handbook 7.4.5 | Pearson statistic, worked 3 x 4 table |
| Correction to the classic measure | search extracts on Bergsma (2013), three independent pages | bias-corrected Cramer's V |
| Software conventions | R manuals `chisq.test`, `fisher.test`; IBM documentation for CROSSTABS; Stata manual `epitab` | corrections, exact tests, intervals, printed examples |

Not opened yet: Bergsma (2013), Miettinen and Nurminen (1985), Newcombe (1998) and Mehta and Patel
(1983). Their DOIs are in the bibliography.

## Tests of independence

`E_ij = R_i C_j / N`, `df = (r-1)(c-1)`:

```text
Pearson            X2 = sum (O - E)^2 / E
Likelihood ratio   G2 = 2 sum O ln(O/E),  with 0 ln 0 = 0
Yates (2 x 2)      sum (|O - E| - min(1/2, |O - E|))^2 / E
Adjusted residual  (O - E) / sqrt( E (1 - R_i/N) (1 - C_j/N) )
```

Fisher's exact test conditions on both margins. The two-sided p-value adds the probability of every
table that is no more probable than the observed one. "No more probable" needs a rule for equal
probabilities that differ by rounding; C-102 decides it and tests it on symmetric tables. Larger
tables use the network algorithm or Monte Carlo with `p = (1 + #{as extreme}) / (B + 1)`.

## Strength of association

```text
phi^2 = X2 / N                         V = sqrt( phi^2 / min(r-1, c-1) )
Bias-corrected (Bergsma 2013):
  phi2~ = max(0, phi^2 - (r-1)(c-1)/(N-1))
  r~ = r - (r-1)^2/(N-1),  c~ = c - (c-1)^2/(N-1)
  V~ = sqrt( phi2~ / min(r~ - 1, c~ - 1) )
```

Both are reported. `V` is biased upwards in small samples.

## Risk measures for a 2 x 2 table

Exposed: `a` cases and `c` non-cases. Unexposed: `b` cases and `d` non-cases. `n1 = a+c`, `n0 = b+d`,
`p1 = a/n1`, `p0 = b/n0`:

```text
RD = p1 - p0    SE = sqrt( p1(1-p1)/n1 + p0(1-p0)/n0 )
RR = p1 / p0    SE(ln RR) = sqrt( c/(a n1) + d/(b n0) )
OR = ad / (bc)  SE(ln OR) = sqrt( 1/a + 1/b + 1/c + 1/d )      (Woolf)
```

Cornfield limits: with margins fixed, find the two expected counts `A` where
`(a - A)^2 (1/A + 1/(m1-A) + 1/(n1-A) + 1/(n0-m1+A)) = z^2`, `m1 = a+b`, and convert each to an odds
ratio. Solved to full precision for the Stata example below this gives (0.0246004, 0.7180898), while
Stata prints (0.0246233, 0.7180882). The cause is not established; C-102 has to explain the difference
from the literature before this interval is offered.

R `fisher.test` reports the conditional maximum likelihood odds ratio, not `ad/(bc)`. The two must
have different labels.

## Edge cases

- An empty row or column is removed with a message; a table with one level is an error.
- Zero cell: the odds ratio is 0 or infinite. The Haldane-Anscombe 1/2 correction is an option that is
  always labelled, never applied silently.
- Expected counts below 5 trigger a warning and suggest the exact test.

## Differences between profiles

| Item | SPSS | Stata | R |
|---|---|---|---|
| Yates correction for 2 x 2 | shown next to the uncorrected value | not opened | default on |
| Fisher | automatic for 2 x 2; Freeman-Halton beyond that | exact interval in `cc` | network algorithm |
| Odds ratio | `ad/(bc)` | `ad/(bc)`; Cornfield in the example | conditional MLE |

## Published values for T2

| Data | Values | Source |
|---|---|---|
| [15 21 45 13; 26 31 34 5; 33 17 49 20] | X2 = 19.18, df 6 | NIST 7.4.5 |
| Same table, recomputed from counts | X2 19.177972, p 0.00387339, V 0.17616, V~ 0.14639 | own calculation |
| Stata `csi 7 12 9 2`, RD | -0.4196429 (-0.7240828, -0.1152029) | Stata `epitab` |
| RR | 0.5104167 (0.2814332, 0.9257086) | same |
| OR, Cornfield | 0.1296296 (0.0246233, 0.7180882) | same |
| Fisher, one-sided and two-sided | 0.0212, 0.0259 | same |
| [12 7; 5 7], Yates p | 0.4233 | R manual `chisq.test` |

The NIST page contains rounding slips in some expected counts, so tests start from the counts.
