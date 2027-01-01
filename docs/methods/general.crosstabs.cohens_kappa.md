# Cohen's kappa for two raters

Method ID: `general.crosstabs.cohens_kappa`. Profiles: `neutral`, `spss`, `stata`.

Measures the agreement of two raters or two categorical measurements beyond chance agreement, with its standard error and interval.

## When to use it

Use it when two raters classify the same cases into the same nominal categories and the agreement beyond chance is wanted — two radiologists, two coders, a measurement repeated. For ordered categories whose disagreement has degrees, the weighted kappa of a later method is appropriate.

## Assumptions

- The two raters judge the same cases independently; the pairs of judgements are independent of each other.
- Both variables must have the same categories. The order of the levels may differ; they are matched by value.
- Case weights count as frequencies; for survey weights the standard error is not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First rater | `first` | 1 | any | any |
| Second rater | `second` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `measures`: the observed and the chance-expected agreement, Cohen's kappa with its interval, and the standard error of kappa (Fleiss, Cohen & Everitt 1969).
- `tests`: the z test of kappa = 0, using the standard error under the null hypothesis.
- The interval is kappa ± z times the standard error, cut off at −1 and 1. Kappa is undefined when all cases fall in a single category of both variables.

## References

- Cohen, J. (1960). A coefficient of agreement for nominal scales. Educational and Psychological Measurement, 20(1), 37-46. <https://doi.org/10.1177/001316446002000104> Used for: The kappa coefficient.
- Fleiss, J. L., Cohen, J., & Everitt, B. S. (1969). Large sample standard errors of kappa and weighted kappa. Psychological Bulletin, 72(5), 323-327. <https://doi.org/10.1037/h0028106> Used for: The large-sample standard error of kappa.

## Verification

T2, compared with published values.

- statsmodels 0.15 inter\_rater: kappa 0.5813 with standard error 0.1326 on \[\[6, 2, 1\], \[1, 5, 2\], \[0, 1, 7\]\]
- statsmodels 0.15 inter\_rater: kappa 0.4667 on \[\[10, 3\], \[5, 12\]\], null test z 2.579, p 0.00991
- Fleiss, Cohen & Everitt (1969) variance, confirmed by the delta method and by Monte Carlo simulation
