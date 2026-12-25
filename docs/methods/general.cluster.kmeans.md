# K-means clustering

Method ID: `general.cluster.kmeans`. Profiles: `neutral`, `spss`, `stata`.

K-means partition of cases into a chosen number of clusters: centres, sizes, within-cluster sums of squares, and assignments on complete cases.

## When to use it

Use it to partition complete cases through the `variables` role into a chosen number of clusters (`clusters`) so that cases within a cluster are close to the cluster centre (the mean of its cases). The `centers` table profiles each cluster, `size` and `withinss` describe how many cases it holds and how compact it is, and `assignments` gives the cluster of every case. The number of clusters is yours to choose; compare `tot_withinss` across values of `clusters` (for example with an elbow plot) before settling.

## Assumptions

- Only complete cases are clustered; a case counts when every variable is present.
- Distances are Euclidean, so units matter: set `standardize` to `true` to z-score each variable first (a constant variable then makes the analysis undefined). Variable scales are otherwise taken as recorded.
- Lloyd's iteration runs from several deterministic starting configurations (first cases, farthest-point traversals, evenly spaced cases) and the solution with the smallest total within-cluster sum of squares is reported, so repeated runs on the same data give the same result. The optimum is local to those starts, not a proven global optimum.
- Clusters are printed in descending size order. Their labels are a set with no intrinsic order.
- `clusters` must be at least 1 and no more than the number of complete cases; `clusters` = 1 returns the grand centre.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of clusters | `clusters` | whole number, at least 1 | `2` |
| Standardize variables | `standardize` | `true` or `false` | `false` |

## Output

- `cases`: complete cases and incomplete cases.
- `summary`: the requested clusters, the total sum of squares, the total within-cluster sum of squares, the between-cluster sum of squares (total minus within), and the iterations of the winning start.
- `centers`: one row per cluster with its size, its within-cluster sum of squares, and its centre on every variable (in the analysed scale: standardised values when `standardize` is on).
- `assignments`: one row per complete case with its cluster number.

## References

- Hartigan, J. A., & Wong, M. A. (1979). Algorithm AS 136: A k-means clustering algorithm. Applied Statistics, 28, 100-108. <https://doi.org/10.2307/2346830> Used for: The within-cluster sum-of-squares objective of k-means and its algorithm.
- Lloyd, S. P. (1982). Least squares quantization in PCM. IEEE Transactions on Information Theory, 28, 129-137. <https://doi.org/10.1109/TIT.1982.1056489> Used for: The assignment-centre iteration this computation runs.

## Verification

T2, compared with published values.

- R kmeans(scale(USArrests), centers = 4, nstart = 25) with seed 123 as printed by Datanovia: sizes 16, 13, 8, 13 and the printed centres in docs/literature/cluster.md
