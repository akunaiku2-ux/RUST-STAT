# Parallel analysis

Method ID: `general.dimred.parallel_analysis`. Profiles: `neutral`, `spss`, `stata`.

Horn's parallel analysis for the number of factors: data correlation eigenvalues beside the mean and percentile limit of eigenvalues from simulated independent-normal data of the same size.

## When to use it

Use it to choose how many factors or components to keep. The eigenvalues of your correlation matrix are compared with the distribution of eigenvalues from simulated independent-normal data of the same number of cases and variables (Horn's parallel analysis); components whose data eigenvalue exceeds the simulated percentile limit are candidates for retention.

## Assumptions

- Only complete cases count, and the simulated data always have the same number of complete cases and variables as your data.
- The reference distribution comes from independent standard normal variables, seeded by the run, so repeated runs on the same data agree.
- The limit is the chosen percentile (default 95) of the simulated eigenvalues of the same rank; the difference column is the data eigenvalue minus that limit.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Simulation replicates | `replicates` | whole number, 1 to 10000 | `100` |
| Random-limit percentile | `percentile` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases and incomplete cases.
- `eigenvalues`: one row per component with the data eigenvalue, the mean and percentile limit of the simulated eigenvalues, and their difference.

## References

- Horn, J. L. (1965). A rationale and test for the number of factors in factor analysis. Psychometrika, 30, 179-185. <https://doi.org/10.1007/BF02289447> Used for: Parallel analysis: comparing sample eigenvalues with those of random data.
- Buja, A., & Eyuboglu, N. (1992). Remarks on parallel analysis. Multivariate Behavioral Research, 27, 509-540. <https://doi.org/10.1207/s15327906mbr2704_2> Used for: The reference distribution and percentile limits of parallel analysis.

## Verification

T4, checked by properties and simulation only; no reference values are available.

- Seeded simulation: reference eigenvalues concentrate near 1 with the Marchenko-Pastur spread; data eigenvalues match the PCA correlation eigenvalues
