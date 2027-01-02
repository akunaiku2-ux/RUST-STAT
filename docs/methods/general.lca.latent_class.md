# Latent class analysis

Method ID: `general.lca.latent_class`. Profiles: `neutral`, `spss`, `stata`.

Latent class analysis on complete cases for categorical items: class prevalences and per-class response probabilities from maximum likelihood by multi-start EM.

## When to use it

Use it when persons are expected to fall into a small number of unobserved groups whose members answer the items with characteristic probability profiles: the classes are inferred from the response patterns themselves, and every person receives a posterior probability for each class. Choose the number of classes with the `classes` option (try several values and compare the log-likelihood and interpretability; the method does not choose it for you). For ordered items measuring one trait, the item response models (`general.irt.graded_response`) are usually the better frame.

## Assumptions

- Only complete cases count: a person enters the fit when every item has a response, coded as a non-negative integer starting at 0 with no skipped level; an item with a single distinct response cannot be calibrated.
- Items are independent given the class (the defining latent class assumption); residual dependence between items within classes is not modelled.
- Estimation is maximum likelihood by EM from 20 seeded starts (SplitMix64 stream fixed in the specification); the winning start is the reported solution, classes ordered by decreasing prevalence.
- Person entries in `persons` are modal assignments with their posterior probability; assignments are sharp only when the posterior is near 1.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Items | `items` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of classes | `classes` | whole number, at least 1 | `2` |

## Output

- `cases`: complete cases used and cases excluded with at least one missing item.
- `summary`: persons, items, classes, the log-likelihood of the winning start, its EM iterations, and whether the convergence tolerance was met.
- `prevalence`: one row per class with its share of persons, classes ordered by decreasing prevalence.
- `item_probabilities`: one row per item, class, and category code with the class-conditional response probability.
- `persons`: one row per complete case with its case number, modal class, and the posterior probability of that class.

## References

- Lazarsfeld, P. F., & Henry, N. W. (1968). Latent structure analysis. Boston: Houghton Mifflin. Used for: The latent class model: item responses are conditionally independent given the class.
- Goodman, L. A. (1974). Exploratory latent structure analysis using both identifiable and unidentifiable models. Biometrika, 61, 215-231. <https://doi.org/10.1093/biomet/61.2.215> Used for: Identifiable latent class models and their estimation.
- Dempster, A. P., Laird, N. M., & Rubin, D. B. (1977). Maximum likelihood from incomplete data via the EM algorithm. Journal of the Royal Statistical Society: Series B (Methodological), 39, 1-22. <https://doi.org/10.1111/j.2517-6161.1977.tb01600.x> Used for: The EM algorithm maximising the latent class likelihood.

## Verification

T2, compared with published values.

- Simulated 200-person four-item fixture (seed 7): prevalences 0.6136745351618265 and 0.3863254648381736 with log-likelihood -521.8439628226902, matching a direct marginal-likelihood optimisation to 3e-10 relative; see docs/literature/lca.md
