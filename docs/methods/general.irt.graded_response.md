# Graded response model

Method ID: `general.irt.graded_response`. Profiles: `neutral`, `spss`, `stata`.

Samejima's graded response model on complete cases: per-item discriminations and ordered category thresholds, and person abilities (EAP), from marginal maximum likelihood.

## When to use it

Use it for ordered-category items (for example rating scales or partial-credit style items with ordered levels) when each item has its own discrimination and its own set of category thresholds: the probability of answering at or above a category follows a logistic curve in ability. It is the graded analogue of `general.irt.two_pl`; use `general.irt.rasch` only for dichotomous items.

## Assumptions

- Only complete cases count: a person enters the fit when every item has a response.
- Responses must be non-negative integer codes starting at 0 with no gaps: an item whose codes skip a level (or never use 0) leaves the corresponding threshold unidentified and the fit undefined with a reason; an item with a single distinct response cannot be calibrated.
- Ability is treated as a latent variable with a standard normal distribution in each group; item parameters are marginal maximum likelihood estimates (Bock-Aitkin EM over 21-point Gauss-Hermite quadrature), not joint estimates with the person abilities.
- Category thresholds are estimated freely (not constrained to be ordered during estimation; at the fitted optimum they are ordered on well-behaved data and the thresholds table shows each item's sequence).
- Person abilities in `persons` are posterior means (EAP) at the fitted parameters, with posterior standard deviations; they are shrunk toward 0 compared with maximum likelihood person estimates.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Items | `items` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cases`: complete cases used and cases excluded with at least one missing item.
- `summary`: persons, items, the marginal log-likelihood, the EM iterations run, and whether the convergence tolerance was met.
- `items`: one row per item with its discrimination and its number of categories.
- `thresholds`: one row per item and threshold with the threshold number (1 is the boundary between categories 0 and 1) and its value on the ability scale.
- `persons`: one row per complete case with its case number, EAP ability (theta), and posterior standard deviation.

## References

- Samejima, F. (1969). Estimation of latent ability using a response pattern of graded scores. Psychometrika, 34, 1-97. <https://doi.org/10.1007/BF03372160> Used for: The graded response model: cumulative-probability curves per ordered category.
- Bock, R. D., & Aitkin, M. (1981). Marginal maximum likelihood estimation of item parameters: Application of an EM algorithm. Psychometrika, 46, 443-459. <https://doi.org/10.1007/BF02293801> Used for: Marginal maximum likelihood estimation by EM over a standard normal latent distribution.

## Verification

T2, compared with published values.

- Simulated 120-person three-item fixture (seed 42): discriminations 0.9274406231322153, 1.9263023225230524, 0.3157581435847618 with ordered thresholds and marginal log-likelihood -372.75866816690746; see docs/literature/irt.md
