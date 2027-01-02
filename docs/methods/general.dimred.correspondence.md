# Correspondence analysis

Method ID: `general.dimred.correspondence`. Profiles: `neutral`, `spss`, `stata`.

Correspondence analysis of a two-way contingency table: singular values, inertia proportions, and principal coordinates of the row and column categories.

## When to use it

Use it to summarise the association in a two-way contingency table of two categorical variables — for example hair colour by eye colour — as a map of row and column categories. Categories that occur together sit near each other, and the singular values decompose the total inertia (Pearson's chi-squared divided by n).

## Assumptions

- Only cases with both variables present count. Categories without any complete case in a split group are dropped from that group's analysis.
- The table needs at least two non-empty rows and two non-empty columns; otherwise a reason is shown and the coordinates carry it.
- Coordinates are principal coordinates: the weighted average of the row coordinates of a dimension is zero, and the same holds for the columns.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Rows | `row` | 1 | any | any |
| Columns | `column` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of dimensions shown (0 = all) | `dimensions` | whole number, at least 0 | `0` |

## Output

- `cases`: complete cases and incomplete cases.
- `inertia`: one row per dimension with the singular value, the inertia, and its proportion and cumulative proportion of the total inertia.
- `rows`: one row per row category with its mass and principal coordinates.
- `columns`: one row per column category with its mass and principal coordinates.

## References

- Hirschfeld, H. O. (1935). A connection between correlation and contingency. Mathematical Proceedings of the Cambridge Philosophical Society, 31, 520-524. <https://doi.org/10.1017/S0305004100013517> Used for: Correspondence analysis from the contingency table's standardized residuals.

## Verification

T2, compared with published values.

- Singular values and principal coordinates of a 3 x 3 table recomputed with NumPy 2.4.6; total inertia equals Pearson chi-squared over n
