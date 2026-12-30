# Nonlinear combination of coefficients

Method ID: `econ.post.nlcom`. Profiles: `neutral`, `spss`, `stata`.

A nonlinear combination of coefficient estimates from a chosen expression with delta-method standard error.

## When to use it

Use it for a nonlinear function of the coefficients: an odds ratio (`exp(a)` after logit), a squared effect, a ratio of slopes, or a product. Write the combination in the `expression` option using coefficient names from `terms` (and `const` for the intercept), the operators `+ - * / ^`, parentheses, and the functions `exp`, `log`, `sqrt`, `abs`.

## Assumptions

- Identifiers in the expression must be declared in `terms` (or be `const`); unknown names and malformed expressions are rejected.
- The standard error is the delta method with a finite-difference gradient over all parameters. The model (OLS by default, or logit, probit, Poisson) is refitted internally on the complete cases.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | any |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |
| Test terms | `terms` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |
| Model | `model` | `ols`, `logit`, `probit`, `poisson` | `ols` |
| Expression | `expression` | text | empty |

## Output

The `coefficients` table repeats the underlying fit. The `combination` table reports the estimate, its delta-method standard error, z and p-value. The `summary` table reports n and the parameter count.

## References

- Oehlert, G. W. (1992). A note on the delta method. The American Statistician, 46, 27. <https://doi.org/10.1080/00031305.1992.10475842> Used for: The delta method for nonlinear coefficient combinations.

## Verification

T2, compared with published values.

- Manual delta method on statsmodels anchors (n=400): OLS a^2+b = 0.33132636 (SE 0.05134095); logit exp(a) = 2.21309986 (SE 0.28648566); see docs/literature/econ-post.md
