# DBSCAN clustering

Method ID: `general.cluster.dbscan`. Profiles: `neutral`, `spss`, `stata`.

Density-based DBSCAN clustering on complete cases: core points, clusters, and noise for a chosen radius and minimum point count.

## When to use it

Use it to find clusters of arbitrary shape and to leave outliers unassigned, through the `variables` role. Cases in dense regions form clusters; isolated cases are reported as noise instead of being forced into a cluster. Set `epsilon` to the radius within which cases still belong to one dense neighbourhood and `min_points` to how many cases a core point needs around it.

## Assumptions

- Only complete cases count. Distances are Euclidean, so units matter: set `standardize` to `true` to z-score each variable first (a constant variable then makes the analysis undefined).
- A case is a core point when at least `min_points` cases (itself included) lie within `epsilon`. Clusters grow breadth-first from the first unclaimed core point; a border point joins the first cluster that reaches it, and clusters are numbered in discovery order.
- `epsilon` must be positive and `min_points` at least 1 (both are validation errors otherwise). A `min_points` larger than the number of cases simply leaves every case as noise.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Radius (epsilon) | `epsilon` | number, at least 0 | `1.0` |
| Minimum points | `min_points` | whole number, at least 1 | `5` |
| Standardize variables | `standardize` | `true` or `false` | `false` |

## Output

- `cases`: complete cases and incomplete cases.
- `summary`: the number of clusters (noise excluded), the number of noise cases, and the number of core points.
- `assignments`: one row per complete case with its cluster number (0 means noise) and its kind: core, border, or noise.

## References

- Ester, M., Kriegel, H.-P., Sander, J., & Xu, X. (1996). A density-based algorithm for discovering clusters in large spatial databases with noise. In Proceedings of the 2nd International Conference on Knowledge Discovery and Data Mining (pp. 226-231). ACM. Used for: The DBSCAN definition: core points, density reachability, and noise.

## Verification

T2, compared with published values.

- Six-point fixture plus a far outlier at eps = 2.6, min\_points = 2: clusters {1,2,3} and {4,5,6}, case 7 noise, matching scikit-learn DBSCAN; see docs/literature/cluster.md
