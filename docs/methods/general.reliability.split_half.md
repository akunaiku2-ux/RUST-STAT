# Split-half reliability

Method ID: `general.reliability.split_half`. Profiles: `neutral`, `spss`, `stata`.

Reliability of the sum score from the correlation of two item halves: the halves correlation, its Spearman-Brown step-up with Fisher intervals, and Guttman lambda 4.

## When to use it

Use it for a quick internal-consistency estimate from two half scores. The items are split into halves (`odd_even` by position, the default, or `first_second`), the half sums are correlated, and the correlation is stepped up to full length with the Spearman-Brown formula. Guttman's lambda 4 is reported beside it and needs no parallel-halves assumption.

## Assumptions

- Only complete cases count: a case contributes when every item is present. There is no pairwise option, because a half score needs all of its items.
- At least two items are needed, so each half holds at least one item. With two items the halves are the items themselves and the step-up is the standardized alpha.
- The Spearman-Brown step-up reads as the full-length reliability when the halves are parallel (comparable content and variance); lambda 4 stays a lower bound without that assumption.
- The Fisher intervals need at least four complete cases and a halves correlation inside (-1, 1); outside that range a reason is shown and the point estimates still print.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Scale items | `items` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Split | `split` | `odd_even`, `first_second` | `odd_even` |

## Output

- `cases`: complete cases and incomplete cases.
- `reliability`: the halves correlation with its Fisher interval, the Spearman-Brown step-up with the transformed interval, and Guttman's lambda 4.
- `halves`: one row per half with its item count and the mean and standard deviation of the half score.

## References

- Spearman, C. (1910). Correlation calculated from faulty data. British Journal of Psychology, 3, 271-295. <https://doi.org/10.1111/j.2044-8295.1910.tb00206.x> Used for: The Spearman-Brown prophecy formula that steps a halves correlation up to full length.
- Brown, W. (1910). Some experimental results in the correlation of mental abilities. British Journal of Psychology, 3, 296-322. <https://doi.org/10.1111/j.2044-8295.1910.tb00207.x> Used for: The independent derivation of the step-up obtained by doubling the length of a test.
- Guttman, L. (1945). A basis for analyzing test-retest reliability. Psychometrika, 10, 255-282. <https://doi.org/10.1007/bf02288892> Used for: Lambda 4 from the two half variances and the total variance; item analysis against the total.

## Verification

T2, compared with published values.

- Halves correlation, Spearman-Brown step-up and Guttman lambda 4 recomputed with SciPy 1.17.1 from the raw cases, by the odd-even and first/second splits
