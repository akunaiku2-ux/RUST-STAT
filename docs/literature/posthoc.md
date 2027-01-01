# Pairwise comparisons after a one-way analysis (C-106, C-206)

- Methods: `general.posthoc.tukey`, `bonferroni`, `games_howell` (P1); `scheffe`, `dunnett`, `dunn`, `holm`,
  `benjamini_hochberg`, `sidak` (P2, C-206).
- Scope: one-way independent groups, like the post hoc choices of SPSS `ONEWAY`. Pairwise comparisons of marginal
  means from factorial or covariate models (Stata `pwcompare`) are not part of these methods; the remaining
  procedures (`regwq`, `duncan`, and following) are P3.

## Search log (2026-12-23, preparation draft)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 7.4.7.1, 7.4.7.3 | Tukey and Bonferroni intervals, worked example |
| Unequal sizes and variances | search extracts on Games-Howell; Crossref records of Kramer (1956), Hayter (1984) | statistic, Welch df |
| Software conventions | R manual `TukeyHSD` | adjustment for unequal sizes, reported columns |

## Search log (2026-12-24)

| Purpose | Query or source | What was read | Verified |
|---|---|---|---|
| Definitions | NIST e-Handbook 7.4.7, 7.4.7.1, 7.4.7.3, 7.4.3.6 | full pages | studentized range definition, Tukey confidence limits, the four-group worked example, Bonferroni inequality and critical value |
| Conservatism with unequal sizes | Project Euclid page of Hayter (1984) | abstract | Tukey-Kramer is conservative in all cases; the F test is not a precondition |
| Recommendation and small groups | Sauder and DeMars (2019), journal page extract; search extract on Games-Howell | tables and abstract | of 18 procedures only the four built for violated assumptions controlled the error rate; Games-Howell tends to be liberal with very small groups; Games and Howell (1976) found satisfactory control from six cases per group and dubious control at three |
| Software conventions | Stata manual `pwcompare`, chunks 1-6; R manual `TukeyHSD` | full text | Tukey-Kramer for unequal sizes, Bonferroni p-value multiplied by the number of comparisons and capped at 1, reported columns differ between pair and contrast |
| Games-Howell printed values | `rstatix` manual page `games_howell_test` (documentation only) and the `ToothGrowth` data file | example output | adjusted p-values and intervals by dose and by dose within supplement, printed to three significant figures |
| Bonferroni printed values | SPSS output in a Purdue course handout (rat bone density), search extract of the document page; the page itself returned a server error to the fetcher | printed table | mean differences, standard error, adjusted significances, intervals; within-group mean square 465.907 on 27 df. The extract was checked arithmetically: every significance and interval follows from the printed differences, standard error, and degrees of freedom |
| Citations | Crossref batch and bibliographic queries | records | Kramer (1956), Hayter (1984), Games and Howell (1976), Dunn (1961), Sauder and DeMars (2019), Lee and Lee (2018) |

The full texts of Kramer (1956), Hayter (1984), Dunn (1961), Games and Howell (1976), and Sauder and DeMars (2019)
were not read. Every formula below is supported by printed output of another program or by a handbook, not by the
articles alone.

## Formulas

`k` groups with sizes `n_i`, means `m_i`, variances `s_i^2`; `MSE` is the pooled within-group mean square of the
one-way model with `v = N - k` degrees of freedom, `C = k(k-1)/2` the number of pairs, and `Q` the studentized range
distribution of `distributions.md`. Pairs are reported in group order `(i, j)` with `i < j`, the difference is
`m_i - m_j`, and the standard error of the difference is reported for all three methods:

```text
Tukey-Kramer   se = sqrt(MSE (1/n_i + 1/n_j))
               q  = |m_i - m_j| / (se / sqrt(2)),   p = P(Q_{k,v} > q)
               half-width = Q^-1(1-alpha; k, v) * se / sqrt(2)
Bonferroni     t  = (m_i - m_j) / se,                p = min(1, 2 C P(T_v > |t|))
               half-width = t^-1(1 - alpha/(2C); v) * se
Games-Howell   se = sqrt(v_i + v_j), v_i = s_i^2 / n_i
               df = (v_i + v_j)^2 / ( v_i^2/(n_i-1) + v_j^2/(n_j-1) )
               q  = |m_i - m_j| / (se / sqrt(2)),   p = P(Q_{k,df} > q)
               half-width = Q^-1(1-alpha; k, df) * se / sqrt(2)
```

Tukey is exact for equal sizes; the Tukey-Kramer form is conservative for unequal sizes (Hayter 1984). Games-Howell
does not assume equal variances and is the recommended choice next to the Welch F test, but it is liberal for very
small groups (Games and Howell 1976; Sauder and DeMars 2019).

## Interpretation rules

- `k` is the number of groups in the set, also when a pair is not testable. Bonferroni counts all `C` pairs of the set.
- The omnibus F test is not a precondition: every procedure controls the familywise error rate by itself.
- Adjusted p-values and simultaneous intervals must agree: `p < alpha` exactly when the interval excludes zero.
- Group sizes may be fractional when cases are weighted; they count as frequencies everywhere, including the
  `n_i - 1` divisors of Games-Howell, as in the Welch F test of `anova.md`.

## Output

Following `general.anova.oneway`, each method reports `cases` and `groups` from `comparison`, plus one table
`comparisons` with one row per pair: the contrast `(group i) - (group j)`, the difference, its standard error, the
statistic (`q` for Tukey and Games-Howell, `t` for Bonferroni), its degrees of freedom, the adjusted `p`, and the
simultaneous interval at the chosen confidence level. Notes state the assumptions and, for Tukey, the conservatism
with unequal sizes; for Games-Howell, the caution with very small groups. Charts: the box plots of `comparison`,
and, when a set has at most 12 pairs and all of them are testable, a chart of the differences with their intervals.

## Edge cases

- `k = 2`: Tukey and Bonferroni equal the pooled t test (`C = 1`), and Games-Howell equals the Welch t test
  (`q = sqrt(2) |t|`). Exact identities for tests.
- Fewer than two groups with cases: one placeholder row whose cells carry the reason, as in `ttest.independent`.
- A group with one case contributes no variation to `MSE` but its mean is still compared by Tukey and Bonferroni
  when the pooled error has degrees of freedom. Games-Howell leaves such pairs undefined.
- No variation within the groups, or no degrees of freedom for the pooled error: differences are shown and the
  statistic, p-value, and interval carry the reason.
- Games-Howell also leaves a pair undefined when either group has no variation, matching the usable-group rule of
  the Welch F test; other pairs of the set are still computed.

## Published values for T2

### Tukey: NIST worked example and the Stata manual

Data (NIST 7.4.3.6): four groups of five, means 5.34, 7.72, 8.56, 5.50, `MSE = 1.33075`, `v = 16`. NIST 7.4.7.1 prints
the simultaneous 95% intervals (2 decimals): 2-1: [0.29, 4.47]; 3-1: [1.13, 5.31]; 1-4: [-2.25, 1.93]; 2-3: [-2.93, 1.25];
2-4: [0.13, 4.31]; 3-4: [0.97, 5.15].

Stata manual `pwcompare` (fertilizer data, 5 groups of 40, residual mean square 50.561812 on 195 df) prints adjusted
p-values (3 decimals) and intervals (7 decimals) for contrasts against the base fertilizer, whose mean is set to 0
here; the other means follow from the printed contrasts 3.62272, 0.4906299, 4.922803, -1.238328. The means are known
only to the printed digits, so the intervals are compared with a tolerance of 2e-6, not at the last printed digit.

### Bonferroni: SPSS output for rat bone density

Three groups of 10, within-group mean square 465.907 on 27 df, standard error of a difference 9.653. Printed adjusted
significances (3 decimals) and intervals (2 decimals), for `(I) - (J)`: 1-2: p .744, [-36.04, 13.24]; 1-3: p .002,
[-62.24, -12.96]; 2-3: p .034, [-50.84, -1.56]. Differences 1-2 = -11.400, 1-3 = -37.600, 2-3 = -26.200 give the means
up to a constant. This is a core-level test from printed summaries; the raw data were not opened.

### Games-Howell: rstatix on ToothGrowth

Documentation example output, three significant figures, estimates as `group2 - group1`: by dose (20 per group)
0.5-1: 9.13 [5.69, 12.6] p 3.76e-7; 0.5-2: 15.5 [12.3, 18.7] p printed as 0; 1-2: 6.37 [3.19, 9.54] p 5.57e-5. Within
supplement (10 per group): OJ 0.5-1: 9.47 [4.68, 14.3] p 2.47e-4; OJ 0.5-2: 12.8 [8.56, 17.1] p 3.76e-6; OJ 1-2: 3.36
[-0.501, 7.22] p .0935; VC 0.5-1: 8.79 [5.78, 11.8] p 1.96e-6; VC 0.5-2: 18.2 [13.6, 22.7] p 1.34e-7; VC 1-2: 9.37
[4.87, 13.9] p 2.53e-4. P-values are compared at the printed precision (three significant figures). The data file
itself is a mirror of a base R dataset; only the values were used.


## The P2 procedures of C-206

Search log (2026-12-23): Crossref records verified for Scheffe (1953,
`10.2307/2333100`), Dunnett (1955, `10.1080/01621459.1955.10501294`), Dunn (1964,
`10.1080/00401706.1964.10490181`), Benjamini and Hochberg (1995,
`10.1111/j.2517-6161.1995.tb02031.x`), and Sidak (1967, `10.2307/2283989`). Holm (1979, *Scandinavian Journal of
Statistics* 6(2), 65-70) has no Crossref DOI and is cited without one. The full texts were not read; every formula
below is the textbook form, recomputed independently in the Python twin and, for Dunnett, compared with SciPy
`stats.dunnett`.

Notation as above: `k` groups, sizes `n_i`, means `m_i`, pooled `MSE` on `v = N - k` degrees of freedom,
`C = k(k-1)/2` pairs, pairs reported in group order with difference `m_i - m_j` and standard error
`se = sqrt(MSE (1/n_i + 1/n_j))`, raw `t = (m_i - m_j)/se` and raw two-sided `p_t = 2 P(T_v > |t|)`.

### Scheffe (`general.posthoc.scheffe`)

For all contrasts, specialised to the pairs. With `S = sqrt((k-1) F_{1-alpha; k-1, v})` the simultaneous interval is
`(m_i - m_j) +/- S se` and the adjusted p-value is `P(F_{k-1,v} > t^2/(k-1))`, so `p < alpha` exactly when the
interval excludes zero. The reported statistic is `t`. Scheffe is the most conservative of the pooled procedures
for pairs alone (it protects every contrast), which is the price of its universality.

### Sidak (`general.posthoc.sidak`)

Adjusted `p = 1 - (1 - p_t)^C`; the intervals use the per-pair level `1 - (1-alpha)^(1/C)`, so they agree with the
adjusted p-values exactly. Sidak's inequality (1967) makes the adjustment valid for the jointly normal pairwise
statistics; it is slightly sharper than Bonferroni and needs no independence assumption between the pairs.

### Holm (`general.posthoc.holm`)

Step-down (Holm 1979). Ordering the raw p-values `p_(1) <= ... <= p_(C)`, the adjusted values are
`max_{j<=i} (C-j+1) p_(j)`, capped at 1. Holm controls the familywise rate under arbitrary dependence and is
uniformly at least as powerful as Bonferroni. Intervals use the per-pair step level `alpha/(C-r+1)` for the pair
of ascending rank `r`. That makes an adjusted `p <= alpha` always exclude zero, but the converse can fail: the
adjusted p-value also involves the smaller raw p-values ahead of it in the step-down order. The note of the method
says so. Test with `k = 2` reduces to the pooled t test.

### Benjamini-Hochberg (`general.posthoc.benjamini_hochberg`)

Step-up FDR adjustment (Benjamini and Hochberg 1995): adjusted values are `min_{j>=i} (C/j) p_(j)`, capped at 1,
where `i` is the ascending rank. This controls the expected false discovery proportion, not the familywise rate;
the reported intervals use the per-pair level `alpha r / C` for ascending rank `r`. An interval that excludes zero
implies an adjusted `p <= alpha`, but not conversely. The note of the method states the FDR meaning plainly; these
are not familywise intervals.

### Dunnett (`general.posthoc.dunnett`)

Many-to-one against the **first group of the set, which is the control**; there are `m = k-1` comparisons
`(group i) - (control)`, reported as `(i, 0)` in group order. The statistics are the pooled t values
`T_i = (m_i - m_0)/se_i`; they are jointly multivariate t on `v` degrees of freedom with correlations
`sqrt(n_i n_j / ((n_i+n_0)(n_j+n_0)))`. Writing `a_i = sqrt(n_0/(n_0+n_i))` and `b_i = sqrt(1-a_i^2)` gives the
one-factor representation `T_i = (a_i U_i - b_i U_0)/S` with independent standard normals `U` and
`S = sqrt(V/v)`, `V ~ chi^2_v`, hence

```text
P(max |T_i| <= t) = E[ prod_i ( Phi((tS + b_i U_0)/a_i) - Phi((-tS + b_i U_0)/a_i) ) ]
```

evaluated by fixed Gauss-Legendre panels: 16 panels of 12 points on `[-8, 8]` for `U_0` (weighted by the normal
density) and 12 graded panels (`smax * (j/12)^1.5` edges, `smax = 1 + 10/sqrt(2v) + 2/sqrt(v)`) of 24 points for
`S` (weighted by the density of `sqrt(chi^2_v/v)`). The Python twin uses the identical panels; against nested
adaptive quadrature (`scipy.integrate.quad`) the panels agree to below 1e-12 on the anchors of C-206. The
critical value is the root of `P(max|T| <= d) = 1-alpha` in the bracket between the univariate t quantile and the
Bonferroni quantile; adjusted `p = 1 - P(max|T| <= |t_i|)`. The procedure is limited to 20 comparisons: larger
families are left undefined with a reason. With `k = 2` it is the pooled t test. The anchor is the NIST data
against the control group (first group): critical value 2.592321 at `alpha = 0.05`, `v = 16`, adjusted p-values
0.013020, 0.001204, 0.992403, matching SciPy `stats.dunnett` within its randomised integration error (about 1e-4).

### Dunn (`general.posthoc.dunn`)

Rank-based (Dunn 1964), the nonparametric member of the family: all values of the set are ranked together
(average ranks at ties; frequency weights count as repeated cases), and with mean ranks `Rbar_i`, total `N`, and
tie correction `tau = sum_g (W_g^3 - W_g)` over tie groups of total weight `W_g`,

```text
se = sqrt( (N(N+1)/12 - tau/(12(N-1))) (1/n_i + 1/n_j) ),   z = (Rbar_i - Rbar_j)/se
```

The adjusted p-value is Bonferroni's (`min(1, C * 2 P(Z > |z|))`, Dunn's original choice) and the intervals use
the normal quantile at `alpha/(2C)`, so p-value and interval agree exactly. The reported statistic is `z`; the
degrees-of-freedom column carries `N - k`. A set whose values are all tied has zero standard error and is left
undefined, as is a set of at most one case. The anchors are the NIST data (mean ranks 5.6, 14.0, 16.5, 5.9;
`sigma^2 = 34.947368`) and a tied example, plus the two-group identity with the asymptotic Mann-Whitney p-value
(Mann-Whitney normal approximation, no continuity correction).

## Anchors of C-206 (NIST data, alpha = 0.05)

Four groups of five (section above), `MSE = 1.33075`, `v = 16`, `C = 6`. Scheffe `S = 3.117148`, adjusted p-values
0.038503, 0.004418, 0.997115, 0.726275, 0.057067, 0.006712 in pair order; Sidak critical value 2.998141, adjusted
p-values 0.029011, 0.002607, 0.999975, 0.844273, 0.045634, 0.004114; Holm adjusted p-values by pair 0.019579
(0,1), 0.002610 (0,2), 0.829188 (0,3), 0.533021 (1,2), 0.023263 (1,3), 0.003434 (2,3); Benjamini-Hochberg
0.009789, 0.002061, 0.829188, 0.319812, 0.011632, 0.002061. These literals are asserted in both the Python twin
tests and the Rust suite.
