# MICOM measurement invariance

Method ID: `sem.pls.micom`. Profiles: `neutral`, `spss`, `stata`.

MICOM steps 2-3: compositional invariance and equal composite means and variances across groups.

## When to use it

Use it to assess measurement invariance of the composites before multi-group analysis: step 2 (compositional invariance) and step 3 (equal composite means and variances) of MICOM.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Exactly two split groups are required. Step 1 (configural invariance) is a modelling assumption and is not tested.
- Step 2 uses, per construct, the minimum correlation across groups between pooled-weight and group-weight scores, with a permutation p-value. Step 3 uses composite means and log variance ratios from pooled scores with two-sided permutation p-values.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Reps | `reps` | whole number | `1000` |
| Seed | `seed` | whole number | `12345` |

## Output

The `micom` table reports per construct the compositional correlation c with its p-value, the composite mean difference with its p-value, and the log variance ratio with its p-value.

## References

- Henseler, J., Ringle, C. M., & Sarstedt, M. (2016). Testing measurement invariance of composites using partial least squares. International Marketing Review, 33, 405. <https://doi.org/10.1108/IMR-09-2014-0304> Used for: The MICOM procedure for measurement invariance of composites.

## Verification

T2, compared with published values.

- Direct numpy MICOM permutation test (200 reps, seed 11) on a synthetic model (n=300): compositional c(A) 0.99985268 (p 0.3800); see docs/literature/sem-pls.md
