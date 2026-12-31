# Quadratic effects in PLS-SEM

Method ID: `sem.pls.quadratic`. Profiles: `neutral`, `spss`, `stata`.

Quadratic (squared-score) effects of each predictor on its endogenous constructs (two-stage).

## When to use it

Use it to test for curved (quadratic) effects: for each endogenous construct, squared-score terms of all its predictors are added in a two-stage extended model.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- One extended model is fitted per endogenous construct, adding one single-indicator squared-score construct per predictor (Mode A).

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `quadratic` table reports the quadratic path coefficient for every predictor-endogenous construct pair.

## References

- Henseler, J., & Chin, W. W. (2010). A comparison of approaches for the estimation of interaction effects between latent variables using partial least squares path modeling. Structural Equation Modeling, 17, 82. <https://doi.org/10.1080/10705510903439003> Used for: Product-indicator and two-stage approaches to interactions.

## Verification

T2, compared with published values.

- Direct numpy two-stage implementation on a synthetic model (n=300): A^2-\>C 0.36092448, C^2-\>D 0.14819888; see docs/literature/sem-pls.md
