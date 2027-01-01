# Contingency tables (C-102, C-202)

- Methods: `general.crosstabs.association`, `general.crosstabs.risk_odds_ratio` (P1); `general.crosstabs.mcnemar`, `general.crosstabs.cochran_q`, `general.crosstabs.mantel_haenszel`, `general.crosstabs.cohens_kappa` (C-202, P2).
- Code: `rust-core/stat-methods-basics/src/crosstabs/`.

## Search log

| Date | Purpose | Sources opened | Verified |
|---|---|---|---|
| 2026-12-23 | Definition | NIST e-Handbook 7.4.5 | Pearson statistic, worked 3 x 4 table |
| 2026-12-23 | Software conventions | R manual pages `chisq.test`, `fisher.test`; IBM documentation of CROSSTABS; Stata manual `epitab` | corrections, exact tests, intervals, examples |
| 2026-12-24 | Primary source, correction of V | Bergsma (2013), author's copy | formulas of the bias correction |
| 2026-12-24 | Comparison of intervals | Fagerland, Lydersen and Laake (2015); Newcombe (1998), Table II | definitions, recommendations, printed limits |
| 2026-12-24 | Interval of the odds ratio | Fagerland (2012) and the documentation of the package `contingencytables` | Baptista-Pike and score limits |
| 2026-12-24 | Implementation and values | Stata manuals `tabulate twoway` and `epitab`, Stata FAQ on continuity corrections; SAS documentation of FREQ (example of a 2 x 2 table, details of RISKDIFF) | printed statistics, iteration for Cornfield's limits |
| 2026-12-24 | Interval of V | documentation of `effectsize` (issue 620), `confintr` and `rstatix` | two conventions, see below |
| 2026-12-23 | Paired binary tests (C-202) | McNemar (1947) in Crossref; Stata manual `epitab` (`mcc`) | exact binomial form, profile defaults |
| 2026-12-23 | Cochran's Q | Cochran (1950) in Crossref; DescTools examples recorded in the statsmodels 0.15 test suite | published Q values |
| 2026-12-23 | Mantel-Haenszel | Mantel & Haenszel (1959) and Robins, Breslow & Greenland (1986) in Crossref; DescTools `mantelhaen.test` values in the statsmodels tests | pooled ratio, RBG variance |
| 2026-12-23 | Cohen's kappa | Cohen (1960) and Fleiss, Cohen & Everitt (1969) in Crossref; statsmodels 0.15 `inter_rater` source | variance formula; delta-method derivation and Monte Carlo check |

Koopman (1984), Miettinen and Nurminen (1985), Baptista and Pike (1977), Cochran (1954) and Smithson (2003) were not
opened. Their methods are taken from Fagerland et al. (2015), Fagerland (2012) and the software documentation, and
their references were checked in Crossref, except Baptista and Pike (1977), which has no verified DOI. The R package
`contingencytables` belongs to the book of Fagerland, Lydersen and Laake; only its documentation was read, not its
source.

For C-202 the twins were computed with Python (numpy, scipy and statsmodels 0.15) and checked by direct
summation; the kappa variance was additionally confirmed by simulation. The paired tests were not opened;
their formulas are the standard ones in the software documentation cited above.

## Tests of independence

`E_ij = R_i C_j / N`, `df = (r - 1)(c - 1)`. Rows and columns without cases do not count.

```text
Pearson            X2 = sum (O - E)^2 / E
Likelihood ratio   G2 = 2 sum [ O ln(O/E) - (O - E) ],  with 0 ln 0 = 0
Yates (2 x 2)      sum max(0, |O - E| - 1/2)^2 / E
Adjusted residual  (O - E) / sqrt( E (1 - R_i/N) (1 - C_j/N) )
```

The terms `O - E` add up to zero; they make every term of `G2` non-negative, so rounding cannot give a negative
statistic. The warning about small expected counts follows Cochran (1954): more than 20 percent below 5, or one below 1.

### Fisher's exact test

`a` is hypergeometric for given margins. The two-sided p-value adds every table that is no more probable than the
observed one. This is the definition in the Stata manual and what the SAS example shows. The mid-p value subtracts half
the probability of the observed table (one of the tests that Lydersen, Fagerland and Laake 2009 recommend for 2 x 2 tables). The
one-sided p-value belongs to the side of the expected count on which `a` lies.

**Ties.** Two tables count as equally probable when the logarithms of their probabilities differ by less than 1e-10. The
rule rests on a search over all 2 x 2 margins with N from 2 to 120, in integer arithmetic: 42,777 pairs of values are
exactly tied, and the closest pair that is not tied differs by 6.73e-6 in relative terms (N = 116, margins 53 and 25,
values 4 and 19). Rounding errors are near 1e-14. Larger tables can have closer pairs; an error then has the size of one
table's probability.

The probabilities rise to the mode and fall after it. Therefore the other tail is found by bisection, and the p-value is
the sum of two tails of the hypergeometric distribution, for any size of table.

### Monte Carlo

For larger tables the exact distribution is simulated. Random tables with the observed margins are drawn cell by cell
from hypergeometric distributions. `p = (1 + #{as extreme}) / (B + 1)` never is zero and keeps the level (Hope 1968). Two orders
are used: Pearson's statistic, and the probability of the table (Freeman and Halton). The network algorithm of Mehta and
Patel is not implemented.

## Strength of association

```text
phi = (ad - bc) / sqrt(R_1 R_2 C_1 C_2)              signed, 2 x 2 only
V   = sqrt( X2 / (N k) ),  k = min(r - 1, c - 1)
C   = sqrt( X2 / (X2 + N) )
Bergsma (2013):
  phi2~ = max(0, X2/N - (r-1)(c-1)/(N-1))
  r~ = r - (r-1)^2/(N-1),  c~ = c - (c-1)^2/(N-1)
  V~ = sqrt( phi2~ / min(r~ - 1, c~ - 1) )
```

**Interval of V.** `X2` is treated as noncentral chi-squared with noncentrality `lambda = N k V^2`. The limits of `lambda`
put `X2` at the upper and lower `alpha/2` point, and `V = sqrt(lambda / (N k))`. Some programs use `sqrt((lambda + df) / (N k))`
instead (Smithson 2003, p. 40, as cited by `confintr`). That form is never zero, also when the variables are independent,
so it is not used. The chosen form follows from the definition of V in the population. Because V in the sample is biased
upwards, it can exceed the upper limit; the output says so. The interval is approximate and too short in sparse tables.

## Two groups

`x1` events among `n1` cases and `x2` among `n2`, `p1 = x1/n1`, `p2 = x2/n2`, `z` the normal point.

```text
RD = p1 - p2     RR = p1 / p2     OR = x1 (n2 - x2) / ((n1 - x1) x2)

Wald, RD         RD -+ z sqrt( p1(1-p1)/n1 + p2(1-p2)/n2 ), cut off at -1 and 1
Agresti-Caffo    Wald with x + 1 and n + 2 in each group
Newcombe         RD - sqrt((p1-l1)^2 + (u2-p2)^2),  RD + sqrt((u1-p1)^2 + (p2-l2)^2),  l, u from Wilson
Katz, RR         ln RR -+ z sqrt( 1/x1 - 1/n1 + 1/x2 - 1/n2 )
Woolf, OR        ln OR -+ z sqrt( 1/a + 1/b + 1/c + 1/d );  Gart adds 1/2 to every cell first
```

**Score intervals.** The limits solve `(estimate - value)^2 = z^2 f Var`, where the variance uses the risks of highest
likelihood under `value`. `f = 1` gives Koopman for RR and Cornfield without continuity correction for OR;
`f = N / (N - 1)` gives Miettinen and Nurminen. Instead of the closed form of the cubic equation, the restricted risk is
found by bisection of the slope of the likelihood, which falls in the risk and so has one root. This is exact to rounding for
empty cells too. The odds ratio uses the expected count `A` of the first cell with fixed margins:

```text
(x1 - A)^2 (1/A + 1/(n1-A) + 1/(m-A) + 1/(n2-m+A)) = z^2 f,   m = x1 + x2
```

A limit equals "no effect" exactly when `alpha` is the p-value of Pearson's test (with `f`, of `X2 (N-1)/N`). A property test uses
this.

**Exact intervals.** With both margins fixed, `x1` has weight `choose(n1, x) choose(n2, m - x) OR^x`. `exact` inverts two
one-sided tests of level `alpha/2`. Baptista and Pike invert the two-sided test that adds all tables no more probable
than the observed one. The mid-p forms count the observed table half.

For the lower Baptista-Pike limit, a value `x < x1` joins the improbable tables at the odds ratio
`(w(x) / w(x1))^(1/(x1 - x))`. These points rise with `x`, because the weights are log-concave. Between two points the p-value
is one minus the mean of the indicator of an interval, which rises and falls again, so it exceeds `alpha` at an end of a
piece if it does so anywhere. The limit is therefore the first point or root at which the p-value exceeds `alpha`; the search
cannot skip a piece. The upper limit is the inverse of the lower limit for exchanged groups. Tables whose cell can take
more than 100,000 values below the observed one get no Baptista-Pike limits.

## Paired binary measurements (McNemar)

Two binary measurements on the same cases (slots `first` and `second`, rows and columns). Only the discordant
cells count: `b` is the first row with the second column, `c` the second row with the first column.

```text
Uncorrected    X2 = (b - c)^2 / (b + c)
Corrected      X2 = (|b - c| - 1)^2 / (b + c)                    (Edwards)
Exact          b | b + c ~ Binomial(b + c, 1/2),  p = min(1, 2 min(P(X <= b), P(X >= b)))
Paired OR      b / c
```

The exact p-value doubles the smaller tail (the definition in statsmodels and in `scipy.stats.binomtest`); Stata's
`mcc` reports the same probability together with an exact odds-ratio interval. The exact interval inverts the
Clopper-Pearson interval of `b/(b+c)` through `p/(1-p)`; `woolf` is the log interval. Lydersen, Fagerland and
Laake (2009) discuss the choice of exact tests for 2 x 2 tables. With no discordant pairs the chi-squared forms
and the odds ratio are undefined and the exact p-value is 1; fractional counts disable only the exact test.

## Cochran's Q

`k` binary variables (slot `variables`, at least two) measured on the same cases; the `event` option names the
success category, the same for every variable. Subjects with any missing response are left out; subject weights
count as frequencies.

```text
R_i = sum_j x_ij          T_j = sum_i w_i x_ij
Q = (k-1) ( k sum_j T_j^2 - (sum_j T_j)^2 ) / ( k sum_i w_i R_i - sum_i w_i R_i^2 ),   df = k - 1
```

With all weights 1 this is Cochran's (1950) statistic; a subject weight `w_i` is the Q of the replicated data set.
Q is undefined when the denominator is 0, that is every complete subject has the same result on all variables.
For `k = 2`, Q is McNemar's uncorrected chi-squared; a test asserts the identity.

## Mantel-Haenszel

Several 2 x 2 tables within strata (slots `group`, `outcome`, `stratum`; `exposed` and `event` choose the
compared categories as in `risk_odds_ratio`). Per stratum, with `a` = exposed with event and so on, `n` the
stratum size, `n1` the exposed total and `m1` the event total:

```text
E(a) = n1 m1 / n        V = n1 (n - n1) m1 (n - m1) / ( n^2 (n - 1) )
CMH  = (sum (a - E))^2 / sum V        corrected: (|sum (a - E)| - 1/2)^2 / sum V,   df = 1
OR_MH = sum (a d / n) / sum (b c / n)
```

A stratum with `n <= 1` or a constant margin has `V = 0` and contributes nothing. The interval of `OR_MH` uses
the Robins, Breslow and Greenland (1986) variance, consistent for sparse strata and for few large ones. With
`R_i = a d / n`, `S_i = b c / n`, `P_i = (a + d) / n`, `Q_i = (b + c) / n` and sums `R` and `S`:

```text
Var(ln OR_MH) = sum(P_i R_i) / (2 R^2) + sum(P_i S_i + Q_i R_i) / (2 R S) + sum(Q_i S_i) / (2 S^2)
```

The corrected statistic is the default of R's `mantelhaen.test`; the `correction` option defaults to off, as in
SAS and SPSS.

## Cohen's kappa

Two raters (slots `first` and `second`) with the same categories; the level order may differ and is matched by
value. With cell proportions `p_ij`, row shares `p_i.` and column shares `p_.i`:

```text
p_o = sum_i p_ii        p_e = sum_i p_i. p_.i        kappa = (p_o - p_e) / (1 - p_e)
```

The large-sample variance (Fleiss, Cohen and Everitt 1969) follows from the delta method, since
`d p_e / d p_ij = p_.i + p_j.`:

```text
Var(kappa)  = [ sum_i p_ii (1 - (p_i. + p_.i)(1 - kappa))^2
              + (1 - kappa)^2 sum_{i != j} p_ij (p_.i + p_j.)^2
              - (kappa - p_e (1 - kappa))^2 ] / [ n (1 - p_e)^2 ]
Var_0(kappa) = [ p_e + p_e^2 - sum_i p_i. p_.i (p_i. + p_.i) ] / [ n (1 - p_e)^2 ]
```

`Var_0` is the variance under kappa = 0 (Cohen 1960) and gives the z test. The interval is `kappa ± z sqrt(Var)`,
cut off at -1 and 1. The formula was checked against statsmodels 0.15 (`inter_rater`) to ten decimals, against
the delta-method derivation, and by Monte Carlo simulation (2,000,000 samples; the simulated variance sits
slightly above the delta value, the expected O(1/n) gap at these sample sizes). Kappa is undefined when
`p_e = 1`, that is all cases fall in one category of both raters. Weighted kappa and Fleiss' kappa remain P3.

## Choice of defaults

Fagerland, Lydersen and Laake (2015) recommend Newcombe or Miettinen-Nurminen for the difference, Koopman for the ratio
and Baptista-Pike mid-p for the odds ratio, and advise against Wald and Katz in small samples.

| Item | Neutral | SPSS | Stata |
|---|---|---|---|
| Percentages | row | none | none |
| Difference | Newcombe | Newcombe (SPSS CROSSTABS has none) | Wald |
| Risk ratio | Koopman | Katz | Katz |
| Odds ratio | Baptista-Pike mid-p | Woolf | exact |
| Event and compared group | last category | first category | last category |
| McNemar test | corrected | exact | exact |
| McNemar odds interval | exact | exact | exact |
| Cochran's Q success category | last | first | last |
| Mantel-Haenszel categories | last | first | last |
| Mantel-Haenszel correction | off | off | off |

Numerical effect (verified in C-035, `tests/suite/profiles.rs`): on the 2 x 2 table (2, 12 / 9, 7) the risk ratio is
0.51041667 under `neutral` and `stata`, but (2/14)/(9/16) = 0.25396825 under `spss`, which compares the first
categories; the printed intervals are Newcombe/Koopman/Baptista-Pike mid-p, Newcombe/Katz/Woolf and
Wald/Katz/conditional exact respectively. In `general.crosstabs.association` only the percentages table follows the
profile (row under `neutral`, none under `spss` and `stata`); the test statistics are identical. See `profiles.md`.

SPSS prints the Yates correction and Fisher's test for every 2 x 2 table; all profiles do so here. Stata gives V a sign in
2 x 2 tables; here phi carries it.

## Edge cases

- One category with cases: tests and measures are undefined with a reason. Fractional counts: only the exact parts are
  undefined.
- Empty cells: RR and OR are 0 or infinite. Score and exact intervals keep one finite limit; Woolf and Katz do not exist.
- All cases with the same outcome: RR, OR and their intervals are undefined; the difference keeps its interval.
- Nothing is added to the cells without the user's choice of `gart`.
- McNemar: no discordant pairs makes the chi-squared forms and the odds ratio undefined (the exact p-value is 1); fractional counts disable only the exact test.
- Cochran's Q: subjects with a missing response are excluded; if every complete subject is constant, Q is undefined.
- Mantel-Haenszel: strata with a constant margin or one case contribute nothing; the pooled ratio is undefined when both direction sums are 0, and its interval when either is.
- Kappa: the two variables must carry the same categories; kappa is undefined when all cases share one category in both variables.

## Not covered

Linear-by-linear association, gamma and tau-b: ordinal measures belong to `general.corr` and to later tasks. Weighted kappa and Fleiss' kappa are separate P3 methods. SPSS
prints the linear-by-linear test when both variables are numeric; the profile does not reproduce it.

## Published values in the tests

| Data | Values | Source |
|---|---|---|
| [15 21 45 13; 26 31 34 5; 33 17 49 20] | X2 19.18, df 6 | NIST 7.4.5 |
| [20 10 2; 16 12 4; 10 16 6] | X2 6.7780, G2 6.9844, V .1879, exact p .145 | Stata `tabulate twoway` |
| [46 83 37; 162 92 30; 139 68 43; 160 73 23] | X2 61.2877 | same |
| [11 4; 2 6] | X2 4.9597, exact .0393 and .0367, table .0334; intervals of RR and OR | SAS FREQ |
| [12 7; 5 7] | Yates p .4233 | R manual `chisq.test` |
| `csi 7 12 9 2` | RD, RR, OR with Wald, Katz and Woolf; Fisher .0212 and .0259 | Stata `epitab` |
| `cci 4 386 4 1250`, 90 percent | OR 3.238342, Woolf 1.01 to 10.40, Cornfield 1.07 to 9.83 | same |
| Nine pairs of samples | 14 intervals of the difference | Newcombe (1998), Table II |
| 7/34 and 1/34 | six intervals | Fagerland et al. (2015), Fagerland (2012), `contingencytables` |
| 36/40 and 16/80 | Koopman 2.94 to 7.15 | Koopman (1984), as cited in the documentation of `presize` |
| [[101 33] [19 47]] | corrected X2 3.25, p .07142; exact p .070394; OR 1.736842, exact CI .959090 to 3.232919 | R manual `mcnemar.test`; statsmodels 0.15 |
| [[20 8] [3 12]] | exact p .2265625 = 29/128 | direct binomial summation |
| 9 x 4 and 9 x 5 binary tables | Q 4.2 (df 3, p .2407); Q 1.2174 (df 4, p .8752) | DescTools `CochranQTest`, recorded in the statsmodels 0.15 tests |
| Five strata, [[20 14] [10 24]] and four more | OR 3.5912, corrected CMH 11.8852, CI 1.781135 to 7.240633 | DescTools `mantelhaen.test` |
| Five sparse strata | OR 7, corrected CMH 3.9286, CI 1.026713 to 47.725133 | R `mantelhaen.test` example |
| [[6 2 1] [1 5 2] [0 1 7]] | kappa .581340, SE .132616, z0 4.157060 | statsmodels 0.15 `cohens_kappa` |
| [[10 3] [5 12]] | kappa .466667, SE .160033, z0 2.579066, p .009907 | same |

NIST prints rounded expected counts, so the tests start from the counts.

### Printed values that differ from the definition

The tests use the definition in these cases. Each value was confirmed by direct summation or by a second source.

| Case | Printed | Definition | Explanation |
|---|---|---|---|
| `cci 4 386 4 1250`, exact, 90 percent | .7698467, 13.59664 | .76984429, 13.59793797 | the tail probabilities at the printed limits are .05000042 and .05001265 instead of .05 |
| `cci 11 3 106 223`, Cornfield | 26.20 | 26.19159 | Stata iterates `A = x1 -+ z / sqrt(sum 1/cell)`; the steps alternate around the solution and stop early |
| `csi 7 12 9 2`, Cornfield | .0246233, .7180882 | .0246004, .7180898 | the fifth step for the upper limit is .7180882; the rule for the lower limit is not known, because that iteration leaves the range at once |
| 7/34 and 1/34, Baptista-Pike | 98.838, 195.495 | 98.8359, 195.4921 | the authors' later documentation prints 98.8359 |
| 7/34 and 1/34, Koopman | 1.21 | 1.2209 | the authors' later documentation prints 1.2209 |
