# `sem.eval`: PLS evaluation measures (C-132)

Seven evaluation measures computed on top of the path-weighted
PLS fit of `sem.pls` (see `docs/literature/sem-pls.md` for the
shared engine: score estimation, loadings, reliability
coefficients). All methods take the structural model from the
request, run per split group on complete cases, and report
per-group tables. Reflective-only measures (HTMT,
Fornell-Larcker, composite reliability, AVE) skip formative
and composite constructs.

## `htmt`

Heterotrait-monotrait ratio (Henseler et al. 2015) between
every pair of reflective constructs from the raw indicator
correlations: the mean heterotrait-heteromethod correlation
(all cross-construct indicator pairs) divided by the geometric
mean of the two monotrait-heteromethod means (within-construct
indicator pairs). Reported empty for single-indicator
constructs or non-positive monotrait means. No bootstrap
inference; benchmarks 0.85/0.90 apply to the point estimate.

## `fornell_larcker`

Per reflective pair: the correlation of the PLS scores against
each construct's square-root AVE, with `ok` = 1 when both
square-root AVEs exceed the absolute correlation (Fornell &
Larcker 1981). AVE comes from the squared loadings of the
fit. The criterion is retained for reporting compatibility;
HTMT is the sharper discriminant-validity check.

## `blindfolding_q2`

Stone-Geisser Q2 (Stone 1974; Geisser 1974) by cross-validated
redundancy. Omission is row-wise here: with omission distance
`distance` (default 7, at least 2), round r holds out every
D-th case (indices r mod D), refits the PLS model on the
retained cases, and predicts the held-out indicators through
the structural equations (predecessor scores propagated via
the path coefficients, indicators via loadings and training
means/sds). Every case is predicted exactly once. Per
construct and per indicator, Q2 = 1 - SSE/SSO with SSO from
the full-sample indicator means. Only endogenous constructs
(those with predecessors) are reported.

## `cross_loadings`

Pearson correlation of every standardized indicator with
every construct score, with a flag marking the indicator's own
construct (where the value reproduces the PLS loading).
Discriminant validity fails for an indicator when a foreign
entry exceeds its own loading.

## `composite_reliability`

Composite reliability rho_c per reflective construct from the
PLS loadings on standardized indicators:
(sum lambda)^2 / ((sum lambda)^2 + sum(1 - lambda^2))
(Fornell & Larcker 1981). Reuses the reliability machinery of
the shared engine (the same value as `rho_c` in
`sem.pls.pls_sem`).

## `ave`

Average variance extracted per reflective construct: the mean
squared loading, reported with its square root (the
quantity the Fornell-Larcker criterion compares against score
correlations).

## `f_squared`

Cohen's f2 (Cohen 1988) per structural path: with scores from
the full fit, R2 of the outcome regressed on all its
predictors (`r2_incl`) versus all but the focal predictor
(`r2_excl`, by refitting the OLS on the remaining scores, not
the PLS model); f2 = (R2incl - R2excl) / (1 - R2incl).
Benchmarks 0.02/0.15/0.35 (small/medium/large) apply to the
point estimate; no inference is performed.

## Anchors

Synthetic model identical to `sem.pls` (n=300, seed 20240607).
Direct numpy implementation of the formulas above:

- HTMT: A-B `0.51789714`, A-C `0.78095305`, C-D `0.77173036`;
  A-C heterotrait mean `0.57119624`, monotrait A `0.67441815`.
- Fornell-Larcker: A-C score correlation `0.69644314` against
  sqrt-AVE A `0.88500983` and C `0.92862223` (criterion met);
  A-B correlation `0.43836570`.
- Blindfolding (D=7): Q2 of A `0.10094912` (SSE `993.63633393`,
  SSO `1105.20590093`), B `0.22019046`, C `0.09240614`,
  D `0.05325225`; first A indicator Q2 `0.12522286`.
- Cross-loadings: A.a1 on A `0.89673415`, on C `0.63269012`,
  on E `0.38267247` against own flag 1.
- Composite reliability: A `0.91548585`, C `0.94945616`,
  M `0.92959120`.
- AVE: A `0.78324241` (sqrt `0.88500983`), C `0.86233925`,
  M `0.86856183`.
- f2: `A->C 0.66497114` (R2 incl `0.54289946`, excl
  `0.23894080`), `E->A 0.18649062` (excl `0.0`),
  `A->D 0.02714643`.

## Divergences

- Blindfolding omits whole cases instead of the staggered
  single cells of SmartPLS, and predicts by redundancy only
  (no cross-validated communality); Q2 values are therefore
  not numerically identical to SmartPLS blindfolding output.
- HTMT and f2 are point estimates without bootstrap or
  permutation inference; Fornell-Larcker and cross-loadings
  are reported descriptively as in the classic criteria.
- f2 exclusions refit only the outcome regression on fixed
  scores (the standard PLS f2 definition), not the whole PLS
  model without the path.
- Higher-order constructs are rejected by the shared model
  reader (no repeated-indicator score reconstruction).
