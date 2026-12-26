# Hierarchical clustering

Method ID: `general.cluster.hierarchical`. Profiles: `neutral`, `spss`, `stata`.

Agglomerative hierarchical merging of complete cases under a chosen linkage and distance: merge sequence, heights, and a dendrogram cut into a chosen number of clusters.

## When to use it

Use it to build a dendrogram of complete cases through the `variables` role by repeatedly merging the two closest clusters. The `merges` table is the tree in tabular form: each row joins two clusters at a height, and observation ids 1..n refer to the complete cases in order while the cluster formed at step `s` gets id `n + s`. The `clusters` option cuts the tree into that many flat groups in `assignments`, which is the usual way to read a partition off the hierarchy.

## Assumptions

- Only complete cases are clustered.
- `ward` (the default) is Ward's minimum-variance criterion in its `ward.D2` form: squared Euclidean dissimilarities, Lance-Williams updates, and heights reported as square roots. `complete`, `single`, and `average` (UPGMA) merge on plain dissimilarities. Ward requires Euclidean distance; `manhattan` is available for the other linkages.
- Distances are computed on the variables as recorded unless `standardize` z-scores them first; with variables on very different scales, standardisation (or choosing variables deliberately) matters.
- Ties between equally dissimilar pairs break by the clusters' smallest member cases, so the tree is deterministic. Heights are nondecreasing for the offered linkages.
- At least two complete cases are needed for any merge; `clusters` must be between 1 and the number of complete cases for the assignments (the merge table stays valid when it is not).
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Linkage | `linkage` | `ward`, `complete`, `single`, `average` | `ward` |
| Distance | `distance` | `euclidean`, `manhattan` | `euclidean` |
| Number of clusters | `clusters` | whole number, at least 1 | `2` |
| Standardize variables | `standardize` | `true` or `false` | `false` |

## Output

- `cases`: complete cases and incomplete cases.
- `merges`: one row per merge with its step, the ids of the two merged clusters (ordered by smallest member case), the height, and the resulting cluster size.
- `assignments`: one row per complete case with its cluster in the cut at `clusters` groups, labelled by smallest member case.

## References

- Ward, J. H. (1963). Hierarchical grouping to optimize an objective function. Journal of the American Statistical Association, 58, 236-244. <https://doi.org/10.1080/01621459.1963.10500845> Used for: The minimum-variance criterion for hierarchical merging.
- Lance, G. N., & Williams, W. T. (1967). A general theory of classificatory sorting strategies: II. Clustering systems. The Computer Journal, 10, 271-277. <https://doi.org/10.1093/comjnl/10.3.271> Used for: The Lance-Williams dissimilarity update formula.
- Murtagh, F., & Legendre, P. (2014). Ward's hierarchical agglomerative clustering method: Which algorithms implement Ward's criterion? Journal of Classification, 31, 274-295. <https://doi.org/10.1007/s00357-014-9161-z> Used for: The ward.D2 variant that implements Ward's 1963 criterion.

## Verification

T2, compared with published values.

- Six-point Ward example computed by hand: merge heights 1, 1, 2.3804761428476167, 2.3804761428476167, 11.547005383792516; see docs/literature/cluster.md
