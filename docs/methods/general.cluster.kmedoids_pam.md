# PAM k-medoids

Method ID: `general.cluster.kmedoids_pam`. Profiles: `neutral`, `spss`, `stata`.

PAM k-medoids clustering on complete cases: medoids, sizes, total dissimilarity, and assignments under a chosen distance.

## When to use it

Use it to partition the complete cases around representative cases (medoids) instead of cluster means — robust when clusters are skewed, contain outliers, or the dissimilarity is not Euclidean. Every cluster is represented by one of its own cases, and cases join the nearest medoid under the chosen `distance`.

## Assumptions

- Only complete cases count. Distances follow the `distance` option (Euclidean by default, Manhattan also offered); set `standardize` to `true` to z-score each variable first (a constant variable then makes the analysis undefined).
- The deterministic BUILD phase picks a first medoid minimising total dissimilarity and greedily adds medoids; SWAP then applies the single best improving exchange until none remains, so repeated runs agree. The optimum is local to BUILD, not a proven global optimum.
- Medoids are printed in descending cluster size order. Their labels are a set with no intrinsic order.
- `clusters` must be at least 1 and no more than the number of complete cases.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of clusters | `clusters` | whole number, at least 1 | `2` |
| Distance | `distance` | `euclidean`, `manhattan` | `euclidean` |
| Standardize variables | `standardize` | `true` or `false` | `false` |

## Output

- `cases`: complete cases and incomplete cases.
- `summary`: the requested clusters, the total dissimilarity to the assigned medoids, and the number of improving swaps after BUILD.
- `medoids`: one row per cluster with the medoid's case number and the cluster size.
- `assignments`: one row per complete case with its cluster number.

## References

- Park, H.-S., & Jun, C. H. (2009). A simple and fast algorithm for K-medoids clustering. Expert Systems with Applications, 36, 3336-3341. <https://doi.org/10.1016/j.eswa.2008.01.039> Used for: Medoids as cluster centres and the BUILD/SWAP exchanges of PAM.

## Verification

T2, compared with published values.

- One-dimensional fixture 1, 2, 3, 10, 11, 12 with k = 2: medoids at cases 2 and 5 with total dissimilarity 4; see docs/literature/cluster.md
