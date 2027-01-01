# Rank tests and goodness of fit (C-107 specification)

- Status: specification completed 2026-12-25 before implementation (B.3); replaces the
  preparation draft of 2026-12-23.
- Methods, in A.8 order: `general.nonpar.mann_whitney`, `general.nonpar.wilcoxon`,
  `general.nonpar.kruskal_wallis`, `general.nonpar.friedman`,
  `general.nonpar.chi_square_goodness_of_fit` (all P1).

## Search log (2026-12-23 to 2026-12-25)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions, KW example | NIST e-Handbook 7.3.5 (Mann-Whitney), 7.4.1 (Kruskal-Wallis) | wafer data, ranks, U, z; investment data, ranks, H |
| Exact p-values, formulas | Stata manuals `[R] ranksum`, `[R] signrank` | fuel data and summaries; Pratt variance; exact caps (default `N <= 200`, available `N <= 1000` / `n <= 2000`) |
| Current conventions | R 4.7.0 manual pages `wilcox.test`, `kruskal.test`, `friedman.test`, `chisq.test` | exact below 50 with ties since 4.6/4.7; Pratt zeros since 4.7; continuity correction default; `digits.rank = 7` |
| SAS conventions | SAS `NPAR1WAY` documentation (PROC statement, options) | continuity correction applied unless `CORRECT=NO`; `HL` option with asymptotic (Moses) limits |
| SPSS conventions | Laerd Statistics guides (Kruskal-Wallis, Friedman, Wilcoxon) and secondary SPSS guides | legacy output shape (Ranks + Test Statistics, `Z`, `Asymp. Sig.`); no continuity correction; exact only with the Exact Tests add-on; zero differences excluded before ranking (Wilcoxon convention) |
| GoF and Friedman values | SciPy manuals `chisquare`, `friedmanchisquare` | uniform example (2.0, 0.849145036); tie-corrected Friedman statistic |
| Citations | Crossref batch (api.crossref.org) | Mann & Whitney 1947, Wilcoxon 1945, Kruskal & Wallis 1952, Friedman 1937, Iman & Davenport 1980, Pratt 1959, Hodges & Lehmann 1963, Bauer 1972, Kendall & Babington Smith 1939, Divine et al. 2018, Pearson 1900 (DOIs in `methods-bibliography.md`) |

Original papers were not read in full. Divine et al. (2018) is used for the interpretation of
the Mann-Whitney null hypothesis only (record verified, conclusions as reported in its title and
abstract-level descriptions).

## Shared conventions

- Ranks are average ranks. Ties are decided by exact equality of the stored values; there is no
  rounding before ranking (unlike R 4.7, which ranks `signif(x, 7)` by default). A difference of
  two computed values is zero only when it is exactly `0.0`.
- Mann-Whitney and Wilcoxon tests are two-sided; Kruskal-Wallis, Friedman and goodness of fit are
  upper-tail tests. One-sided alternatives are out of scope for P1.
- Exact p-values are conditional on the observed ranks (the permutation/randomization
  distribution, ties included). Doubling the average ranks makes them integers, so the
  distributions are counted exactly by dynamic programming over subset sums. The two-sided exact
  p-value is the probability of a value at least as far from the null mean as the observed one.
  Exact computation is skipped when a work budget (counted state updates, at most 4e7) would be
  exceeded; the exact column then carries a reason instead of a value.
- Asymptotic p-values use the exact permutation variance (tie-corrected where applicable).
  Sums over cases use `stat_math::summation`.
- Case weights are frequency weights. The rank tests refuse weighted cases (repeatable precedent:
  Stata `[R] ranksum` takes no weights; R `wilcox.test` takes none either); a set whose cases carry
  weights other than 1 in total reports a reason. Goodness of fit uses the weights as counts.
- Missing values follow the shared `missing` option (pairwise by default). Friedman uses complete
  blocks only and reports how many blocks were dropped.

### Profiles

Behavioural differences are option defaults (the engine has no R profile):

| Item | Neutral | SPSS | Stata |
|---|---|---|---|
| `exact_p` default (Mann-Whitney, Wilcoxon) | yes | no (legacy asymptotic; exact needs the add-on) | yes (manual default for `N <= 200`; here: whenever the work budget allows) |
| `continuity_correction` default | no | no | no |
| `zero_method` default (Wilcoxon) | `pratt` | `wilcoxon` (legacy dialogs exclude zero differences) | `pratt` |

For reference: SAS `NPAR1WAY` applies the continuity correction by default and R applies it unless
`correct = FALSE`; neither is a profile here, so the option defaults to off for every profile and
can be switched on by the user.

Numerical effect (verified in C-035, `tests/suite/profiles.rs`): with 12 paired differences, 3 of them zero, the
Pratt rule (`neutral`, `stata`) keeps the zeros in the ranking (variance 158.75, asymptotic p = 0.20412693, exact
p = 0.22656250), while the `spss` rule drops them (variance 71, asymptotic p = 0.17231626, no exact p). For
Mann-Whitney on untied samples of 4 and 5 with U = 4 the exact p is 24/126 = 0.19047619 under `neutral` and
`stata`; `spss` reports only the asymptotic p = 0.14164469. See `profiles.md`.

## Mann-Whitney U test

Two independent groups (first group X, second group Y), sizes `n1`, `n2`, `N = n1 + n2`.
`R1` is the rank sum of the first group in the pooled ranking.

```text
U1 = R1 - n1(n1+1)/2,   U2 = n1 n2 - U1,   E(U) = n1 n2 / 2
Var(U) = (n1 n2 / 12) [ (N+1) - sum(t^3 - t) / (N (N-1)) ] = n1 n2 s^2 / N
P(X>Y) + P(X=Y)/2 = U1 / (n1 n2)
```

The variance is the exact variance of the permutation distribution (Stata `[R] ranksum` gives the
`s^2` form). The asymptotic statistic is `z = (U1 - E(U)) / sqrt(Var(U))`, with the optional
`+- 0.5` continuity correction toward the mean.

The null hypothesis is stochastic equality, `P(X>Y) + P(X=Y)/2 = 1/2`, not equality of medians
(Divine et al. 2018). Output wording follows that reading.

The Hodges-Lehmann estimate is the median of all pairwise differences `x_i - y_j` (not the
difference of medians; Hollander & Wolfe, R `wilcox.test` details). Its interval inverts the test
(Bauer 1972): with pairwise differences `D`, `U2(d) = 2 #{D > d} + #{D = d}` for a shift `d`;
critical values come from the exact conditional distribution of `U` when it was computed,
otherwise from the normal approximation (with the continuity correction following the option).
The lower endpoint is the smallest pairwise difference whose `U2` is below the upper critical
value; the upper endpoint is the largest whose `U2` is above the lower critical value. Pairwise
differences are formed only when `n1 n2 <= 2e6`.

### Fixtures

NIST 7.3.5 wafers (data and ranks printed): A `.55 .67 .43 .51 .48 .60 .71 .53 .44 .65 .75`,
B `.49 .68 .59 .72 .67 .77 .65 .48 .62 .75 .59`. Rank sums 106 and 147, `U1 = 40`, `E = 60.5`,
tie correction `sum(t^3-t) = 30` (five tied pairs), `Var = 231.261905`, tie-corrected
`z = -1.348037` (NIST prints the uncorrected `z = -1.346` from `sigma = 15.23`),
asymptotic `p = 0.177646`, exact `p = 131628/705432 = 0.186592` (enumerated over the
`C(22,11)` assignments of the observed ranks), `P = 40/121`, Hodges-Lehmann `-0.06`, exact
95% interval `[-0.16, 0.03]` (the normal-approximation interval without correction gives the
same endpoints here; with correction `[-0.17, 0.03]`).

Stata `[R] ranksum` prints a second summary (fuel data, different cars: rank sums 128/172,
variance 295.96, `z = -1.279`, `p = 0.2010`, exact `p = 0.2117`) but not the raw values, so it
cannot be a data-level fixture; its z/p pair is consistent with the printed variance
(`-22/sqrt(295.96) = -1.2788`) and is used only as a prose cross-check.

## Wilcoxon signed-rank test

Paired measurements; differences `d_j = first - second`. Ranks of `|d_j|` are average ranks;
`T+` is the sum of the ranks of the positive differences.

- Pratt (1959): rank all absolute differences including the zeros, then drop the zero ranks.
  `E(T+) = sum r_j / 2` and `Var(T+) = sum r_j^2 / 4` over the non-zero differences
  (Stata `[R] signrank` formulas; R since 4.7).
- Wilcoxon: drop the zero differences first, then rank (Stata's formulas reduce to this with
  `n` replaced by the number of non-zero differences; SPSS legacy dialogs; R before 4.7).

The rules agree when there are no zero differences. The output states the rule in a table note
and reports the number of zero differences. The exact distribution flips the signs of the
non-zero differences (Stata's randomization distribution); zero differences contribute 0 under
both rules, but their ranks under Pratt still enter `T+` through the ranking of the others.

The Hodges-Lehmann estimate is the median of the Walsh averages `(d_i + d_j)/2`, `i <= j`, over
the non-zero differences (the pseudomedian). The interval uses the same order-statistic
construction as for Mann-Whitney, with the averages and critical values from the chosen rule's
`T+` distribution; Walsh averages are formed only when their count is at most 2e6. Under the
Wilcoxon rule this is exact test inversion; under Pratt the critical values are Pratt's while
the averages exclude the zeros, which is the construction implementations use in this case.

### Fixtures

Stata `[R] signrank` fuel example. Pairs (without, with): (20,24), (23,25), (21,21), (25,22),
(18,23), (17,18), (18,16), (24,28), (20,24), (24,27), (24,23), (19,23) — one zero difference.

Pratt: `T+ = 13.5`, `T- = 63.5`, `E = 38.5`, `Var = 160.625` (manual prints 162.50 unadjusted,
-1.62 ties, -0.25 zeros, 160.62 adjusted), `z = -1.973`, `p = 0.0485`, exact `p = 98/2048 =
0.0479`, pseudomedian `-2`, 95% interval `[-4.5, -0.5]`.

Wilcoxon rule on the same data: `T+ = 10.5`, `E = 33`, `Var = 124.875`, `z = -2.0135`,
`p = 0.0441`, pseudomedian `-2`, 95% interval `[-3.5, -0.5]`.

Disclosure: as extracted from the manual PDF, the data table reads (18,17) in row 7; with +1
there (and +1 in row 11) Pratt gives `T+ = 12.5`, `z = -2.0531`, exact `p = 0.0469`, which
contradicts every printed summary value. With exactly one of the two +1 differences equal to
+2, all printed values are reproduced exactly, including the exact count 98/2048 and the
drop-zero values `z = -2.0135`, `p = 0.0441`. The extracted table therefore misreads one digit;
the tests use the reading that reproduces the manual's output.

## Kruskal-Wallis test

`k` independent groups, sizes `n_i`, total `N`, pooled average ranks, group rank sums `R_i`.

```text
H = [ 12/(N(N+1)) sum R_i^2/n_i - 3(N+1) ] / [ 1 - sum(t^3-t)/(N^3-N) ]   ~ chi2(k-1)
epsilon^2 = H / (N - 1)
```

Two groups are allowed (`H` is then the square of the Mann-Whitney z without correction).
Only the asymptotic chi-square p-value is computed in P1 (the SPSS/R default); exact or Monte
Carlo Kruskal-Wallis p-values are out of scope.

### Fixtures

NIST 7.4.1 investment firms: A `4.2 4.6 3.9 4.0`, B `3.3 2.4 2.6 3.8 2.8`, C `1.9 2.4 2.1 2.7
1.8`, D `3.5 3.1 3.7 4.1 4.4`. Rank sums 65, 41.5, 17.5, 66; uncorrected `H = 13.678` (NIST
prints 13.678; exact value 13.678421); one tied pair (2.4) gives corrected `H = 13.690430`,
`df = 3`, `p = 0.003358`, `epsilon^2 = 0.760579`.

## Friedman test

`n` complete blocks, `k` treatments, one observation per block-treatment cell. Ranks are within
blocks (average ranks for ties), `R_j` the rank sums.

```text
Q = [ 12/(n k (k+1)) sum R_j^2 - 3 n (k+1) ] / [ 1 - sum(t^3-t) / (n (k^3-k)) ]  ~ chi2(k-1)
F = (n-1) Q / ( n(k-1) - Q ),  df (k-1, (k-1)(n-1))                          (Iman & Davenport 1980)
W = Q / ( n (k-1) )                                                          (Kendall's W)
```

The chi-square form is the headline statistic (SPSS, R, SciPy); the F form (better calibrated
at small `n`) and W are always shown. The exact p-value counts within-block permutations of the
observed values: a dynamic program over doubled rank-sum vectors accumulates, per block, all
`k!` assignments of its items to treatments (tied items give identical vectors and are counted
with their multiplicity). It is the fraction of assignments with `sum R_j^2` at least the
observed one (the tie correction is constant across permutations). It is computed only while
the work budget allows; the DP state count is checked after every block.

Blocks that are incomplete (a treatment missing or duplicated) are dropped and counted.
Marginal (unreplicated) layouts only; replicated cells are out of scope.

### Fixtures

Hollander & Wolfe (1973, p. 140) rounding times, as printed in the R `friedman.test` manual:
22 players x 3 methods (Round Out, Narrow Angle, Wide Angle). The matrix is reproduced in the
test file. Rank sums 53, 47, 32; four blocks contain a tie (`sum(t^3-t) = 24` over blocks);
uncorrected `Q = 10.636364`, correction `0.954545`, `Q = 11.142857`, `df = 2`,
`p(chi2) = 0.003805`, `F = 7.121739` on (2, 42), `p(F) = 0.002171`, `W = 0.253247`, exact
`p = 0.003150`. These values are computed from the printed data (SciPy's `friedmanchisquare`
agrees on the statistic and chi-square p-value); the R manual prints no numbers.

## Chi-square goodness of fit

Categories are the declared levels of one variable, in dataset order. Observed counts `O_i`
(case weights are frequencies), expected counts `E_i = N p_i`.

```text
X2 = sum (O_i - E_i)^2 / E_i,   df = k - 1 - m
```

`m` is the number of estimated parameters (option `estimated_parameters`, default 0; only
efficiently estimated parameters reduce df this way — SciPy `chisquare` notes the same
convention). Probabilities come from the `probabilities` text option (comma-separated, in
category order; empty means equal). If they do not sum to 1 within `1e-8`, or any is negative,
the test does not run unless `rescale_probabilities` is on, in which case they are normalized
(R `chisq.test` `rescale.p` behaviour). No Monte Carlo p-value in P1 (R's `simulate.p.value`
is recorded as a possible later addition); when the smallest expected count is below 5 the
result carries a warning that the chi-square approximation may be poor, but the test still runs
(R documents the same case with expected count 1.86).

### Fixtures

R `chisq.test` churn example: counts `89 37 30 28 2`, probabilities `.40 .20 .20 .19 .01`.
Expected counts `74.4, 37.2, 37.2, 35.34, 1.86` (the last is printed in the R manual),
`X2 = 5.794709`, `df = 4`, `p = 0.215013`. With probabilities `40 20 20 15 5` and rescaling,
expected counts are `74.4, 37.2, 37.2, 27.9, 9.3` and `X2 = 9.990143`. Uniform example from the
SciPy manual: counts `16 18 16 14 12 12`, `X2 = 2.0`, `p = 0.849145036` (printed).

## Output design

- Mann-Whitney and Kruskal-Wallis reuse the shared cases/groups tables and box plots of the
  comparison framework, and add a `ranks` table (group, N, rank sum, mean rank) and a `tests`
  table. Mann-Whitney columns: U (first group), expected U, variance, z, asymptotic p, exact p,
  probability of superiority, Hodges-Lehmann estimate and its interval. Kruskal-Wallis columns:
  H, df, p, epsilon-squared.
- Wilcoxon mirrors the paired t-test layout: cases table, a signed-ranks table (positive,
  negative, zero counts and rank sums, in the spirit of Stata's summary), and a tests table
  (T+, expected, variance, z, asymptotic p, exact p, pseudomedian and its interval), plus box
  plots of the two measurements when the shared gates allow.
- Friedman: cases table (complete and dropped blocks), ranks table (treatment, rank sum, mean
  rank), tests table (Q, df, chi-square p, F, df1, df2, F p, W, exact p), box plots by treatment
  under the shared gates.
- Goodness of fit: cases table (N, missing), categories table (category, observed, expected,
  difference, contribution, Pearson residual), tests table (X2, df, p).
- A statistic that cannot be computed carries a bilingual reason in its cell (the shared
  `Cell::Undefined` mechanism), never a silent blank.

## Edge cases

- Mann-Whitney: fewer than two non-empty groups, or more than two declared groups (validation
  caps the group variable at 2 levels), weighted cases. All values tied: rank sums, U and the
  probability (1/2) are shown; z, p-values and the interval carry the reason (zero variance).
- Wilcoxon: all differences zero (no test; pseudomedian undefined); a single non-zero difference
  is testable. The zero count is always reported.
- Kruskal-Wallis: fewer than two non-empty groups; all values tied (correction factor 0).
- Friedman: fewer than two treatments or two complete blocks; every block fully tied
  (correction factor 0); `Q = n (k-1)` (perfect agreement, W = 1): F is infinite, its p-value
  carries a reason; the exact p-value is `1/(k!)^n` when computed.
- Goodness of fit: fewer than two categories; `df < 1` after estimated parameters; an expected
  count of 0 with a positive observed count (statistic undefined, reason shown); probabilities
  of the wrong length, negative, or not summing to 1 without rescaling (validation errors).


## P2 additions (C-209)

Six further methods, in A.8 order: `general.nonpar.sign_test`, `mood_median`,
`jonckheere_terpstra`, `runs_test`, `ks_two_sample`, `ks_one_sample`. The shared conventions
above continue to apply (average ranks, exact equality for ties, weighted rank sets refused,
missing values by the shared option). New verified DOIs: Mood (1954)
`10.1214/aoms/1177728719`; Jonckheere (1954) `10.1093/biomet/41.1-2.133`; Terpstra (1952)
`10.1016/s1385-7258(52)50043-x`; Wald & Wolfowitz (1940) `10.1214/aoms/1177731909`; Massey
(1951) `10.1080/01621459.1951.10500769`. Siegel (1956) is cited for the sign test without a
DOI, following the Cohen (1988) precedent.

### Sign test

Paired mode mirrors the Wilcoxon slots (`first`, `second`): with a second variable the
differences are first minus second; without one, each first variable is compared with the
`test_value` option (default 0). Zero differences are counted and reported but excluded from
the binomial count `n`; with `k` positive differences the exact p-value under the
`alternative` option is `P(X >= k)` (greater), `P(X <= k)` (less), or twice the smaller tail
capped at 1 (two-sided), for `X ~ Binomial(n, 1/2)` — the distance-based and doubled-tail
conventions coincide by symmetry. The estimate is the sample median of all differences
(including zeros) with the sign interval from the binomial tails: with
`c = max{k : P(X <= k) <= alpha/2}` over `Binomial(n_all, 1/2)`, the interval is the pair of
order statistics at positions `c+1` and `n_all - c` (the extremes when no `c` qualifies).
Anchor (SciPy 1.17 `binomtest` agrees): differences `[3,-1,2,5,-2,7,1,4,0,6]` give 7 positive,
2 negative, 1 zero; two-sided p = 0.1796875, greater p = 0.08984375; median 2.5, 95% interval
[-1, 6].

### Mood's median test

For `k >= 2` independent groups the grand median of the pooled values splits each group into
values above it and values at or below it ("below" ties, as in SciPy's `median_test`). The
statistic is Pearson's chi-squared of the 2-by-k table on `k-1` degrees of freedom, without
Yates' correction (SciPy's `correction=False`; stated here because the 2-group value differs).
Anchors (SciPy 1.17 `median_test`, `correction=False`): groups `[1,3,4,6,9,12]` and
`[2,5,7,8,10,15,20]` give table `[[2,4],[4,3]]`, grand median 7, chi2 = 0.736961, p =
0.390636; the three groups `[1,2,9,20]`, `[3,4,5,6,25]`, `[7,8,10,11,12,30]` give
`[[2,1,4],[2,4,2]]`, median 8, chi2 = 2.410714, p = 0.299585.

### Jonckheere-Terpstra test

The groups are ordered as they occur. With `U_ij = #{a in i, b in j : a < b} + (1/2) #{a = b}`
for `i < j`, the statistic is `J = sum_ij U_ij`, with `E[J] = (N^2 - sum n_i^2)/4`. The
variance is the exact permutation variance conditional on the pooled values (ties included).
It is computed by decomposing `J` over ordered item pairs and collecting the seven covariance
classes (identical, reversed, share-first, share-second, two chain orders, disjoint); the
coefficients are the group-size probabilities
`Theta = sum_{i<j} n_i n_j / (N(N-1))`, `Theta2a`, `Theta2b`, `Theta3`, `Theta4` (for disjoint
pairs, the conditional factor `((N-2)^2 - sum n_i^2 + 2 n_i + 2 n_j - 2) / (2 (N-2)(N-3))`
summed over group pairs), and the item sums reduce to one pass over the distinct pooled
values with their below/equal/above counts. This derived variance was verified against brute
force permutation enumeration on 15 small cases (with and without ties, 2 to 4 groups), where
textbook tie-correction formulas in secondary sources disagreed with the enumeration. The
standardised statistic is judged by the normal distribution; the `alternative` option
(two-sided default, `greater` = increasing trend, `less` = decreasing) selects the tail.
Anchors: groups `[1,3,4]`, `[2,5,6]`, `[7,8,9]` give J = 25, E = 13.5, Var = 20.25, z =
2.555556, two-sided p = 0.010602; the tied groups `[1,2,2]`, `[2,3]`, `[3,4,4,5]` give J =
24.5, E = 13, Var = 18.607143, z = 2.665987, two-sided p = 0.007676.

### Runs test

The sequence of a variable (in case order, within each split group) is dichotomised by the
`split` option: at the median (default), the mean, or the `test_value` option. Values equal
to the cut are dropped and reported in the count. With `R` runs and `n1`, `n2` values on the
two sides, `E[R] = 2 n1 n2/(n1+n2) + 1` and
`Var[R] = 2 n1 n2 (2 n1 n2 - n1 - n2) / ((n1+n2)^2 (n1+n2-1))`. When the state count of the
forward probability recursion over `(a, b, last, R)` fits the shared work budget, the exact
p-value is reported: the doubled smaller tail of the exact runs distribution (the
arrangement count, conditional on `n1` and `n2`). Otherwise the asymptotic p-value uses `z`
with the continuity correction toward the mean. The table states which basis each p-value
has. Anchors: the sequence `1,1,0,1,0,0,1,1,1,0` dichotomised at its median has R = 6,
n1 = 6, n2 = 4, E = 5.8, Var = 2.026667, exact p = 1 (doubled smaller tail 1.19 capped),
asymptotic z = -0.210732 (p = 0.833097); the alternating sequence of twelve has R = 12,
n1 = n2 = 6, exact p = 0.004329 (`4/924`), asymptotic z = 2.724885 (p = 0.006432). Both exact
values were recomputed by integer enumeration (`math.comb` over the arrangement counts).

### Kolmogorov-Smirnov tests

The Kolmogorov survival function `Q(lambda)` is evaluated by its two classical series
(`2 sum (-1)^(k-1) exp(-2 k^2 lambda^2)` for `lambda >= 1`, and
`1 - sqrt(2 pi)/lambda sum_j exp(-(2j+1)^2 pi^2 / (8 lambda^2))` below), matching SciPy's
`special.kolmogorov` to machine precision on a grid.

One sample: `D+`, `D-` and `D` against the hypothesised distribution chosen by the
`distribution` option — normal (`mean`, `sd`), uniform (`location`, `scale`), or exponential
(`location`, `scale`) — with the asymptotic p-value `Q(sqrt(n) D)`, matching SciPy's
`kstest(..., method='asymp')` exactly. Anchor: `[-1.5,-0.4,0.2,0.9,1.4,2.2,-0.9,0.5]` against
the standard normal gives D+ = 0.065940, D- = 0.204260, p = 0.892322.

Two samples: exactly two groups are required. The asymptotic p-value is `Q(sqrt(ne) D)` with
`ne = n1 n2/(n1+n2)`. The exact p-value is conditional on the pooled values: distinct pooled
values are processed in increasing order, the split of each tie group between the samples is
hypergeometric, and a dynamic program over the cumulative counts `(i, j)` keeps only states
with `|i n2 - j n1| < Dnum`, where `Dnum = D n1 n2` is an integer; the exact p-value is one
minus the surviving probability. It is skipped (with a reason) over the work budget. Without
ties this reproduces SciPy's `ks_2samp(..., method='exact')`; with ties it is the correct
conditional permutation value, where SciPy's exact method (which assumes no ties) differs.
Anchors: `[1.2,2.5,3.1,4.0,5.5,7.9]` against `[0.5,1.8,4.4,6.2,8.8,9.9,11.0]` gives D =
0.428571, exact p = 0.433566 (SciPy exact and brute-force enumeration agree), asymptotic p =
0.593080; the tied samples `[1,2,2,5]` and `[2,2,3,4,6]` give D = 0.35, exact conditional p =
86/126 = 0.682540 (brute-force enumeration of the 126 assignments), asymptotic p = 0.948308.

## References

Bibliography entries (all DOI-verified 2026-12-25, see `docs/research/methods-bibliography.md`,
section C-107/C-108): Mann & Whitney (1947), Wilcoxon (1945), Kruskal & Wallis (1952),
Friedman (1937), Iman & Davenport (1980), Kendall & Babington Smith (1939), Pratt (1959),
Hodges & Lehmann (1963), Bauer (1972), Divine et al. (2018), Pearson (1900), Siegel (1956),
Mood (1954), Jonckheere (1954), Terpstra (1952), Wald & Wolfowitz (1940), Massey (1951) (C-209).
