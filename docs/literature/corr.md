# Correlation (C-108 specification)

- Status: specification completed 2026-12-25 before implementation (B.3); replaces the
  preparation draft of 2026-12-23.
- Methods, in A.8 order: `general.corr.pearson`, `general.corr.spearman`,
  `general.corr.kendall_tau_b`, `general.corr.partial` (all P1).

## Search log (2026-12-23 and 2026-12-25)

| Purpose | Source opened | Verified |
|---|---|---|
| Pearson definition, t test, `pwcorr` values | Stata manual `[R] correlate` | product-moment formula; census and automobile matrices (n = 74/69); two-sided t p-values |
| Partial correlation | Stata manual `[R] pcorr` | automobile example (price on mpg, weight, foreign); `t / sqrt(t^2 + df)` form; df = n - k |
| Spearman definition, moments, exact values | Stata manual `[R] spearman` | Pearson on average ranks; permutation moments of `T = sum x_i y_i`; four-parameter beta p-values; enumeration example n = 11 and Monte Carlo example n = 22 |
| Kendall definition, variance, continuity correction | Stata manual `[R] spearman` (ktau part) | tau-a, tau-b with tie counts U, V; tie-corrected Var(S) (Kendall & Gibbons); `z = (\|S\| - 1)/sqrt(Var S)` |
| Exact rules, tuna example | R manual `cor.test` | Kendall exact only below 50 untied cases; normal approximation otherwise, no correction by default; Hollander-Wolfe tuna data with exact p 0.05972 (greater) and large-sample p 0.04765 (greater) |
| Printed examples | SciPy manuals `spearmanr`, `kendalltau` | Spearman 0.8207826816681233 for (1 2 3 4 5, 5 6 7 8 7); tied Kendall example -0.47140452079103173 with p 0.2827454599327748 |
| Kendall variance under ties (cross-check) | SAS `FREQ` measures of association documentation (search extract) | tau-b ASE formulas of Brown & Benedetti (1977); the SAS `CORR` manual itself could not be fetched and is not relied on |
| SPSS conventions | secondary SPSS guides (spss-tutorials Kendall page) | legacy dialogs print asymptotic significance for tau-b; primary SPSS manuals were not opened, so the SPSS profile only selects the t/normal approximations with exact p-values off |
| Intervals for rank correlations | Bonett & Wright (2000), Ruscio (2008), Bishara & Hittner (2016) records; Fieller, Hartley & Pearson (1957) record | Fisher-z variances and stated ranges listed below |
| Citations | Crossref records | Spearman (1904), Kendall (1938), Knight (1966), Fieller et al. (1957), Best & Roberts (1975), Bonett & Wright (2000), Ruscio (2008), Bishara & Hittner (2016), Pearson (1900); DOIs in `methods-bibliography.md` |
| Automobile data | machine-readable transcription (github.com/jmxpearson/duke-julia-ssri-2016, `auto.csv`) | every printed Stata summary used below was reproduced from it: describe means/SDs of price, mpg, gear_ratio; the `[R] correlate` matrix; the `[R] pcorr` partials. One extracted `pwcorr` cell (mpg-rep78, 0.3739) disagrees with the definition value on this verified data (0.402340) and is excluded from the fixtures; it is an extraction artefact, since the other eight matrix cells and both rep78 p-values match |

Prototype computations (Python/SciPy) were used only to check readings of printed values; they
are not evidence and are not committed.

## Shared conventions

- All four methods test the two-sided alternative of no (partial) correlation. One-sided
  alternatives are out of scope for P1, as in C-107.
- Bivariate methods take variable pairs through the `first`/`second` roles (the first `first`
  with the first `second`, and so on), like the paired t test. The partial method adds a
  `controls` role with at least one numeric variable, shared by all pairs. A variable paired
  with itself, or used as its own control, is a validation error.
- Missing values follow the shared `missing` option (pairwise deletion by default, as in
  Stata `pwcorr`). The partial method always uses complete cases for all involved variables
  and therefore offers no `missing` option.
- Case weights are not supported by any of the four methods: a set whose cases carry weights
  other than 1 in total reports a reason in every cell (precedent: the rank tests of C-107;
  neither R nor SciPy weights these tests, and weighted Pearson t-tests disagree on degrees
  of freedom). Frequencies can be expanded by the user instead.
- Ranks are average ranks; ties are decided by exact equality of the stored values (shared
  convention of C-107). Spearman's rho is Pearson's r on the average ranks; the shortcut
  `1 - 6 sum d^2 / (n^3 - n)` is wrong with ties and is never used.
- Exact p-values are conditional on the observed ranks (the permutation distribution). The
  two-sided exact p-value is the probability of a statistic at least as far from its null
  mean as the observed one. Exact computation is skipped when a work budget (counted state
  updates, at most 4e7, shared with C-107) would be exceeded.
- Sums over cases use `stat_math::summation`.
- There are no charts in P1: the report contract has no scatter-plot kind yet, and marginal
  box plots do not display association.

### Profiles

Behavioural differences are option defaults (the engine has no R profile):

| Item | Neutral | SPSS | Stata |
|---|---|---|---|
| `exact_p` default (Spearman, Kendall) | yes | no (legacy asymptotic output) | no (`spearman` defaults to the beta approximation; `ktau` has no exact option) |
| `approximation` default (Spearman) | `t` | `t` | `beta` (Stata's four-parameter beta fit) |
| `continuity_correction` default (Kendall) | no | no | yes (Stata `ktau` formula) |

Numerical effect (verified in C-035, `tests/suite/profiles.rs`): for Spearman rho = 0.54545455 the headline p is
0.07080647 (exact permutation, `neutral`), 0.06661188 (t approximation, `spss`) and 0.06772490 (Stata moment-beta,
`stata`). For Kendall tau-b on tied data (S = 21, tau-b = 0.33096526, Var(S) = 207) z is 1.45960090 without the
correction and 1.39009609 with it (p = 0.14439979 against 0.16449970); the exact distribution is unavailable with ties
under every profile. See `profiles.md`.

## Pearson correlation

For complete pairs `x_i, y_i`, with sums formed from centred data:

```text
r = Sxy / sqrt(Sxx Syy),   t = r sqrt(df / (1 - r^2)),   df = n - 2
1 - r^2 is computed as (1 - r)(1 + r)
95% interval: tanh( atanh(r) +- z / sqrt(n - 3) )          (Fisher z)
```

The interval needs `n >= 4` complete pairs (R `cor.test` computes it only from four pairs).
At `|r| = 1` the t statistic is infinite, p is 0, and the interval collapses to the point.

### Fixtures

Stata `[R] correlate` / `[R] pwcorr` on the automobile data (verified transcription above):
price-mpg `r = -0.4686` (more precisely -0.468597), price-weight `0.5386`, mpg-weight
`-0.8072`, price-foreign `0.0487` with `p = 0.6802`, mpg-foreign `0.3934` with `p = 0.0005`,
weight-foreign `-0.5928`; pairwise with rep78 (n = 69): price-rep78 `0.0066` with
`p = 0.9574`, foreign-rep78 `0.5922`. Tuna data (Hollander & Wolfe, printed in the R manual):
`r = 0.571182` computed from the printed data.

## Spearman rank correlation

`rho` is Pearson's r of the average ranks. Three p-value routes exist:

- t approximation with `df = n - 2` (R outside AS 89; SciPy). SciPy warns that it is accurate
  only above about 500 cases, so it is never the silent choice at small n when exact counts
  are feasible.
- Stata's four-parameter beta fit to the first four moments of `T = sum x_i y_i` over the
  permutation distribution (Lord 1965; Hanson 1991), with centred ranks. With power sums
  `a_k = sum x_i^k`, `b_k = sum y_i^k` and zero means, the manual's equations (Stuart, Ord &
  Arnold 1999) reduce to

```text
E(T) = 0,  E(T^2) = a2 b2 / (n - 1)
E(T^3) = n a3 b3 / ((n - 1)(n - 2))
E(T^4) = a4 b4 / n + 4 a4 b4 / (n (n - 1))
       + 3 (a2^2 - a4)(b2^2 - b4) / (n (n - 1))
       + 24 (a4 - a2^2/2)(b4 - b2^2/2) / (n (n - 1)(n - 2))
       + 9 (a2^2 - 2 a4)(b2^2 - 2 b4) / (n (n - 1)(n - 2)(n - 3))
```

  (the `3` collects the manual's `12` term with its two `1/2` factors). Skewness `g3` and
  `g4` of T give the manual's parameters `r`, `d`, `a`, `b`, the domain `[l, u]`, the scaled
  value `s`, and `p = min(1, 2 min(p_lower, p_upper))` from the beta CDF. If the fit is
  degenerate (`d <= 0`, non-positive shapes, or `s` outside [0, 1] after clamping), the
  engine falls back to the t approximation and the method column says so.

- Exact permutation distribution, ties included. Counting assignments of one rank vector to
  the other by subset dynamic programming over doubled ranks (integers; every assignment
  counted with its multiplicity, which leaves all proportions unchanged when ranks tie).
  Computed only for `n <= 12` within the work budget; otherwise the approximation is used
  and the exact cell carries a reason.

The displayed `p` is the exact value when it was computed, otherwise the approximation
selected by the `approximation` option. The `t` and `df` columns always belong to the t
approximation and are labelled as such in a table note; the method column names the route
behind `p` for each pair.

Interval on the Fisher z scale with the Bonett-Wright variance `(1 + rho^2/2) / (n - 3)`,
stated for `|rho| < 0.95` (Fieller, Hartley & Pearson's `1.06 / (n - 3)` is not the default).
Outside that range, or when `n <= 3`, a seeded percentile bootstrap interval (2000 resamples
of the pairs, streams derived from the run seed) replaces it, following Ruscio (2008) and
Bishara & Hittner (2016) on bootstrap intervals for rank correlations.

### Fixtures

- SciPy manual: (1 2 3 4 5, 5 6 7 8 7) gives `rho = 0.8207826816681233`.
- Tuna data: `rho = 0.6`; t approximation `p = 0.0876` (two-sided, from the definition);
  exact permutation `p = 35126/362880 = 0.0968` (enumerated from the definition).
- Stata `[R] spearman` automobile examples: foreign cars only (n = 22),
  `rho = 0.4880642`, approximate `Prob = 0.0222` (beta fit; computed 0.022188);
  foreign cars with mpg <= 24 (n = 11), `rho = 0.5636`, approximate `Prob = 0.0722`
  (computed 0.072173), exact enumerated `p = 0.0747` (subset DP counting multiplicity:
  0.0746801, which rounds to the printed value; Stata enumerates distinct permutations).

## Kendall tau-b

`S = C - D` over all pairs, `N = n(n-1)/2`, and `U`, `V` the numbers of pairs tied only in x,
only in y (pairs tied in both count in neither denominator factor):

```text
tau_a = S / N,   tau_b = S / sqrt((N - U)(N - V))
Var(S) = [ n(n-1)(2n+5) - sum u(u-1)(2u+5) - sum v(v-1)(2v+5) ] / 18
       + [ sum u(u-1)(u-2) ][ sum v(v-1)(v-2) ] / ( 9 n(n-1)(n-2) )
       + [ sum u(u-1) ][ sum v(v-1) ] / ( 2 n(n-1) )
z = (|S| - c) / sqrt(Var(S)),  c = 1 with continuity correction, else 0
```

Counting uses Knight's (1966) merge sort, `O(n log n)`: pairs sorted by (x, y); discordant
pairs are the strict inversions of the y sequence (pairs tied in x have y ascending and never
count), and `S = (N - U - T_y) - 2D` where `T_y` counts pairs tied in y but not in x, obtained
from the y-tie and joint-tie group sizes. Counts are 64-bit integers (`N` exceeds 32 bits at
`n = 92,683`).

The exact distribution (Mahonian inversion counts, dynamic programming) is used when there
are no ties and `n <= 50`, as in R and SciPy; with ties every package falls back to the
normal approximation, and so does this engine. The displayed `p` is the exact value when
computed, otherwise the normal value; the `p_exact` column mirrors C-107 (value or reason).

Interval on the Fisher z scale with variance `0.437 / (n - 4)` (Bonett & Wright 2000),
stated for `|tau| < 0.8`; outside that range, or when `n <= 4`, the seeded percentile
bootstrap interval described for Spearman replaces it.

### Fixtures

- Tuna data (no ties): `S = 16`, `tau_b = 0.444444`, `Var(S) = 92`. Two-sided exact
  `p = 0.119439` (twice R's printed greater-tail 0.05972; SciPy's exact test agrees);
  normal without correction `p = 0.095293` (twice R's printed 0.04765); with the Stata
  correction `p = 0.117851` (from the definition).
- SciPy manual tied example: x = (12 2 1 12 2), y = (1 4 7 1 0) gives
  `tau_b = -0.47140452079103173`, `S = -4`, `Var(S) = 13.866667`, asymptotic
  `p = 0.2827454599327748` (the manual's printed value, no correction), `0.420457` with
  the continuity correction (from the definition).

## Partial correlation

The correlation of the residuals of `first` and `second` after least-squares regression on
`[1, controls]` (QR factorisation, `stat_linalg::least_squares`; the correlation matrix is
never inverted). With `g` the number of linearly independent controls beyond the constant
(the design rank minus one):

```text
t = r sqrt(df / (1 - r^2)),   df = n - 2 - g        (two-sided p from t)
Fisher z variance 1 / (n - g - 3)
g = 1 identity (test only):  r_xy.z = (r_xy - r_xz r_yz) / sqrt((1 - r_xz^2)(1 - r_yz^2))
```

This is the quantity Stata `pcorr` reports through `t / sqrt(t^2 + n - k)`. If a control
explains a variable completely, its residual is zero and the coefficient is undefined (a
reason is shown, not a rounding artefact). Collinear controls lower the effective `g`; the
cases table states the controls actually used.

### Fixtures

Stata `[R] pcorr` automobile example, price against mpg, weight and foreign (n = 74,
df = 70): mpg partial `0.0352` with significance `0.7693` (computed 0.035170, p 0.769294),
weight `0.5488` (computed 0.548826), foreign `0.5402` (computed 0.540161).

## Output design

- Bivariate methods mirror the paired t test: a `cases` table (pair, N, missing), a
  `statistics` table (variable, mean, SD on the same cases), and a `tests` table.
  Pearson columns: r, interval, t, df, p. Spearman columns: rho, interval, t, df, p,
  exact p, method. Kendall columns: tau-b, interval, z, p, exact p, method.
- Partial: `cases` table (pair, controls, N, missing), `statistics` for every involved
  variable, `tests` table with r, interval, t, df, p.
- A statistic that cannot be computed carries a bilingual reason in its cell (the shared
  `Cell::Undefined` mechanism), never a silent blank. The method column uses words:
  "permutasi eksak"/"exact permutation", "aproksimasi t"/"t approximation",
  "aproksimasi beta momen Stata"/"Stata moment-beta approximation",
  "aproksimasi normal"/"normal approximation", with a "(koreksi kontinuitas)"/
  "(continuity correction)" suffix on Kendall rows when the correction is on.

## Edge cases

- Fewer than two complete pairs: every statistic carries the reason (no coefficient, no test).
- A constant variable (or all ranks tied): coefficient and test undefined, with the constant
  reason; the cases table still reports N.
- Pearson/Spearman/partial interval unavailable (`n < 4`, `n <= 3`, `n - g - 3 < 1`
  respectively): the interval cells carry a reason; the test still runs where df allows.
  Partial with `df < 1`: t and p carry a reason while r is still shown.
- Kendall with every pair tied in one variable: tau-b undefined (zero denominator), reason
  shown. Exact p with ties: reason shown (the exact distribution is for untied data).
- Spearman exact beyond `n = 12` or the work budget: reason shown, approximation used.
- Beta fit degenerate: fallback to the t approximation (method column) rather than an error.
- Bootstrap interval with fewer than 100 finite replicates: reason shown instead of bounds.
- Weighted cases: reason in every cell (see shared conventions).
- More than one pair with completely different missing patterns under listwise deletion: the
  shared completeness rule of the paired methods applies (complete on all involved variables).

## P2 additions (C-210)

### Semipartial correlation

Only `second` is residualized on `[1, controls]`; `r_s = corr(first, residuals)`. With
`g` the effective number of controls (design rank minus one):

```text
t = r sqrt(df / (1 - r^2)),   df = n - 2 - g        Fisher z variance 1 / (n - g - 3)
g = 1 identity:  r_s = (r_xy - r_xz r_yz) / sqrt(1 - r_yz^2)
```

If the controls explain `second` completely, the coefficient is undefined with a reason.
Fixture (pattern data, n = 16, one control): r = 0.659187, t = 3.160633 on 13 df,
p = 0.007516, 95% Fisher interval [0.221831, 0.875734]; recomputed independently with
SciPy 1.17.1 (OLS residuals of the outcome on the control).

### Point-biserial correlation

Pearson's r of the continuous `first` variable with the dichotomous `second` variable
(exactly two distinct values, graded in increasing order); the t statistic and df equal
those of the pooled two-sample t test, and the Fisher interval matches Pearson's. The
`groups` table gives each level its N, mean and SD. Fixture (n = 12): r = 0.824060,
t = 4.599986 on 10 df, p = 0.000980, group means 4.6 and 5.725; SciPy 1.17.1
`pointbiserialr` recomputation.

### Polychoric and tetrachoric correlation

Two-step maximum likelihood (Olsson 1979) on the complete-case contingency table: the
thresholds of each margin come from the cumulative proportions through the inverse
normal, then the latent correlation rho maximizes the profile likelihood of the
bivariate-normal rectangle probabilities. Rectangle probabilities use the conditional
representation integrated by 16-point Gauss-Legendre panels of width at most 0.25 from
-8.5 (mass beyond is below 1e-16); validated against SciPy's multivariate-normal CDF to
2e-16. The maximizer is found by golden-section search on (-0.999, 0.999); the standard
error comes from the observed information (central second difference, step 1e-4) of the
profile likelihood, and the interval is Wald on the rho scale clipped to [-1, 1]. Empty
cells contribute nothing. At most 20 categories per variable. Fixtures: the 4x3 table
[[10,5,2],[7,12,6],[3,9,11],[2,5,9]] gives rho = 0.489101, SE = 0.101207,
loglik = -191.474016; the 2x2 table [[20,5],[8,17]] gives tetrachoric rho = 0.692420,
SE = 0.140700 (independent SciPy 1.17.1 recomputation by adaptive quadrature and bounded
optimization; agreement rho to 2e-8, SE to 1e-6 relative).

### Intraclass correlation

The subjects-by-raters table is wide: one row per subject, one column per rater variable,
complete cases only. From the two-way decomposition (MSB between subjects, MSJ between
raters, MSE residual, MSW within subjects of the one-way decomposition), the six forms
(Shrout & Fleiss 1979) are

```text
ICC(1,1) = (MSB - MSW) / (MSB + (k-1) MSW)          ICC(1,k) = (MSB - MSW) / MSB
ICC(A,1) = (MSB - MSE) / (MSB + (k-1) MSE + (k/n)(MSJ - MSE))
ICC(C,1) = (MSB - MSE) / (MSB + (k-1) MSE)          ICC(3,1) = ICC(C,1)
ICC(A,k) = (MSB - MSE) / (MSB + (MSJ - MSE)/n)      ICC(C,k) = (MSB - MSE) / MSB
```

The subjects F test is MSB/MSW on (n-1, n(k-1)) for the one-way model and MSB/MSE on
(n-1, (n-1)(k-1)) for the two-way models. Intervals (McGraw & Wong 1996): the one-way
and consistency forms invert the F statistic, `(F/Fc - 1)/(F/Fc + k - 1)` for single
measurements and `1 - 1/(F/Fc)` for averages; the absolute forms use the Satterthwaite
degrees of freedom `v` of the error term that also carries MSJ, with bounds
`n(MSB - FU*MSE) / (FU (k MSJ + (kn-k-n) MSE) + n MSB)` (lower, FU the upper F quantile
on (n-1, v)) and its reciprocal counterpart for the upper bound, then the Spearman-Brown
transform for averages. Absolute agreement under the mixed model is reported with a
reason (fixed raters cannot support it); the mixed consistency forms are ICC(3,1) and
ICC(3,k). Fixture (8 subjects x 3 raters): MSB = 10.898810, MSJ = 0.291667,
MSE = 0.720238, MSW = 0.666667; ICC(1,1) = 0.836496, ICC(A,1) = 0.835777 with 95%
interval [0.565969, 0.960781] and F = 15.132231 on (7, 14), ICC(C,1) = 0.824891,
ICC(1,k) = 0.938831, ICC(A,k) = 0.938529, ICC(C,k) = 0.933916; recomputed with
pingouin 0.7.0 `intraclass_corr` (all six forms agree; intervals to its printed two
decimals).

### Bland-Altman agreement

Differences `d = second - first`, pair means `m = (first + second)/2`. Bias is the mean
of d, s its standard deviation (n-1 denominator), and the limits of agreement are
`bias +/- 1.96 s`. Intervals at the chosen level use Student t critical values on n-1 df
with SE(bias) = s/sqrt(n) and SE(limit) = sqrt(3 s^2 / n) (Bland & Altman 1999). The
`trend` table regresses d on m by OLS: a slope far from zero signals proportional bias.
A Bland-Altman plot (differences on means, horizontal lines at the bias and both limits)
is drawn when the charts option is on, for at most 12 pairs. Repeated measures on the
same subject are out of scope. Fixture (n = 12): bias = 0.333333, s = 1.029857, limits
[-1.685187, 2.351854], bias interval [-0.321007, 0.987673], slope 0.052960 with
SE 0.083597, t = 0.633509 on 10 df, p = 0.540619; SciPy 1.17.1 recomputation.

### Correlation matrix tests

Listwise-complete cases give one Pearson correlation matrix R for all variables (single
n). Bartlett's sphericity test (Bartlett 1954) uses the determinant (product of the
eigenvalues of R by `stat_linalg::SymmetricEigen`):

```text
chi2 = -(n - 1 - (2p + 5)/6) ln|R|,   df = p (p - 1) / 2
```

A non-positive determinant (or smallest eigenvalue) is reported as singular with a
reason; the `pairs` table adds each pair's r, Fisher interval, t and p on n-2 df.
Fixture (n = 15, p = 3): R12 = 0.974355, R13 = 0.275000, R23 = 0.288827,
det = 0.046368, chi2 = 37.365642 on 3 df, p = 3.85e-08; SciPy 1.17.1 recomputation.

### Comparing independent correlations

Two groups of the group variable (in increasing level order) give Pearson correlations
r1, r2 of `first` and `second`. With Fisher transforms z1, z2:

```text
Z = (z1 - z2) / sqrt(1/(n1 - 3) + 1/(n2 - 3))
```

two-sided by default, one-sided with the `alternative` option; the interval belongs to
the Fisher-z difference. Each group needs at least four complete cases, and a perfect
correlation in either group has no finite transform (a reason is shown). Dependent
(overlapping) correlations are out of scope. Fixture (n1 = 14, n2 = 12):
r1 = 0.974031, r2 = 0.950245, Z = 0.736776, p = 0.461258, difference interval
[-0.549782, 1.212095]; SciPy 1.17.1 recomputation.

## References

Bibliography entries (all DOI-verified, see `docs/research/methods-bibliography.md`, section
C-107/C-108): Pearson (1900), Spearman (1904), Kendall (1938), Knight (1966), Fieller,
Hartley & Pearson (1957), Best & Roberts (1975), Bonett & Wright (2000), Ruscio (2008),
Bishara & Hittner (2016); C-210 additions (DOIs verified by Crossref lookup, except the
two books): Gupta (1960), Olsson (1979), Bartlett (1954), Shrout & Fleiss (1979),
McGraw & Wong (1996), Bland & Altman (1986, 1999), Cohen (1988), Cohen et al. (2003).
