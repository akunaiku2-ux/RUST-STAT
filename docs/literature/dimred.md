# Dimension reduction (C-110 specification)

- Status: specification completed 2026-12-25 before implementation (B.3).
- Methods, in A.8 order: `general.dimred.efa`, `general.dimred.pca` (both P1).

## Search log (2026-12-25)

| Purpose | Source opened | Verified |
|---|---|---|
| PCA definition, rotation, scaling | R manual `prcomp` | singular value decomposition of the centred (and optionally scaled) data; `sdev` is the square root of the eigenvalues of the covariance or correlation matrix; `rotation` holds the eigenvectors; signs are arbitrary across programs |
| Printed PCA values | R `prcomp` summaries as reproduced in course materials and forums (the manual page prints no numbers) | `USArrests` with scaling: standard deviations 1.5749, 0.9949, 0.59713, 0.41645; proportions 0.62006, 0.24744, 0.08914, 0.04336; rotation column 1 absolute values Murder 0.536, Assault 0.5832, UrbanPop 0.2782, Rape 0.5434. Without scaling: standard deviations 83.732, 14.2124, 6.4894, 2.48279 |
| EFA extraction | R manual `fa` (psych) | principal-axis factoring iterates communalities (by default started from squared multiple correlations) until they stop changing; `nfactors` defaults to 1; varimax is an orthogonal rotation, oblimin the psych default oblique one |
| EFA printed example | Stata manual `factor` description (search extract of `[MV] factor`; the manual PDF itself refused connection in this session) | principal-factor extraction sets communalities to squared multiple correlations (`pf`), iterated principal factor re-estimates them (`ipf`); rotations offered are varimax and promax; the example data (568 background-questionnaire cases) are not available here, so no fixture is taken from it |
| Rotation criterion | Kaiser (1958) record; Bernaards & Jennrich (2005) record | varimax maximises the variance of squared loadings within each factor, with Kaiser normalisation by communality |
| Citations | `methods-bibliography.md` (C-109 to C-112 section) | Pearson (1900), Kaiser (1958), Kaiser (1974), Jennrich & Sampson (1966), Bernaards & Jennrich (2005), Horn (1965), Joreskog (1967) |

Prototype computations (Python/NumPy) were used only to check readings of printed values
and to derive algorithm-replication fixtures for the EFA (which has no printed anchor with
available data); they are not evidence and are not committed.

## Shared conventions

- Both methods take the variables through one `variables` role with at least two numeric
  variables. A variable listed twice is a validation error.
- Only complete cases count (a case contributes when every variable is present), as for
  the reliability coefficients: there is no pairwise option, because the correlation and
  covariance matrices must come from one case set.
- Case weights are not supported (a set whose weights are not all 1 reports a reason in
  every cell), the standing convention of C-107 to C-109.
- Split groups give one analysis per group.
- Eigenvalues and eigenvectors come from `stat_linalg::SymmetricEigen` (Householder plus
  QR), whose column signs are normalised so the largest-absolute entry of each
  eigenvector is positive; this makes every printed sign deterministic. Sums use
  `stat_math::summation`.
- Factor and component scores are out of scope for P1: score estimators (regression,
  Bartlett, Thurstone) disagree by construction, and the loadings are the primary
  deliverable. Oblique rotation (oblimin, promax) is likewise out of scope; the EFA
  offers orthogonal rotation only.

## Principal component analysis

Let S be the sample covariance matrix of the complete cases (denominator `n - 1`), or
the correlation matrix R when the `correlation` option is true (the default in SPSS and
Stata `pca`; R `prcomp` defaults to the covariance form with `scale. = FALSE`, so the
option is exposed). With eigendecomposition `S = V diag(e) V'` (eigenvalues in
decreasing order):

- eigenvalue table: each eigenvalue, its proportion of the trace, and the cumulative
  proportion;
- loadings: `V sqrt(e)` for the first `components` components (option `components`,
  0 = all; for the correlation form these are the variable-component correlations;
  Stata `pca` prints the same scaled loadings).

### Fixtures

The R `USArrests` data (50 states; Murder, Assault, UrbanPop, Rape), correlation form:

- eigenvalues 2.480241579149493, 0.9897651525398417, 0.35656318058082986,
  0.1734300877298358 (square roots 1.5749, 0.9949, 0.5971, 0.4164 as printed);
- proportions 0.620060, 0.247440, 0.089140, 0.043360 (printed);
- loading of Murder on PC1 0.8440 (eigenvector absolute value 0.536 as printed).

Covariance form: eigenvalues 7011.114851023598, 201.99236632261423, 42.11265075533867,
6.164246184163199 (square roots 83.7324, 14.2124, 6.4894, 2.4828 as printed).

## Exploratory factor analysis

Iterated principal-axis factoring of the correlation matrix R with `m` factors
(option `factors`, default 1, validated `1 <= m < k` where k is the number of
variables):

1. Start from squared multiple correlations `h2_j = 1 - 1/(R^{-1})_{jj}`, capped at
   0.999999 (a Heywood guard; also the iteration cap below).
2. Replace the diagonal of R by the current communalities, take the m largest
   eigenpairs, and set loadings `L = V_m sqrt(E_m)`.
3. Set communalities to the row sums of squares of L (capped as above) and repeat
   until the largest communality change is below 1e-12, at most 1000 iterations.
   A retained eigenvalue that is not positive, a singular R, or non-convergence
   leaves every statistic undefined with its reason.

Rotation (option `rotation`, default `varimax`; `none` keeps the extracted orientation):
Kaiser's varimax on communality-normalised loadings, by pairwise plane rotations
(Kaiser, 1958): for each pair of factors the angle maximising the varimax criterion
is applied, sweeping all pairs until the largest rotation in a sweep is below 1e-10
(at most 1000 sweeps). Rows with zero communality are left unnormalised. Factors are
then ordered by descending sum of squared loadings, and each column is sign-flipped
so its largest-absolute loading is positive. Orthogonal rotation preserves every
communality and the total sum of squared loadings.

Output tables: correlation-matrix eigenvalues (context for choosing m), per-factor
sum of squared loadings with proportion and cumulative proportion of the total
variance (of k variables), and the loading matrix with communality and uniqueness
(`1 - h2`) per variable.

### Fixtures (algorithm replication, not published values)

On `USArrests` with `m = 2`, unrotated loadings are Murder (0.867510, -0.384386),
Assault (0.892424, -0.072028), UrbanPop (0.336822, 0.579167), Rape (0.766764,
0.264308); after varimax they are Murder (0.948738, 0.014869), Assault (0.840359,
0.308879), UrbanPop (0.062878, 0.667030), Rape (0.585230, 0.561509), with sums of
squared loadings 1.952755 and 0.855849. These values pin the algorithm (SMC start,
iteration, pairwise varimax); they are verified in the tests against an independent
prototype of the same formulas, and the descriptor claims only property-level
verification (see the readiness note).

## Output design

Both methods report, per split group:

- `cases`: complete cases and incomplete cases;
- `eigenvalues`: component or factor number, eigenvalue, proportion, cumulative
  proportion (PCA: of the analysed matrix; EFA: of the correlation matrix);
- PCA `loadings`: one row per variable, columns `component1` ... for the retained
  components. EFA `factors`: one row per factor with SS loadings, proportion,
  cumulative. EFA `loadings`: one row per variable with `factor1` ... columns,
  communality, uniqueness.

## Edge cases

- Fewer than two variables, a repeated variable, or (EFA) `factors` outside
  `1..k-1`, or (PCA) `components` above the number of variables: validation error.
- Fewer than two complete cases: every statistic carries the few-cases reason.
- A constant variable: PCA on the covariance form still runs (its row and column are
  zero); the correlation form, and the EFA, carry the constant-variable reason.
- EFA: singular correlation matrix (SMC start undefined), a non-positive retained
  eigenvalue of the reduced matrix, or PAF non-convergence within 1000 iterations:
  undefined with its reason.
- Weighted cases: a reason in every cell.

## References

- Pearson, K. (1900). On the criterion that a given system of deviations from the
  probable in the case of a correlated system of variables is such that it can be
  reasonably supposed to have arisen from random sampling. Philosophical Magazine,
  50, 157-175.
- Kaiser, H. F. (1958). The varimax criterion for analytic rotation in factor
  analysis. Psychometrika, 23, 187-200.
- Kaiser, H. F. (1974). An index of factorial simplicity. Psychometrika, 39, 31-36.
- Bernaards, C. A., & Jennrich, R. I. (2005). Gradient projection algorithms and
  software for arbitrary rotation criteria in factor analysis. Educational and
  Psychological Measurement, 65, 676-696.
