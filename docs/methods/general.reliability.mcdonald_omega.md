# McDonald's omega

Method ID: `general.reliability.mcdonald_omega`. Profiles: `neutral`, `spss`, `stata`.

Composite reliability (omega) of the sum score under a one-factor congeneric model fitted by maximum likelihood, with the fitted loadings and a bootstrap interval.

## When to use it

Use it for the same summed scale as `general.reliability.cronbach_alpha` when the items may load unequally on their single factor. Omega is the reliability of the sum score implied by a one-factor congeneric model (each item has its own loading and uniqueness), fitted by maximum likelihood to the complete-case covariance matrix.

## Assumptions

- At least three items are required: with two items the standardized loadings are not identified, and omega carries a reason instead.
- Only complete cases count, and every item must vary; a constant item leaves omega undefined.
- The model assumes one common factor and uncorrelated uniquenesses. Omega can then exceed alpha when loadings differ; it does not describe multidimensional scales, for which hierarchical omega (not implemented) would be needed.
- The interval is a percentile bootstrap over complete cases with 500 seeded resamples, each refitted from the full-sample solution.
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
- `reliability`: omega with its bootstrap lower and upper bounds.
- `loadings`: one row per item with the fitted loading and uniqueness of the one-factor model.

## References

- McNeish, D. (2018). Thanks coefficient alpha, we'll take it from here. Psychological Methods, 23, 412-433. <https://doi.org/10.1037/met0000144> Used for: Why one-factor omega is preferred to alpha for a sum score.
- Kelley, K., & Pornprasertmanit, S. (2016). Confidence intervals for population reliability coefficients: Evaluation of methods, recommendations, and software for composite measures. Psychological Methods, 21, 69-92. <https://doi.org/10.1037/a0040086> Used for: Omega from a maximum-likelihood one-factor model, with bootstrap intervals.
- Flora, D. B. (2020). Your coefficient alpha is probably wrong, but which coefficient omega is right? A tutorial on using R to obtain better reliability estimates. Advances in Methods and Practices in Psychological Science, 3, 484-501. <https://doi.org/10.1177/2515245920951747> Used for: The appropriate form of omega for a unidimensional summed scale.

## Verification

T2, compared with published values.

- MBESS on the R attitude data: omega printed as 0.86
