# Two-parameter logistic model

Method ID: `general.irt.two_pl`. Profiles: `neutral`, `spss`, `stata`.

Two-parameter logistic item response model on complete cases: item discriminations and difficulties, and person abilities (EAP), from marginal maximum likelihood.

## When to use it

Use it for dichotomous items when items differ in discrimination as well as difficulty: the two-parameter logistic model lets each item have its own slope, so an item can separate adjacent ability levels more or less sharply. Choose it over `general.irt.rasch` when that extra slope is real; with few persons the added parameters mostly add noise.

## Assumptions

- Only complete cases count: a person enters the fit when every item has a response.
- Responses must be coded 0 and 1. An item answered identically by everyone, or a response outside {0, 1}, leaves the fit for that group undefined with a reason.
- Ability is treated as a latent variable with a standard normal distribution in each group; item parameters are marginal maximum likelihood estimates (Bock-Aitkin EM over 21-point Gauss-Hermite quadrature), not joint estimates with the person abilities.
- Discriminations are constrained positive; the M-step keeps them so by step halving.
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
- `items`: one row per item with its discrimination and its difficulty (the ability at which success probability is one half).
- `persons`: one row per complete case with its case number, EAP ability (theta), and posterior standard deviation.

## References

- Bock, R. D., & Aitkin, M. (1981). Marginal maximum likelihood estimation of item parameters: Application of an EM algorithm. Psychometrika, 46, 443-459. <https://doi.org/10.1007/BF02293801> Used for: Marginal maximum likelihood estimation by EM over a standard normal latent distribution.
- Rasch, G. (1960). Probabilistic models for some intelligence and attainment tests. Copenhagen: Danish Institute for Educational Research. Used for: The Rasch model: the probability of a correct response as a logistic function of ability and item difficulty.

## Verification

T2, compared with published values.

- Same symmetric two-item fixture as the Rasch model: common discrimination 1.6868213177195972 with difficulties 0 (marginal log-likelihood -39.88984046780112), matching a direct marginal-likelihood optimisation; see docs/literature/irt.md
