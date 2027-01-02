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

## P2 additions (C-212)

### Canonical correlation analysis

Two sets on the complete cases (every variable of both sets present). With the
correlation blocks R11, R12, R22 of the pooled variables, the canonical
correlations are the singular values of the whitened cross-correlation
`R11^{-1/2} R12 R22^{-1/2}`, computed through the eigendecompositions of
`M M'` and `M' M` (M the whitened cross-correlation) and clamped to [0, 1];
a singular block is whitened by pseudoinverse (eigenvalues at or below
`peak * 1e-12` contribute zero), so roots beyond a block's rank are zero.
Canonical weights are `a = R11^{-1/2} u` and `b = R22^{-1/2} v` with the right
singular vectors sign-aligned per root; loadings are `R11 a` and `R22 b` (the
variable-variate correlations). Each root is oriented so the
largest-absolute loading of the variate is positive, per set. A constant
variable leaves every value undefined with its reason. Fixture (the R `USArrests` data, {Murder, Assault} against {UrbanPop,
Rape}): canonical
correlations 0.668386 and 0.273655; Murder loads 0.859059 and Assault
0.994700 on the first variate of their set; recomputed with NumPy 2.4.6 by
the eigenvalue route (the squared roots of `R11^{-1} R12 R22^{-1} R21`) and
by whitening SVD. With one variable per set the single root is |Pearson r|.

### Correspondence analysis

The two categorical variables (roles `row` and `column`) form a count table
on the complete cases; categories with a zero total in a group are dropped
for that group. With correspondence matrix P = N/n and margins r, c, the
standardized table `S = D_r^{-1/2} (P - r c') D_c^{-1/2}` is decomposed
through `S S'` and `S' S` (eigenvalues above `1e-14` of the largest are
kept, which drops the trivial zero dimension);
inertia is the squared singular values and the total inertia equals
Pearson's chi-squared over n. Principal coordinates are
`F = D_r^{-1/2} U Sigma` and `G = D_c^{-1/2} V Sigma`, sign-aligned through S
and oriented so the largest-absolute row coordinate of each dimension is
positive. The `dimensions` option (0 = all) limits the printed dimensions.
Fixture (counts [[10,3,5],[4,12,2],[6,2,14]], n = 58): singular values
0.576392 and 0.288912, total inertia 0.415698; recomputed with NumPy 2.4.6.

### Classical multidimensional scaling

The cases are points in the variables' Euclidean space (complete cases;
distances on the variables as recorded). From the squared distances D2,
`B = -1/2 J D2 J` (J the centring matrix) is eigendecomposed: every
eigenvalue is printed with its proportion of the positive sum, and the
coordinates of case i on dimension d are `V[i][d] * sqrt(eigenvalue_d)` for
the positive eigenvalues, oriented so the largest-absolute coordinate of
each dimension is positive. Identical cases give no positive eigenvalue and
a reason instead of coordinates. Fixture (first eight `USArrests` cases,
four raw variables): eigenvalues 24461.109285, 1683.772744, 649.443026,
24.764945 (the rest zero or negative); recomputed with NumPy 2.4.6.

### Parallel analysis

Horn's (1965) parallel analysis on the correlation eigenvalues of the
complete cases. For each split group, `replicates` datasets of independent
standard normal values with the same number of complete cases and variables
are simulated from the run's seeded streams (`Streams::new(rng_seed)` per
group), each reduced to its correlation eigenvalues in decreasing order.
Per component the table reports the data eigenvalue, the mean of the
simulated eigenvalues of the same rank, their `percentile` limit (linear
interpolation between the closest ranks, default 95), and the difference.
The data eigenvalues are exactly the PCA correlation eigenvalues; the
simulated means sum to the number of variables because every simulated
correlation matrix has trace k. No published fixture exists for the
simulation itself, so the descriptor claims property-level verification:
seeded runs agree, and on `USArrests` (50 cases, 4 variables) the first
simulated mean sits near 1.32 with the 95th-percent limit near 1.48 (NumPy
default_rng(0), 200 replicates), far below the data value 2.480242.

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
- Hotelling, H. (1936). Relations between two sets of variates. Biometrika, 28,
  321-377. DOI `10.2307/2333955` (C-212 addition).
- Hirschfeld, H. O. (1935). A connection between correlation and contingency.
  Mathematical Proceedings of the Cambridge Philosophical Society, 31, 520-524.
  DOI `10.1017/S0305004100013517` (C-212 addition).
- Torgerson, W. S. (1952). Multidimensional scaling: I. Theory and method.
  Psychometrika, 17, 401-419. DOI `10.1007/BF02288916` (C-212 addition).
- Gower, J. C. (1966). Some distance properties of latent root and vector methods
  used in multivariate analysis. Biometrika, 53, 325-338. DOI
  `10.2307/2333639` (C-212 addition).
- Horn, J. L. (1965). A rationale and test for the number of factors in factor
  analysis. Psychometrika, 30, 179-185. DOI `10.1007/BF02289447` (C-212
  addition).
- Buja, A., & Eyuboglu, N. (1992). Remarks on parallel analysis. Multivariate
  Behavioral Research, 27, 509-540. DOI `10.1207/s15327906mbr2704_2` (C-212
  addition).
