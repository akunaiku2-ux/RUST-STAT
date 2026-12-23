# Pairwise comparisons (preparation for C-106)

- Status: prepared before C-106 starts; the task stays `TODO` and no code exists.
- Methods: `general.posthoc.tukey`, `bonferroni`, `games_howell` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 7.4.7.1, 7.4.7.3 | Tukey and Bonferroni intervals, worked example |
| Unequal sizes and variances | search extracts on Games-Howell; Crossref records of Kramer (1956), Hayter (1984) | statistic, Welch df |
| Software conventions | R manual `TukeyHSD` | adjustment for unequal sizes, reported columns |

Not opened yet: Games and Howell (1976), Hayter (1984).

## Formulas

`k` groups, `MSE` with `v = N - k` degrees of freedom, `C = k(k-1)/2` pairs, `Q` the studentized range
distribution specified in `distributions.md`:

```text
Tukey-Kramer   q = |m_i - m_j| / sqrt( (MSE/2)(1/n_i + 1/n_j) ),   p = P(Q_{k,v} > q)
               half-width = Q^-1(1-alpha; k, v) sqrt( (MSE/2)(1/n_i + 1/n_j) )
Bonferroni     t = |m_i - m_j| / sqrt( MSE (1/n_i + 1/n_j) ),      p = min(1, 2 C P(T_v > t))
               half-width = t^-1(1 - alpha/(2C); v) * SE
Games-Howell   q = |m_i - m_j| / sqrt( (v_i + v_j)/2 ),  v_i = s_i^2/n_i
               df = (v_i + v_j)^2 / ( v_i^2/(n_i-1) + v_j^2/(n_j-1) ),  p = P(Q_{k,df} > q)
```

Tukey is exact for equal sizes; the Tukey-Kramer form is conservative for unequal sizes (Hayter 1984).
Games-Howell does not assume equal variances and is the recommended choice next to the Welch F test. It
is known to be somewhat liberal for very small groups; the limit is to be taken from the literature in
C-106.

## Interpretation rules

- `k` is the number of groups in the model, also when only some pairs are displayed.
- Bonferroni counts the pairs actually tested. The output prints `C`.
- Adjusted p-values and simultaneous intervals must agree: `p < alpha` exactly when the interval
  excludes zero. This is a property test.
- The F test is not a precondition for Tukey, because the procedure controls the error rate itself.

## Edge cases

- `k = 2`: Tukey equals the pooled t test and Games-Howell equals Welch (`q = sqrt(2) |t|`). This is an
  exact identity for tests.
- A group with one case is excluded from Games-Howell with a message.
- Zero variance in both groups of a pair: no statistic for that pair.

## Published values for T2

Data: the four groups of the NIST one-way example in `anova.md` (`MSE = 1.33075`, `v = 16`).
Tukey 95% intervals printed by NIST, with adjusted p-values recomputed here:

| Pair | Difference | Tukey 95% CI (NIST) | p Tukey | p Bonferroni | Games-Howell df | p Games-Howell |
|---|---|---|---|---|---|---|
| 2 - 1 | 2.38 | 0.29, 4.47 | 0.022793 | 0.029368 | 7.998735 | 0.038459 |
| 3 - 1 | 3.22 | 1.13, 5.31 | 0.002211 | 0.002610 | 7.672475 | 0.016576 |
| 1 - 4 | -0.16 | -2.25, 1.93 | 0.996121 | 1 | 7.866171 | 0.994687 |
| 2 - 3 | -0.84 | -2.93, 1.25 | 0.664465 | 1 | 7.635085 | 0.719503 |
| 2 - 4 | 2.22 | 0.13, 4.31 | 0.035154 | 0.046527 | 7.890042 | 0.040484 |
| 3 - 4 | 3.06 | 0.97, 5.15 | 0.003451 | 0.004121 | 7.222066 | 0.018742 |

Only the intervals are published values. The recomputed columns come from a throwaway script with an
independent library, used to catch typing errors. They are not T2 evidence; `stat-refimpl` has to
produce its own.
