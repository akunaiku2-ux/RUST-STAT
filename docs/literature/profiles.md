# Compatibility profiles (C-035 consolidation)

- Status: consolidated 2026-12-23 (task C-035). This file is the cross-module inventory
  required by B.7; the per-module specifications keep their own profile sections, now
  with the same numerical anchors.
- Mechanism: a profile never branches code. Each option declares one Neutral default and
  optional per-profile overrides (`OptionSpec::default_for`); the engine fills an
  unspecified option with the override of `request.profile` before `run`. An explicit
  user option always wins over every profile. Methods declare `profiles_supported` in
  the catalog; an option without an override for the request profile falls back to the
  Neutral default, so `eviews` and `smartpls` requests on the basics methods currently
  behave as Neutral. That fallback is the documented convention until those profiles
  gain methods of their own here.
- Coverage: 33 `with_default_for` declarations in 12 basics modules, all exercised by
  `rust-core/stat-methods-basics/tests/suite/profiles.rs` (plus pre-existing profile
  tests in `anova.rs`, `nonpar.rs`, `proportion.rs`, `risk.rs`). Numerical anchors were
  recomputed from the shipped algorithms with SciPy 1.17.1 (subset DP for the exact
  Spearman permutation count; AS R94 weights for Shapiro-Wilk).

## Inventory

| Method | Option | Neutral | SPSS | Stata |
|---|---|---|---|---|
| `general.anova.oneway` | `welch` headline | yes | no (classic F only) | no (classic F only) |
| `general.anova.oneway` | `effect_limits` | population | adjusted | population |
| `general.assumptions.shapiro_wilk` | `ties` | ignored | ignored | averaged |
| `general.assumptions.shapiro_wilk`, `lilliefors`, `bartlett`, `levene` (shared helpers) | missing | pairwise | listwise | pairwise |
| `general.corr.spearman` | `exact_p` | yes | no | no |
| `general.corr.spearman` | `approximation` | `t` | `t` | `beta` |
| `general.corr.kendall_tau_b` | `exact_p` | yes | no | no |
| `general.corr.kendall_tau_b` | `continuity_correction` | no | no | yes |
| `general.crosstabs.association` | `percentages` | row | none | none |
| `general.crosstabs.risk_odds_ratio` | compared group / event | last / last | first / first | last / last |
| `general.crosstabs.risk_odds_ratio` | `difference_interval` | newcombe | newcombe | wald |
| `general.crosstabs.risk_odds_ratio` | `ratio_interval` | koopman | katz | katz |
| `general.crosstabs.risk_odds_ratio` | `odds_interval` | baptista_pike_mid_p | woolf | exact |
| `general.descriptives.explore` | missing | pairwise | listwise | pairwise |
| `general.descriptives.summary` | `shape` | adjusted (G1, G2 excess) | adjusted | moment (g1, b2; normal = 3) |
| `general.descriptives.summary` | `quantile_rule` | type 8 | type 6 | type 2 |
| `general.descriptives.proportion_confidence_intervals` | `interval` | wilson | all five | clopper_pearson |
| `general.nonpar.mann_whitney` | `exact_p` | yes | no | yes |
| `general.nonpar.wilcoxon` | `zero_method` | pratt | wilcoxon | pratt |
| `general.nonpar.wilcoxon` | `exact_p` | yes | no | yes |
| `general.ttest.independent` | `variances` | unequal (Welch) | both | equal |
| `general.ttest.independent` | effect standardizer | average | pooled | pooled |

The normality/comparison helpers also carry the SPSS `listwise` missing default and
`general.descriptives.summary` carries the quantile/shape defaults, so the convention
holds for methods that share those builders (`levene`, `bartlett`, `lilliefors`).

## Verified numerical effects

Each row is asserted in `tests/suite/profiles.rs` on the data named there.

- **Spearman** (`x`, `y` below, rho = 0.54545455 under every profile): headline p is
  0.07080647 exact permutation (Neutral), 0.06661188 t approximation (SPSS), and
  0.06772490 Stata moment-beta (Stata). The beta anchor is the shipped four-parameter
  fit of `docs/literature/corr.md`.
- **Kendall tau-b**, tied n = 12, S = 21, tau-b = 0.33096526, Var(S) = 207: z = 1.45960090
  and p = 0.14439979 (Neutral/SPSS, no correction); Stata shrinks |S| by one:
  z = 1.39009609, p = 0.16449970. With ties the exact distribution is unavailable under
  every profile.
- **Shapiro-Wilk**, tied n = 12: W = 0.81431657, p = 0.01369242 with ignored ties
  (Neutral/SPSS); W = 0.82100761, p = 0.01640175 with averaged ranks (Stata).
- **Wilcoxon signed-rank**, 12 differences with 3 zeros: Pratt keeps the zeros in the
  ranking (variance 158.75, asymptotic p = 0.20412693, exact p = 0.22656250); the SPSS
  zero rule drops them (variance 71, asymptotic p = 0.17231626, exact p not reported).
- **Mann-Whitney**, no ties, U = 4 on 4 vs 5 cases: exact p = 24/126 = 0.19047619
  (Neutral/Stata); SPSS reports only the asymptotic p = 0.14164469.
- **One-way ANOVA** (PlantGrowth): Neutral headlines Welch F = 5.181; SPSS and Stata
  print no Welch block and headline the classic F = 4.846, p = 0.0159, and SPSS adds
  adjusted effect limits (the middle effect interval then crosses zero).
- **Independent t-test**, means 5.0 (n = 4) and 4.2 (n = 5): Neutral headlines Welch
  only (df = 6.367560) and standardizes d by the root of the average variance
  (d = 0.27965647); SPSS headlines both tests (df 6.367560 and 7) and Stata the pooled
  test only (df = 7), both with the pooled standardizer (d = 0.28084380).
- **Summary shape and percentiles**, sample 1..74: p25/p75 are 18.9166667/56.0833333
  (type 8), 18.75/56.25 (type 6, SPSS), 19/56 (type 2, Stata). On the skewed sample
  (1, 1, 2, 3, 4, 5, 9, 20): Neutral/SPSS report G1 = 2.02148913 and excess G2 =
  4.26718692; Stata reports g1 = 1.62079709 and b2 = 4.36532711 (normal = 3).
- **Explore missing handling**, two variables each missing once at different rows:
  pairwise counts n = (7, 7); the SPSS listwise default counts n = (6, 6).
- **Crosstabs association**: Neutral prints one row-percentages table; SPSS and Stata
  print none. The chi-square statistics are identical across profiles.
- **Risk/odds ratios** on the 2 x 2 table (2, 12 / 9, 7): interval labels are
  Newcombe/Koopman/Baptista-Pike mid-p (Neutral), Newcombe/Katz/Woolf (SPSS),
  Wald/Katz/conditional exact (Stata); SPSS also compares the first categories, moving
  the risk ratio from 0.51041667 to (2/14)/(9/16) = 0.25396825.
- **Proportion intervals**, 22 of 74: Neutral headlines Wilson, Stata the exact
  Clopper-Pearson interval [0.196584, 0.4148353], SPSS prints all five intervals in
  the order Wilson, Jeffreys, Agresti-Coull, Clopper-Pearson, Wald.

## Conventions confirmed by the audit

- No basics method branches on `request.profile` directly; every difference above is an
  option default, so a user-supplied option value overrides all profiles uniformly.
- The Shapiro-Wilk Stata tie default lives in the descriptor after the shared `common`
  builder (which declares the supported profiles and the SPSS missing default); it was
  verified present, not missing.
- The moment-form kurtosis is b2 with normal value 3, while the adjusted form is the
  excess G2 with normal value 0; the two forms differ by the +3 shift as well as by the
  small-sample correction (see the skewed-sample anchor above).
