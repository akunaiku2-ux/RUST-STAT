# Rasch model

Method ID: `general.irt.rasch`. Profiles: `neutral`, `spss`, `stata`.

Rasch item response model on complete cases: item difficulties and person abilities (EAP) from marginal maximum likelihood under a standard normal latent distribution.

## When to use it

Use it for dichotomous items when every item is meant to measure the same latent trait on one common scale and items are to be compared by difficulty alone: the Rasch model fixes every discrimination at 1, so a person's log-odds of success differ between items only by the difficulty difference. If items clearly differ in how sharply they separate strong from weak persons, use `general.irt.two_pl` instead.

## Assumptions

- Only complete cases count: a person enters the fit when every item has a response.
- Responses must be coded 0 and 1. An item answered identically by everyone, or a response outside {0, 1}, leaves the fit for that group undefined with a reason.
- Ability is treated as a latent variable with a standard normal distribution in each group; item parameters are marginal maximum likelihood estimates (Bock-Aitkin EM over 21-point Gauss-Hermite quadrature), not joint estimates with the person abilities.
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
- `items`: one row per item with its difficulty (the ability at which success probability is one half).
- `persons`: one row per complete case with its case number, EAP ability (theta), and posterior standard deviation.

## References

- Rasch, G. (1960). Probabilistic models for some intelligence and attainment tests. Copenhagen: Danish Institute for Educational Research. Used for: The Rasch model: the probability of a correct response as a logistic function of ability and item difficulty.
- Bock, R. D., & Aitkin, M. (1981). Marginal maximum likelihood estimation of item parameters: Application of an EM algorithm. Psychometrika, 46, 443-459. <https://doi.org/10.1007/BF02293801> Used for: Marginal maximum likelihood estimation by EM over a standard normal latent distribution.

## Verification

T2, compared with published values.

- Symmetric two-item fixture (patterns 11, 00, 10, 01 with counts 10, 10, 5, 5): difficulties 0 and 0, marginal log-likelihood -40.294489929952434 over 30 persons, EAP abilities 0 for the mixed patterns and +/-0.7042799213 for 11 and 00; see docs/literature/irt.md
