# Clustering (C-111 specification)

- Status: specification completed 2026-12-25 before implementation (B.3).
- Methods, in A.8 order: `general.cluster.kmeans`,
  `general.cluster.hierarchical` (both P1).

## Search log (2026-12-25)

| Purpose | Source opened | Verified |
|---|---|---|
| K-means definition and outputs | R manual `kmeans` | minimise the sum of squares from points to assigned centres; at the minimum every centre is the mean of its Voronoi set; Hartigan-Wong is the default algorithm, `nstart` random sets compete; returned components are `cluster`, `centers`, `totss`, `withinss`, `tot.withinss`, `betweenss`, `size`, `iter`; `k = 1` is allowed |
| Printed k-means values | Datanovia K-means lesson (reproduces R output; `scale(USArrests)`, `set.seed(123)`, `kmeans(df, centers = 4, nstart = 25)`) | sizes 16, 13, 8, 13; centres in scaled units printed to 7 digits (Murder/Assault/UrbanPop/Rape rows in the test); first assignments Alabama 3, Alaska 2, Arizona 2, Arkansas 3, California 2, Colorado 2. The printed centres weighted by the printed sizes average to 0 as they must on scaled data, confirming a genuine `kmeans` printout |
| Hierarchical definition | R manual `hclust` | agglomerative merging by the Lance-Williams update; methods `ward.D`, `ward.D2`, `single`, `complete`, `average` (UPGMA), `mcquitty`, `median`, `centroid`; `ward.D2` (squared dissimilarities, square-root heights) is the variant that implements Ward's (1963) criterion, following Murtagh and Legendre (2014) |
| Ward worked example | NumberAnalytics Ward guide (2026), a six-point hand computation | points A(1,1) B(2,1) C(1,3) D(6,5) E(7,5) F(7,7) merge in order AB, DE, ABC, DEF, then all together; costs Δ = 0.5, 0.5, 2.833, 2.833, 66.67 and `ward.D2` heights sqrt(2Δ) = 1, 1, 2.38, 2.38, 11.55 (rounded). The exact values (sqrt(17/3), sqrt(400/3)) were re-derived independently and are used as fixtures |
| Citations | `methods-bibliography.md` (C-109 to C-112 section) | Hartigan and Wong (1979), Lloyd (1982), Ward (1963), Murtagh and Legendre (2014); Lance and Williams (1967) DOI verified via Crossref on 2026-12-25 |

Prototype computations (Python/NumPy) were used only to check readings of printed
values and to derive the USArrests Ward first-merge fixture; they are not evidence
and are not committed.

## Shared conventions

- Both methods take the variables through one `variables` role with at least one
  numeric variable. A variable listed twice is a validation error.
- Observations are the complete cases (a case counts when every variable is
  present), numbered 1..n in dataset order. There is no pairwise option.
- Case weights are not supported (a set whose weights are not all 1 reports a
  reason in every cell).
- Split groups give one analysis per group.
- The optional `standardize` transform z-scores each variable with its sample
  standard deviation (denominator `n - 1`); a constant variable then makes the
  analysis undefined. Sums use `stat_math::summation`.

## K-means

Lloyd's iteration on the (optionally standardised) complete cases with the
requested number of clusters (option `clusters`, default 2, validated at least 1;
runtime-undefined when it exceeds the number of cases, except that 1 case with
1 cluster works). To make the result deterministic and reproducible — R's
random starts depend on its own generator — the iteration runs from several
fixed initialisations and the solution with the smallest total within-cluster
sum of squares wins (ties keep the earlier start):

1. the first `k` cases;
2. farthest-point traversal seeded at case 1;
3. farthest-point traversal seeded at the case farthest from the grand mean;
4. evenly spaced cases, indices `floor((i + 0.5) n / k)`;
5. farthest-point traversal seeded at cases `n/4`, `n/2`, `3n/4` (0-based).

Each Lloyd round assigns every case to its nearest centre (Euclidean; ties go
to the lowest centre index), moves the centre of any empty cluster to the case
farthest from its own centre, and recomputes centres as cluster means. Rounds
repeat until the assignments stop changing, at most 300 rounds.

Clusters are printed in descending size order (ties by smallest member case,
empty clusters last). Output tables: `cases`; `summary` (clusters, total,
within, and between sums of squares, iterations of the winning start);
`centers` (cluster, size, within sum of squares, and one centre column per
variable, in the analysed scale); `assignments` (case, cluster).

### Fixtures

On standardised `USArrests` with `k = 4` the optimum is the printed R solution:
sizes 16, 13, 8, 13 and centres (Murder, Assault, UrbanPop, Rape)
(-0.4894375, -0.3826001, 0.5758298, -0.26165379),
(0.6950701, 1.0394414, 0.7226370, 1.27693964),
(1.4118898, 0.8743346, -0.8145211, 0.01927104),
(-0.9615407, -1.1066010, -0.9301069, -0.96676331), with total within sum of
squares 56.40317345829282 (recomputed from the printed centres). Cluster labels
are a set: tests match centres as a set and check co-membership of the first six
states (Alabama with Arkansas; Alaska, Arizona, California, Colorado together).

## Hierarchical clustering

Agglomerative merging of the complete cases (optionally standardised) under the
requested linkage (option `linkage`, default `ward`) and dissimilarity (option
`distance`, default `euclidean`; `manhattan` also offered). Ward is the
`ward.D2` criterion: squared Euclidean dissimilarities updated by Lance-Williams
and heights reported as square roots; combining Ward with Manhattan is a
validation error. The other linkages update plain dissimilarities: single
(minimum), complete (maximum), average/UPGMA (size-weighted mean). At every
step the pair with the smallest dissimilarity merges; ties break by the
clusters' smallest member indices. Observation `i` has id `i`; the cluster
formed at step `s` has id `n + s`. Merge rows print the two child ids ordered
by smallest member, the height, and the resulting size.

Cutting the tree at the requested number of clusters (option `clusters`,
default 2) replays the merges until that many clusters remain and labels them
1.. by smallest member case. Output tables: `cases`; `merges` (step, left,
right, height, size); `assignments` (case, cluster; every cell undefined with
its reason when `clusters` exceeds the number of cases).

### Fixtures

The six-point Ward example above: merges (1,2), (4,5), (AB=7,3), (DE=8,6),
(9,10) with heights 1, 1, sqrt(17/3) = 2.3804761428476167 (twice), and
sqrt(400/3) = 11.547005383792516; cutting at 2 clusters gives {1,2,3} and
{4,5,6}. The same points under single linkage end at height sqrt(29), under
complete at sqrt(72) = 8.48528137423857, under average at 6.76561766709228
(the mean of the nine cross pairs). On unstandardised `USArrests` the first
Ward merges are cases 15+29 at height 2.2912878474779204, then 17+26, then
14+16 (algorithm-replication fixture).

## Edge cases

- No variables, a repeated variable, `clusters` below 1, Ward with Manhattan:
  validation errors.
- No complete cases: every statistic undefined (few-cases reason).
- K-means: `clusters` above the number of cases (reason); a constant variable
  with `standardize` (reason). One case with one cluster is the trivial
  solution.
- Hierarchical: fewer than two complete cases (no merges exist); `clusters`
  above the number of cases leaves the merge table valid but the assignments
  undefined.
- Weighted cases: a reason in every cell.

## P2 additions (C-213)

Four further methods join the P1 pair under the same shared conventions
(complete cases, one `variables` role, no case weights, split groups, optional
`standardize`): `general.cluster.gmm`, `general.cluster.dbscan`,
`general.cluster.kmedoids_pam`, and `general.cluster.silhouette_validation`.

### Gaussian mixtures (`general.cluster.gmm`)

A finite mixture of Gaussians fitted by expectation-maximisation
(Dempster, Laird & Rubin 1977) to the (optionally standardised) complete
cases. The requested number of components is option `clusters` (default 2,
at least 1, at most the number of cases); the covariance structure is option
`covariance` (default `full`; also `diagonal` and `spherical`, one variance
per component). Initial responsibilities come from the deterministic k-means
solution of the P1 method; each M-step refits weights, means, and covariances
from the responsibilities, and each E-step recomputes responsibilities from
log-densities (Cholesky factors, log-sum-exp normalisation). A relative ridge
of 1e-6 of the mean diagonal (scaled ×100 until the factorisation succeeds)
keeps covariances positive definite. Iterations stop when the
log-likelihood change is at most 1e-10 * (1 + |log-likelihood|), after at most
500 cycles. Components print in descending weight order (ties by smallest
assigned case). Output tables: `cases`; `summary` (components, log-likelihood,
BIC, AIC, iterations, converged yes/no; parameter counts are k - 1 weights,
k * p means, and k * p(p + 1)/2, k * p, or k covariance parameters for
full/diagonal/spherical); `components` (weight, hard-assignment size);
`means` (one column per variable, analysed scale); `assignments` (component,
largest responsibility as probability).

Fixture: two four-point squares (0,0), (1,0), (0,1), (1,1) and the same
shifted by (10,10). Every covariance type recovers means (0.5, 0.5) and
(10.5, 10.5) with weights 0.5 and log-likelihood -17.1578390867992 (densities
use the ridge 0.25 + 2.5e-7); BIC is 57.18953513207659 (full),
53.03065204871692 (diagonal), and 48.87176896535725 (spherical) at n = 8.
One component is the single-Gaussian fit at the grand mean.

### DBSCAN (`general.cluster.dbscan`)

Density-based clustering (Ester et al. 1996) on Euclidean distances of the
(optionally standardised) complete cases. Radius epsilon (option `epsilon`,
default 1.0, must be positive) and `min_points` (default 5, at least 1)
define core points: a case is core when at least `min_points` cases including
itself lie within epsilon. Clusters expand breadth-first from the first
unclaimed core point in dataset order; a border point joins the first cluster
that reaches it, and unreached non-core cases are noise. Output tables:
`cases`; `summary` (clusters excluding noise, noise cases, core points);
`assignments` (cluster number, 0 for noise, and kind core/border/noise).
Clusters print in discovery order.

Fixture: the six P1 points plus (20,20), at epsilon = 2.6 and
`min_points` = 2, give clusters {1,2,3} and {4,5,6} with case 7 noise and
the six fixture points core — the labels scikit-learn's DBSCAN prints for
the same data. With `min_points` = 5 every case is noise.

### PAM k-medoids (`general.cluster.kmedoids_pam`)

Partitioning around medoids under the chosen dissimilarity (option
`distance`, default `euclidean`; `manhattan` also offered) on the optionally
standardised complete cases. BUILD picks the medoid minimising the total
dissimilarity, then greedily adds the case that most reduces the total;
SWAP repeatedly applies the single best improving exchange of a medoid for a
non-medoid (ties keep the earliest pair) until none improves the total
dissimilarity (sum over cases of the distance to the assigned medoid).
Medoids print in descending cluster size order (ties by smallest member
case). Output tables: `cases`; `summary` (clusters, total dissimilarity,
swaps applied after BUILD); `medoids` (medoid case number, size);
`assignments` (cluster of the nearest medoid; ties go to the earlier printed
medoid).

Fixtures: the line 1, 2, 3, 10, 11, 12 with k = 2 (Euclidean or Manhattan)
give medoids at cases 2 and 5, sizes 3 and 3, total dissimilarity 4 after
1 swap; k = 1 gives the case-3 medoid with total 27. The six P1 points with
k = 2 give medoids at cases 1 and 5, total dissimilarity 6.0 after 1 swap,
and assignments {1,2,3} / {4,5,6} (recomputed independently in Python/NumPy).

### Silhouette validation (`general.cluster.silhouette_validation`)

Silhouette widths (Rousseeuw 1987) of a given partition: the `partition`
role takes one further variable of any type whose distinct values on the
complete cases are the clusters (it must differ from the analysis
variables). For each case, a is the mean dissimilarity (option `distance`,
default `euclidean`) to its own cluster and b the smallest mean dissimilarity
to another cluster; the width is (b - a) / max(a, b), and a singleton cluster
scores 0. At least two clusters among the complete cases are needed.
Output tables: `cases` (complete cases also require a partition value);
`summary` (clusters present, overall mean silhouette); `clusters` (partition
value, size, mean silhouette); `assignments` (partition value, silhouette).

Fixture: the pairs (0,0), (0,2) and (10,0), (10,2) give every width
(3 + sqrt(26)) / (5 + sqrt(26)) = 0.8019609728144304 under Euclidean distance
(the value scikit-learn's `silhouette_samples` prints), and 9/11 under
Manhattan. A lone third group scores 0.

### Edge cases (P2)

- GMM/PAM: `clusters` below 1 is a validation error; above the number of
  complete cases it is undefined with a reason. A constant variable with
  `standardize` is undefined with a reason.
- DBSCAN: epsilon not positive or `min_points` below 1 are validation
  errors. Standardising a constant variable is undefined with a reason;
  `min_points` above the case count simply leaves every case noise.
- Silhouette: a missing partition variable, or one duplicating an analysis
  variable, is a validation error. Fewer than two clusters among the complete
  cases, or fewer than two complete cases, is undefined with a reason.
- Weighted cases: a reason in every statistic cell, as in P1.

## References (P2 additions)

- Dempster, A. P., Laird, N. M., & Rubin, D. B. (1977). Maximum likelihood
  from incomplete data via the EM algorithm. Journal of the Royal Statistical
  Society: Series B (Methodological), 39, 1-22.
- Ester, M., Kriegel, H.-P., Sander, J., & Xu, X. (1996). A density-based
  algorithm for discovering clusters in large spatial databases with noise.
  In Proceedings of the 2nd International Conference on Knowledge Discovery
  and Data Mining (pp. 226-231). ACM.
- Park, H.-S., & Jun, C. H. (2009). A simple and fast algorithm for K-medoids
  clustering. Expert Systems with Applications, 36, 3336-3341.
- Rousseeuw, P. J. (1987). Silhouettes: A graphical aid to the interpretation
  and validation of cluster analysis. Journal of Computational and Applied
  Mathematics, 20, 53-65.

## References

- Hartigan, J. A., & Wong, M. A. (1979). Algorithm AS 136: A k-means clustering
  algorithm. Applied Statistics, 28, 100-108.
- Lloyd, S. P. (1982). Least squares quantization in PCM. IEEE Transactions on
  Information Theory, 28, 129-137.
- Ward, J. H. (1963). Hierarchical grouping to optimize an objective function.
  Journal of the American Statistical Association, 58, 236-244.
- Lance, G. N., & Williams, W. T. (1967). A general theory of classificatory
  sorting strategies: II. Clustering systems. The Computer Journal, 10,
  271-277.
- Murtagh, F., & Legendre, P. (2014). Ward's hierarchical agglomerative
  clustering method: Which algorithms implement Ward's criterion? Journal of
  Classification, 31, 274-295.
