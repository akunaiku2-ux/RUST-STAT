# Item analysis

Method ID: `general.reliability.item_analysis`. Profiles: `neutral`, `spss`, `stata`.

Per-item diagnostics on complete cases: item mean and standard deviation, corrected and uncorrected item-total correlations, alpha if the item is deleted, and the mean inter-item correlation.

## When to use it

Use it to judge individual items of a scale before scoring it: their means and spreads, how strongly each item tracks the total (uncorrected) and the remaining items (corrected), what alpha becomes without the item, and its average correlation with the other items.

## Assumptions

- Only complete cases count: a case contributes when every item is present. There is no pairwise option, because the totals need all items.
- Items are scored as recorded. Reverse-keyed items must be recoded by you first; nothing is reversed automatically.
- With two items, alpha if deleted is undefined (only one item would remain) and a reason is shown.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Scale items | `items` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cases`: complete cases and incomplete cases.
- `items`: one row per item with its mean, standard deviation, uncorrected item-total correlation, corrected item-rest correlation, alpha if the item is deleted, and mean inter-item correlation.

## References

- Cronbach, L. J. (1951). Coefficient alpha and the internal structure of tests. Psychometrika, 16, 297-334. <https://doi.org/10.1007/BF02310555> Used for: The definition of alpha as the reliability of the sum score.
- Guttman, L. (1945). A basis for analyzing test-retest reliability. Psychometrika, 10, 255-282. <https://doi.org/10.1007/bf02288892> Used for: Lambda 4 from the two half variances and the total variance; item analysis against the total.

## Verification

T2, compared with published values.

- Item statistics recomputed with SciPy 1.17.1 from the raw cases; the full-scale alpha of the attitude data checked with pingouin 0.7.0
