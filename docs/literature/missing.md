# Missing-value patterns (C-118 specification)

- Status: specification completed 2026-12-26 before implementation (B.3).
- Method, in A.8 order: `general.missing.pattern_analysis` (P1). The
  P2 and P3 identifiers of the `general.missing.*` family (mice, em,
  rubin_pooling, knn_imputation, hot_deck, regression_imputation,
  pattern_mixture_sensitivity) are out of scope for this task.

## Search log (2026-12-26)

| Purpose | Source opened | Verified |
|---|---|---|
| Missing-data patterns and mechanisms | Rubin (1976), "Inference and missing data", Biometrika 63 | the data are classified by missing-data patterns; a pattern records which values are observed and which are missing |
| Pattern framework | Little (1988), "A Test of Missing Completely at Random for Multivariate Data with Missing Values", JASA 83 | distinct patterns of missingness across the variables of a multivariate dataset (the test built on the patterns is not part of this method) |
| Printed per-variable values | R naniar `miss_var_summary` on the R `airquality` data (153 cases), as printed in the naniar reference pages | Ozone 37 missing (24.2%), Solar.R 7 (4.58%), Wind, Temp, Month and Day none |
| Printed pattern values | naniar documentation and visualisation gallery on the same data | Ozone and Solar.R missing together in 2 cases; 44 missing cells in all |

Prototype computations (Python) were used only to check readings of
the printed values above and to obtain full-precision constants for
the tests. They are not evidence for the printed anchors and are not
committed.

## Method (`general.missing.pattern_analysis`)

The method tabulates missingness over the requested variables. It is
the descriptive "patterns" table of a missing-value analysis: how
many cases are complete, how much each variable misses, and which
combinations of missingness occur with what frequency.

- Variables: a single slot `variables` with at least two variables of
  any storage type and any measurement level, in request order. Only
  presence or absence of a value is read; the values themselves never
  enter.
- Every case belongs to exactly one pattern, so no case is left out:
  a case is complete when it has a value for every requested
  variable, incomplete otherwise. Cases whose weight is missing or
  not positive do not count (the split-group convention of the
  framework).
- A pattern is written as a string of digits, one digit per requested
  variable in request order: `1` where the value is missing, `0`
  where it is present. The all-zero pattern is the complete pattern.
- Case weights are not supported: the counts are still shown, but
  every percentage cell is undefined for a weighted split group.
- Split groups are handled as in the other general methods: every
  table repeats per split group.

### Output tables

- `summary`, one row per split group: `n` cases, `n_complete` cases
  without any missing value, `n_incomplete` cases with at least one,
  and `percent_incomplete`.
- `variables`, one row per split group and variable (request order):
  the variable name, `n_missing` cases without a value, and
  `percent_missing` (100 * n_missing / n).
- `patterns`, one row per split group and observed pattern, ordered
  by decreasing frequency with ties broken by the pattern string in
  increasing order: the pattern, `n_missing` variables missing in the
  pattern, `frequency`, `percent` (100 * frequency / n), and
  `cumulative_percent` over the rows above within the group.

## Edge cases

- A variable that is missing for every case draws a warning and
  contributes a `1` to every pattern; the tables are still computed.
- A group without cases leaves the percentages undefined.
- A dataset in which nothing is missing produces one pattern (all
  zeros) at 100 percent and zero counts elsewhere.
- Duplicate variables in the slot are a validation error, as is a
  slot with fewer than two distinct variables.
