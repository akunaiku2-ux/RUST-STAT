# Effect sizes of group differences (C-207)

- Methods: `general.effect_size.cohens_d`, `hedges_g`, `eta_squared`, `partial_eta_squared`, `omega_squared` (P2).
- Scope: one-way independent groups, in the `comparison` layout of `general.anova.oneway` and
  `general.posthoc.*` (variables plus a grouping variable, split sets, box plots). The remaining effect sizes
  (`glass_delta`, `cohens_f`, `cliffs_delta`, and following) are P3.

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Citations | Crossref records | Hedges (1981) `10.2307/1164588`; Cohen (1973) `10.1177/001316447303300111`; Lakens (2013) `10.3389/fpsyg.2013.00863` |
| Citations reused from `anova.md` / `oneway` | in-repo records | Steiger (2004) `10.1037/1082-989X.9.2.164`; Olejnik and Algina (2003) `10.1037/1082-989X.8.4.434`; Okada (2013) `10.2333/bhmk.40.129` |
| Formulas | Cohen (1988) and Hedges and Olkin (1985) as quoted by Lakens (2013) and by the in-repo `standardized` core | pooled standardiser, Hedges correction, noncentral t and F intervals |

The full texts of the cited articles were not read. Every formula below is also implemented in the in-repo cores
`ttest::standardized` and `anova::variation` (the same code behind `general.ttest.independent` and
`general.anova.oneway`), and the anchors were recomputed independently with SciPy 1.17 (`nct` and `ncf` inversions).

## Formulas

Two groups with sizes `n_1, n_2`, means `m_1, m_2`, variances `s_1^2, s_2^2`, `v = n_1 + n_2 - 2`:

```text
s_pooled = sqrt( ((n_1-1) s_1^2 + (n_2-1) s_2^2) / v )
d        = (m_1 - m_2) / s_pooled                       (Cohen)
scale    = sqrt(n_1 n_2 / (n_1 + n_2)),   t = d * scale
g        = J(v) * d,  J(v) = Gamma(v/2) / (sqrt(v/2) Gamma((v-1)/2))   (Hedges)
```

Intervals of `d` (and, scaled by the same `J(v)`, of `g`) come from inverting the noncentral t distribution:
the noncentrality limits `delta_lo <= delta_hi` for which the observed `t` lies at the upper and lower
`alpha/2` points, divided by `scale`. The interval contains zero exactly when the pooled t test does not reject.

For `k` groups of the one-way layout with sums of squares `SSB` (between), `SSW` (within), `SST = SSB + SSW`,
`df1 = k - 1`, `df2 = N - k`, `MSE = SSW/df2`, and `F = (SSB/df1)/MSE`:

```text
eta^2          = SSB / SST
partial eta^2  = SS_effect / (SS_effect + SS_error)
omega^2        = (SSB - df1 * MSE) / (SST + MSE)
```

In a one-way layout `SS_effect + SS_error = SST`, so partial eta squared coincides with eta squared there; the
two differ in factorial models, whose partial values are reported by `general.anova.factorial_two_way` and
following. Intervals of the proportions are population intervals from the noncentral F distribution
(Steiger 2004): with noncentrality limits `lambda_lo <= lambda_hi` for the observed F, the interval is
`(lambda_lo/(lambda_lo+N), lambda_hi/(lambda_hi+N))`. The omega squared interval is that same population
interval, following the neutral-profile convention of `general.anova.oneway` (`docs/literature/anova.md`);
its point estimate can be negative for small effects (Okada 2013), the interval cannot.

## Interpretation rules

- Group order is the order of the groups in the set. `d` and `g` are signed `(first) - (second)`; the ANOVA
  proportions are unsigned.
- `cohens_d` and `hedges_g` need exactly two groups per set; other sets are reported undefined with a reason.
  The three proportions need at least two groups.
- Case weights are frequencies, so group sizes and degrees of freedom can be fractional, as in the pooled t test.
- Hedges' correction uses the exact gamma ratio (via the beta function), not the `1 - 3/(4v-1)` approximation;
  the two agree to about `1e-4` already at `v = 9` and closer afterwards.

## Output

Each method reports `cases` and `groups` from `comparison`, plus one table `effect`:

- `cohens_d` / `hedges_g`: one row per set with the contrast `(group 1) - (group 2)`, the effect, its interval
  at the chosen level, the pooled standard deviation and the degrees of freedom.
- `eta_squared` / `partial_eta_squared` / `omega_squared`: one row per set with the proportion, its interval,
  and `df1`/`df2` of the one-way model.

Charts are the box plots of `comparison`.

## Edge cases

- Two groups: `eta^2 = t^2/(t^2 + df2)` of the pooled t test, and the interval agrees with eta squared's.
- No variation within the groups (`MSE = 0`), no residual degrees of freedom, or no variation at all
  (`SST = 0`): the estimate and interval carry a reason; degrees of freedom are still shown where defined.
- A group of one case still enters `d` (it contributes its mean, no variation) when the pooled degrees of
  freedom are positive, as in the pooled t test.

## Anchors

Groups A = [1, 2, 4, 8, 16, 3], B = [2, 3, 5, 9, 4] (the `ttest` suite data): pooled SD 4.552574,
`d = 0.234300` with 95% interval [-0.963653, 1.419545] on 9 df; `J(9) = 0.913875`, `g = 0.214121` with interval
[-0.880659, 1.297287]. NIST groups 1-2: `d = -2.143796` [-3.718815, -0.492687], `g = -1.935212`
[-3.356987, -0.444751].

NIST four groups: `SSB = 38.82`, `SSW = 21.292`, `F = 9.723840` on (3, 16) df, `eta^2 = 0.645795` with
interval [0.213614, 0.758095], `omega^2 = 0.566833`. ToothGrowth by dose (20 per group):
`eta^2 = 0.702864` [0.554487, 0.776615], `omega^2 = 0.688847`, `F = 67.415738` on (2, 57) df.
