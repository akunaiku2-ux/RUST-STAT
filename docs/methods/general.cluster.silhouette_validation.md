# Silhouette validation

Method ID: `general.cluster.silhouette_validation`. Profiles: `neutral`, `spss`, `stata`.

Silhouette widths of a given partition on complete cases: per-cluster means, the overall mean, and per-case values.

## When to use it

Use it to judge a partition you already have — for example one produced by k-means or hierarchical clustering and stored as a variable — by how well each case fits its own cluster compared with the nearest other cluster. Widths near 1 are well clustered, near 0 borderline, and negative values point to misassigned cases; the overall mean summarises the partition, and per-cluster means show which clusters hold together.

## Assumptions

- Only complete cases count: a case needs every analysis variable present and a value on the `partition` variable.
- The `partition` variable may be of any type; its distinct values on the complete cases are the clusters. It must differ from the analysis variables, and at least two clusters must be present, otherwise a reason is shown.
- A case in a singleton cluster scores 0. Distances follow the `distance` option; set `standardize` to `true` to z-score each variable first (a constant variable then makes the analysis undefined).
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Partition | `partition` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Distance | `distance` | `euclidean`, `manhattan` | `euclidean` |
| Standardize variables | `standardize` | `true` or `false` | `false` |

## Output

- `cases`: complete cases and incomplete cases.
- `summary`: the number of clusters present and the overall mean silhouette width.
- `clusters`: one row per partition value with its size and mean silhouette width.
- `assignments`: one row per complete case with its partition value and its silhouette width.

## References

- Rousseeuw, P. J. (1987). Silhouettes: A graphical aid to the interpretation and validation of cluster analysis. Journal of Computational and Applied Mathematics, 20, 53-65. <https://doi.org/10.1016/0377-0427(87)90125-7> Used for: Silhouette widths and their average as a partition validation measure.

## Verification

T2, compared with published values.

- Two symmetric pairs (0,0), (0,2) against (10,0), (10,2): every silhouette equals (3 + sqrt(26)) / (5 + sqrt(26)) = 0.8019609728144304; see docs/literature/cluster.md
