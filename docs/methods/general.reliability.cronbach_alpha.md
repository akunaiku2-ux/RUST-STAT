# Cronbach's alpha

Method ID: `general.reliability.cronbach_alpha`. Profiles: `neutral`, `spss`, `stata`.

Internal-consistency reliability of a scale's sum score: raw alpha, standardized alpha, a Feldt interval, and per-item statistics on complete cases.

## When to use it

Use it to estimate the internal-consistency reliability of a scale through the `items` role, which holds at least two numeric variables scored in the same direction on the same cases. Alpha is the reliability of the unweighted sum score under essential tau-equivalence (equal loadings); the headline number is the raw (covariance-based) alpha, with the standardized form (correlation-based) beside it.

## Assumptions

- Only complete cases count: a case contributes when every item is present. There is no pairwise option, because a sum score needs all items.
- Items are scored as recorded. Reverse-keyed items must be recoded by you first; nothing is reversed automatically.
- Alpha equals the sum score's reliability only when the items measure one factor with equal loadings and uncorrelated errors. Unequal loadings make alpha a lower bound, which is what `general.reliability.mcdonald_omega` addresses.
- The Feldt interval assumes the items are essentially tau-equivalent; it is unavailable when alpha is not below 1.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Scale items | `items` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases and incomplete cases.
- `reliability`: raw alpha, standardized alpha, and the Feldt confidence interval.
- `items`: one row per item with its mean, standard deviation, corrected item-total correlation (the item against the sum of the remaining items), and alpha recomputed without that item. A rise in alpha when an item is deleted flags a candidate for removal.

## References

- Cronbach, L. J. (1951). Coefficient alpha and the internal structure of tests. Psychometrika, 16, 297-334. <https://doi.org/10.1007/BF02310555> Used for: The definition of alpha as the reliability of the sum score.
- Feldt, L. S. (1965). The approximate sampling distribution of the Kuder-Richardson reliability coefficient twenty. Psychometrika, 30, 357-370. <https://doi.org/10.1007/BF02289499> Used for: The Feldt confidence interval for alpha through the F distribution.

## Verification

T2, compared with published values.

- MBESS on the R attitude data: alpha 0.8431428, Feldt interval 0.7393757 to 0.9157731; alpha recomputed with pingouin 0.7.0 (P-102)
