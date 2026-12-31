# Moderation in PLS-SEM

Method ID: `sem.pls.moderation`. Profiles: `neutral`, `spss`, `stata`.

Interaction effects of a moderator on a structural path (two-stage or product-indicator).

## When to use it

Use it to estimate the interaction of a moderator construct on a structural path, with the two-stage or the product-indicator approach as specified in each moderation of the model.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Two-stage: the product of the stage-1 scores of the path source and the moderator is a single-indicator interaction construct. Product-indicator: all pairwise products of the standardized indicators form the interaction block (Mode A).
- The model must contain at least one moderation; the interaction coefficient and both main effects come from the extended model.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `moderation` table reports, per moderation, the interaction coefficient together with the main effects of the path source and of the moderator from the extended model.

## References

- Henseler, J., & Chin, W. W. (2010). A comparison of approaches for the estimation of interaction effects between latent variables using partial least squares path modeling. Structural Equation Modeling, 17, 82. <https://doi.org/10.1080/10705510903439003> Used for: Product-indicator and two-stage approaches to interactions.

## Verification

T2, compared with published values.

- Direct numpy implementations on a synthetic model (n=300): two-stage interaction A x M -\> C 0.04112192, product-indicator -0.10262081; see docs/literature/sem-pls.md
