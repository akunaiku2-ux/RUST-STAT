# Higher-order constructs in PLS-SEM

Method ID: `sem.pls.higher_order`. Profiles: `neutral`, `spss`, `stata`.

Higher-order constructs with the repeated-indicators or two-stage approach.

## When to use it

Use it when a construct is a higher-order composite of lower-order constructs, estimated either by repeated indicators (the higher-order block consists of the lower-order indicators) or by the two-stage approach (lower-order scores become the higher-order indicators in a second stage).

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- All higher-order constructs in one model must share the same approach. In the two-stage approach, stage 1 expands higher-order paths onto the lower-order constructs and stage 2 replaces them by the higher-order construct, so paths cannot be placed directly on lower-order constructs.
- Higher-order constructs carry no indicators of their own in the request.

## Variables

This method takes no variables.

## Options

This method has no options.

## Output

The `paths` table reports the structural paths of the estimated model (the full model for repeated indicators, the stage-2 model for two-stage). The `higher_order` table reports loadings and weights of every component indicator (repeated indicators) or lower-order construct (two-stage).

## References

- Sarstedt, M., Hair, J. F., Cheah, J.-H., Becker, J.-M., & Ringle, C. M. (2019). How to specify, estimate, and validate higher-order constructs in PLS-SEM. Australasian Marketing Journal, 27, 197. <https://doi.org/10.1016/j.ausmj.2019.05.003> Used for: Higher-order constructs: repeated indicators and two-stage approaches.

## Verification

T2, compared with published values.

- Direct numpy implementations on a synthetic model (n=250): repeated-indicators H-\>D 0.43460486; two-stage H-\>D 0.43422241; see docs/literature/sem-pls.md
