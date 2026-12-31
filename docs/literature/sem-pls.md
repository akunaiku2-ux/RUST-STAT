# `sem.pls`: PLS path modelling (C-130)

Specification for the fourteen P1 methods of `sem.pls` (part
1/2; `nca` follows as C-131). The structural model — constructs
with their indicator columns and measurement modes, structural
paths and moderations — is supplied in the request (`model`),
not through variable slots. Rows are complete cases over all
indicators; case weights are rejected.

## The PLS algorithm (shared engine)

Indicators are standardized per construct (mean 0, sample
standard deviation). Outer weights start at 1 and iterate:

- outer scores are the weighted sums, re-standardized;
- inner proxies use the **path weighting scheme**: for each
  predecessor the inner weight is its OLS coefficient in the
  regression of the construct on its predecessors, for each
  successor the correlation of the two scores;
- Mode A (reflective) updates each weight to the covariance of
  the indicator with the inner proxy; Mode B (formative and
  composite) updates weights to the OLS coefficients of the
  proxy on the block indicators;
- weight signs are aligned with the current score each
  iteration; stopping is at a maximum absolute weight change
  below `1e-10` (at most 1000 iterations).

Final path coefficients are OLS regressions of each endogenous
score on its predecessors; `R2` comes from the same regressions.

Measurement quality for reflective constructs: outer loadings
(correlations of indicators with scores), Cronbach's alpha
(from the indicator correlation matrix), composite reliability
`rho_c = (sum lambda)^2 / ((sum lambda)^2 + sum(1 - lambda^2))`,
average variance extracted (mean squared loading), and the
Dijkstra–Henseler coefficient

```text
rho_A = (w'w)^2 * w'(S - diag(S)) w
        / (w'Sw * ((w'w)^2 - sum w_i^4)),
```

with `S` the indicator correlation matrix (unit-variance
normalisation of the weights is implicit in the formula).

## `pls_sem`

Reports structural paths, outer loadings and weights, and
per-construct alpha, `rho_c`, AVE, `rho_A` and `R2`.

## `plsc`

Consistent PLS (Dijkstra & Henseler 2015): construct
correlations are disattenuated with the reliabilities above
(formative/composite constructs count as perfectly reliable;
reliabilities are clamped to `(0, 1]` as a numerical guard),
path coefficients are re-estimated from the corrected
correlations, and reflective loadings are corrected by
division with `sqrt(rho_A)`.

## `bootstrap`

Nonparametric row bootstrap (`reps` default 1000, `seed`
default 12345; splitmix64 stream). Reports the original
estimate, bootstrap standard error (sample sd of the kept
replicates), z and p from the normal approximation, and the
2.5%/97.5% percentile interval, for every path and loading.
Non-converged replicates are skipped.

## `mediation`

Enumerates every simple directed path of the structural
model. For each ordered pair it reports the direct effect
(if an edge exists), each specific indirect effect, and the
total effect, with each component's share of the total.

## `moderation`

For each moderation in the model, following its approach:
two-stage (the product of the stage-1 scores as a
single-indicator interaction construct) or product-indicator
(all pairwise products of the standardised indicators). The
interaction path coefficient and the two main effects are
reported from the extended model.

## `quadratic`

Two-stage squared-score terms: for each endogenous construct,
one extended model adds a squared-score construct for every
predictor; the quadratic path coefficients are reported.

## `higher_order`

Repeated indicators: the higher-order block consists of the
lower-order indicators. Two-stage: stage 1 fits the model
with higher-order paths expanded onto the lower-order
constructs; stage 2 uses the lower-order scores as the
higher-order indicators and drops the lower-order constructs.
All higher-order constructs in a model must share one
approach; paths cannot be placed directly on lower-order
constructs in stage 2.

## `mga`

Per-group fits over the dataset split groups, plus a
permutation test (`reps`, `seed`) of every path difference
against the first group: group labels are shuffled, both
models refitted, and the p-value is the share of permuted
differences at least as large in absolute value.

## `micom`

Steps 2–3 of MICOM for exactly two groups (step 1, configural
invariance, is a modelling assumption and is not tested).
Step 2: for each construct the minimum, over groups, of the
correlation between scores from pooled weights and scores
from group weights; permutation p-value from the share of
permuted `c` values at or below the observed one. Step 3:
differences of composite means and log variance ratios from
pooled scores, with two-sided permutation p-values.

## `fimix`

FIMIX-PLS style EM over segment-specific structural
regressions on the pooled scores: observation densities are
products of normal densities over the endogenous constructs
(no intercepts, scores are standardised). Responsibilities
start from a seeded random equal partition; segment sizes are
the hard assignments at convergence. `segments` (default 2)
and `seed` options.

## `copula_endogeneity`

Gaussian copula control function: each endogenous score is
regressed on its predecessors plus, for every endogenous
predecessor, the copula term `Phi^-1(rank/(n+1))` of that
predecessor (average ranks). Reports the original and
corrected coefficients and the copula coefficients.

## `plspredict`

K-fold cross-validation (`folds` default 10, `seed`): models
are refitted per training fold; test scores for exogenous
constructs come from their indicators, endogenous scores are
predicted structurally in topological order, and indicator
predictions are `mean + sd * loading * score`. Per indicator:
RMSE, MAE, the naive-benchmark RMSE (training mean), and
`Q2predict = 1 - MSE/MSE_naive`.

## `cvpat`

Same folds and PLS predictions as `plspredict`, compared
against two benchmarks: the naive training mean and a linear
model of each endogenous indicator on all indicators of its
ancestor constructs. Per construct and overall it reports the
average loss difference (benchmark minus PLS), its t-type
statistic with a normal-approximation p-value.

## `ipma`

For a target construct (`target` option; default the first
sink construct in model order): importance is the total
effect of every construct on the target; performance is the
mean of the construct's raw composite min–max rescaled to
0–100.

## `nca`

Necessary condition analysis (Dul 2016) over the PLS scores of
every direct structural path `X->Y` (bivariate necessity logic;
other causes cannot compensate a missing necessary condition).
Ceiling points are the upper-left records of the scatter:
sorting by `X` ascending (largest `Y` per distinct `X`), the
points whose `Y` exceeds every `Y` at a smaller `X`. The
CE-FDH ceiling is the step function through those points
(extending horizontally to the next point, and flat to the
right edge); it envelops every case. The CR-FDH ceiling is
the least-squares line through the ceiling points; its
accuracy is the percentage of cases on or below the line. The
necessity effect size is the ceiling zone (area above the
ceiling, within the scope rectangle spanned by the score
ranges) divided by the scope, for both ceilings (CR-FDH area
clipped at the scope edges). Benchmarks: 0.1 small, 0.3
medium, 0.5 large. Significance follows Dul et al. (2020):
outcome scores are reshuffled against the predictor scores
(`reps` permutations, `seed` stream) and the p-value is the
share of permuted effects at least the observed one. The
bottleneck table inverts the CE-FDH steps: for outcome levels
0, 10, ..., 100 percent of the outcome score range, the
minimum predictor level (percent of its range) whose ceiling
step first reaches that outcome.

## Anchors

Synthetic model (n=300, seed 20240607): `E` formative;
`A`, `B`, `C`, `D`, `M` reflective (loading patterns 0.70–0.88
in the DGP); paths `E->A`, `E->B`, `A->B`, `A->C`, `B->C`,
`C->D`, `A->D`, `M->C`; moderation `M` on `A->C`; group split
`g` (the `A->C` coefficient is 0.38 in group 0 and 0.63 in
group 1 in the DGP; `A` and `B` shocks are skewed chi-square
draws). Direct numpy implementation of the formulas above:

- Paths (PLS): `E->A 0.39645723`, `E->B 0.46596354`,
  `A->B 0.25363109`, `A->C 0.61449106`, `B->C 0.20347553`,
  `C->D 0.57166529`, `A->D 0.16474702`, `M->C 0.14988836`;
  R2: A `0.15717834`, B `0.37515963`, C `0.54289946`,
  D `0.48512502`.
- Reliability of A: alpha `0.86138589`, rho_c `0.91548585`,
  AVE `0.78324241`, rho_A `0.86491126`. Loading A.a1
  `0.89673415`; weight E.e1 `0.43084068`.
- PLSc: `A->C 0.69519665`, `C->D 0.66751765`; corrected
  loading A.a1 `0.96422400`.
- Bootstrap (200 reps, seed 42): `A->C` SE `0.08184760`,
  CI `[0.43316752, 0.74213752]`; loading A.a1 SE
  `0.01686122`.
- Mediation: indirect `A->C->D 0.35128321`, total `A->D
  0.54553257`, indirect `E->A->C->D 0.13926877`.
- Moderation on `A->C`: two-stage interaction `0.04112192`;
  product-indicator `-0.10262081`.
- Quadratic: `A^2->C 0.36092448`, `C^2->D 0.14819888`.
- Copula: corrected `A->C 1.23174483` (copula coefficient
  `-0.71371857`), corrected `C->D 0.77956542`.
- IPMA (target D): importance of A `0.54553257`, performance
  `25.74644612`; importance of E `0.27048116`, performance
  `57.41717982`.
- MGA (200 permutations, seed 7): `A->C` group values
  `0.65574440` / `0.56873289`, difference `-0.08701151`,
  p `0.7200`; `E->B` difference `0.20394190`, p `0.0300`.
- MICOM (200 permutations, seed 11): c(A) `0.99985268`
  (p `0.3800`); B mean difference `-0.38179908` (p `0.0100`),
  log variance ratio `-0.39663493` (p `0.0250`).
- FIMIX (2 segments, seed 3): sizes 281/19; `A->C` segment
  coefficients `0.31409774` / `0.84075400`.
- PLSpredict (5 folds, seed 5): C.1 RMSE `1.25212331`, MAE
  `0.87246999`, naive RMSE `1.31224332`, Q2predict
  `0.08953038`; D.2 RMSE `1.00928020`.
- CVPAT (5 folds, seed 5): overall ALD vs naive `0.14323924`
  (t `10.71828629`), vs linear `-0.21901084`.
- NCA (200 permutations, seed 7): `A->C` d CE-FDH `0.53893350`,
  d CR-FDH `0.43808056`, both p `0.0000`, CR accuracy `95.0`;
  `E->A` d CE-FDH `0.35589278` (p `0.2000`); `M->C` d CR-FDH
  `0.22443480` (p `0.5400`); bottleneck for C at 50% requires
  A at `70.17737876` percent of its range.

Higher-order model (n=250, seed 777): lower-order `A2`, `B2`
under reflective `H`, `E2->H`, `H->D2`. Repeated indicators:
`E2->H 0.10671387`, `H->D2 0.43460486`, first H loading
`0.64493979`. Two-stage: `E2->H 0.10654579`,
`H->D2 0.43422241`, H weights `0.31207651`, `0.36441741`.

## Divergences

- Inner estimation is the path weighting scheme only (no
  centroid or factorial schemes); outer estimation is Mode A
  for reflective and Mode B for formative/composite blocks.
- No discriminant-validity criteria (Fornell–Larcker, HTMT),
  no overall fit measures (SRMR, d_G, d_ULS), no blindfolding
  Q², and no consistent-bootstrap corrections in `plsc`
  (bootstrap is plain nonparametric on the PLS fit).
- FIMIX-PLS segments only the structural regressions on
  pooled scores (measurement weights are not re-estimated per
  segment), uses no intercepts, and takes the segment count
  from the option rather than information criteria.
- CVPAT is the observation-level paired-loss t statistic
  against naive and linear-regression benchmarks, not the
  fold-wise bootstrap-t of Liengaard et al.; the linear
  benchmark pools the indicators of all ancestor constructs.
- MGA uses permutation tests (not Henseler's nonparametric
  bootstrap comparison); MICOM step 1 is assumed, and
  compositional invariance uses the minimum correlation
  across the two groups.
- Weighted samples, missing-data imputation and standardized
  (rescaled) latent-variable scores for reporting are not
  supported.
- NCA runs only on direct structural paths (no total-effect
  pairs), reports the bottleneck under the CE-FDH ceiling
  only, and uses the upper-left corner (presence of X
  necessary for presence of Y); other corners and alternative
  ceiling techniques are not offered.

## P-106 audit

The 15 `sem.pls` IDs (C-130/C-131) and 7 `sem.eval` IDs (C-132)
were audited on 2026-12-31: every catalog `verification` entry
states plainly that the evidence is a direct numpy implementation
on synthetic data with the anchor values printed in the spec —
no catalog entry claims published values that were not reproduced.
No established open-source PLS-SEM implementation is available in
the sandbox (seminr/plspm are R-only; SmartPLS is proprietary;
semopy covers covariance-based ML only), so no external
cross-check of the PLS family could be run; the independent
numpy twins remain the evidence, at the T2 level claimed
consistently across the catalog. Harness-run reference data
(qa/reference-data) still awaits G3 (P-011/P-012). No
`reference-failure` issue arose.
