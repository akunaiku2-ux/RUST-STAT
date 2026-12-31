# P-101 audit: evidence tiers for C-101 to C-108

Audit of the 29 `general.*` P1 method IDs completed in C-101 to
C-108, performed 2026-12-31. Unlike the later `sem.*` families,
these catalog entries claim certified (T1) or published (T2)
evidence against genuinely printed sources; each claim was
checked against the crate tests, which embed the printed data
and anchor values.

## Tier inventory

- T1 `certified` (2 IDs): `general.descriptives.summary`
  (NIST StRD univariate statistics) and `general.anova.oneway`
  (NIST StRD SiRstv, AtmWtAg, SmLs01, SmLs07).
- T2 `published` (27 IDs):
  - `general.descriptives.explore` — SPSS Explore output
    (Pindling 2007).
  - `general.descriptives.frequencies` — SPSS Frequencies
    output for 30 test scores.
  - `general.descriptives.proportion_confidence_intervals` —
    Stata `ci` manual cases (2/20, 0/20, 1/10, 22/74).
  - `general.crosstabs.association` — NIST e-Handbook 7.4.5,
    3x4 table.
  - `general.crosstabs.risk_odds_ratio` — Newcombe (1998),
    Table II.
  - `general.assumptions.shapiro_wilk` — Shapiro and Wilk
    (1965) example and SciPy test values; Stata `swilk`
    (Cox 2007).
  - `general.assumptions.ks_lilliefors` — Abdi and Molin
    (2007) critical values; R `nortest` via statsmodels tests.
  - `general.assumptions.levene` — NIST e-Handbook 1.3.5.10,
    GEAR data (median version).
  - `general.assumptions.bartlett` — NIST e-Handbook 1.3.5.7,
    GEAR data.
  - `general.ttest.one_sample` — Stata `ttest` examples 1
    and 6; printed SPSS output (Peter 2024).
  - `general.ttest.independent` — Stata `ttest` fuel data
    (pooled and Welch); Stata `esize`/`esizei`.
  - `general.ttest.paired` — Stata `ttest` example 4; R
    `sleep` data; printed SPSS output (Peter 2024).
  - `general.anova.twoway` — SAS and Stata manuals, 58
    patients, types I/II/III.
  - `general.anova.ancova` — printed SPSS output (Field).
  - `general.anova.manova` — Stata `manova` coated fabrics;
    SAS pottery output.
  - `general.posthoc.tukey` — Stata `pwcompare`, fertilizer
    data.
  - `general.posthoc.bonferroni` — printed SPSS Bonferroni
    output (Purdue course handout).
  - `general.posthoc.games_howell` — rstatix manual
    `games_howell_test` (ToothGrowth, printed to three
    significant figures).
  - `general.nonpar.mann_whitney` — NIST e-Handbook 7.3.5,
    wafer data.
  - `general.nonpar.wilcoxon` — Stata `signrank` fuel
    example; exact enumeration.
  - `general.nonpar.kruskal_wallis` — NIST e-Handbook
    7.4.1, investment-firm data.
  - `general.nonpar.friedman` — Hollander and Wolfe (1973)
    rounding times via the R `friedman.test` manual.
  - `general.nonpar.chi_square_goodness_of_fit` — R
    `chisq.test` example.
  - `general.corr.pearson` — Stata `correlate`/`pwcorr`
    automobile matrix; tuna data in the R `cor.test` manual.
  - `general.corr.spearman` — SciPy manual tied example;
    Stata `spearman` automobile examples.
  - `general.corr.kendall_tau_b` — R `cor.test` tuna example;
    SciPy manual tied example.
  - `general.corr.partial` — Stata `pcorr` automobile
    example.

## Independent recomputation (SciPy 1.17.1)

Seven IDs were additionally recomputed with SciPy 1.17.1 from
the printed data embedded in the crate tests; the catalog
source strings of these IDs now record the cross-check:

- `general.assumptions.shapiro_wilk`: W and p match the
  Shapiro-Wilk (1965)/SciPy values to printed precision on all
  three reference data sets.
- `general.corr.spearman`: tied example rho agrees to 1e-12
  (0.8207826816681233).
- `general.nonpar.mann_whitney`: U = 40 reproduced. SciPy's
  asymptotic p (0.188457) differs from the engine's 0.177646
  because SciPy applies a continuity correction; the engine's
  z = -1.348037 (tie-corrected, no correction) matches the
  NIST printed z, so this is a convention difference, not an
  error.
- `general.assumptions.levene`: mean and median F on the
  NIST GEAR batches agree to 1e-12.
- `general.assumptions.bartlett`: statistic recomputed from
  GEAR data 20.78587 vs NIST printed 20.78580 (printed
  rounding).
- `general.nonpar.friedman`: Q = 11.142857143 and p agree to
  1e-9.
- `general.anova.oneway`: SiRstv F = 1.180462374402 and both
  sums of squares reproduce the NIST certified values.

No disagreement beyond printed precision or documented
conventions was found, so no `reference-failure` issue was
raised. The remaining IDs rest on their printed-source
anchors in the crate tests (no independent implementation
was re-run for them in this audit). Harness-run reference
data (qa/reference-data) still awaits G3 (P-011/P-012);
METHODS-READINESS keeps `belum` for all 29 IDs accordingly.
