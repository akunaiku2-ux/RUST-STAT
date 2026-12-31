# `script.run`: transpiler and interpreter for Stata, SPSS and EViews script subsets

Task C-034. Methods `script.run.stata`, `script.run.spss` and
`script.run.eviews` execute a documented subset of the Stata (`.do`),
SPSS (`.sps`) and EViews (`.prg`) script languages over the numeric
columns of the request dataset. The front ends live in the `stat-lang`
crate (`rust-core/stat-lang`), parse the script into one shared
intermediate representation, and execute it over an in-memory table. The
descriptors in `stat-methods-basics` render each command's output as
tables. The supported subsets below are the whole contract: anything
outside them is rejected with the script line number, never executed
silently.

Syntax sources (documentation only, clean room per A.9): StataCorp LP
(2023), *Stata 18 Programming Reference Manual*; IBM Corp., *IBM SPSS
Statistics Base Programming Reference Guide*; Markit, *EViews 13
User's Guide*. No proprietary source code was consulted.

## Shared expression language

All three dialects share one expression grammar: numeric literals,
variable references, `+ - * / ^` (power is right-associative and binds
tighter than unary minus), comparisons, the logical operators, and the
elementwise functions `abs`, `sqrt`, `log`/`ln` (natural logarithm),
`log10`, `exp`, `min` and `max`. Truthiness is "non-zero and not
missing". Missing values are `NaN` in the engine:

- arithmetic propagates missing values;
- division by zero yields a missing value (Stata, SPSS and EViews all
  treat it as missing);
- comparisons with a missing operand differ by dialect, below.

## Stata subset (`.do`)

Statements end at the newline; `///` continues a line. Comments: `*` in
the first column, `//` to the end of the line, and `/* ... */`.

- `use`, `sysuse`, `set`, `version`, `clear`: accepted, no effect. The
  working data are the request dataset, so a file name after `use` is
  parsed and ignored.
- `generate var = expr [if cond]` (abbreviation `gen`): creates `var`;
  an existing name is an error. Rows where the condition fails get a
  missing value.
- `replace var = expr [if cond]`: like `generate`, but `var` must exist.
- `drop varlist` / `keep varlist`, `drop if cond`, `keep if cond`:
  variable lists may use a trailing `*` prefix pattern.
- `sort varlist`: ascending, stable; missing values sort last.
- `summarize [varlist] [if cond]` (abbreviation `sum`): no variables
  means all variables. Options after a comma are rejected.
- `regress y x... [if cond]` (abbreviation `reg`): OLS with a constant;
  classical standard errors.
- `ttest y, by(g)`: pooled two-sample t-test on the two observed groups
  of `g` (the one-sample form is rejected).
- `correlate x y... [if cond]` (abbreviation `corr`): pairwise Pearson
  correlations.
- `quietly`/`qui` before a command is accepted and ignored.
- `display` and every other command are rejected.

Dialect trait kept: variable names are case-sensitive, and in
comparisons a missing value is greater than every number (two missing
values are equal), exactly Stata's ordering.

## SPSS subset (`.sps`)

Statements end at a period and are case-insensitive; variable names are
folded to lowercase, as SPSS does. A statement starting with `*` is a
comment to its terminating period; `/* ... */` comments also work.
Relational words `EQ NE LT LE GT GE` and logical words `AND OR NOT` are
accepted beside the symbolic forms.

- `GET FILE = '...'`: accepted, no effect, like Stata's `use`.
- `COMPUTE var = expr`: creates or replaces `var`.
- `IF (cond) var = expr`: assigns only where `cond` holds.
- `SELECT IF (cond)`: keeps the cases where `cond` holds.
- `SORT CASES BY varlist`.
- `DESCRIPTIVES VARIABLES = ... /STATISTICS = MEAN STDDEV MIN MAX` and
  `FREQUENCIES VARIABLES = ...`: the non-missing mean, sample standard
  deviation, minimum and maximum per variable.
- `REGRESSION /DEPENDENT y /METHOD = ENTER x...`: OLS; `/INTERCEPT
  EXCLUDE` drops the constant (included by default).
- `T-TEST GROUPS = g(a b) /VARIABLES = y`: pooled t-test on the two
  observed groups of `g`; the literal values `a` and `b` are parsed but
  the observed groups are used.
- `EXECUTE`: no effect. `TEMPORARY` and all other commands are rejected.

Dialect traits kept: every comparison with a missing operand is false,
and the elementwise `MIN`/`MAX` functions ignore missing arguments, as
in SPSS.

## EViews subset (`.prg`)

Statements end at the newline; a `'` starts a comment, as does
`/* ... */`. Names are folded to lowercase, as EViews does. Equality in
expressions is written `=`.

- `wfopen`, `workfile`, `fetch`, `import`, `read`: accepted, no effect.
- `series var = expr` (also `genr`): creates or replaces the series.
  Outside the current sample the assigned value is missing.
- `scalar name = expr`: the expression may use numbers, other scalars
  and the aggregates `@mean`, `@sum`, `@sd`, `@var`, `@min`, `@max` over
  the current sample.
- `equation name.ls y c x...`: OLS; the constant is included only when
  `c` is listed. Parenthesised options such as weights are rejected.
- `smpl a b`: restricts later commands to rows `a`..`b` (one-based,
  inclusive); `smpl @all` restores all rows.
- `sort var`: ascending, as in EViews.
- `stop`: ends the program.
- `freeze`, `show`, `print`, `save`, `wfcreate` and all other commands
  are rejected.

## Execution semantics

- The working table starts as the numeric columns of the request
  dataset, in dataset order. Non-numeric columns are skipped with a
  warning naming them; case weights and split groups are not used (the
  validator rejects weighted requests).
- Row selection for a statistical command is the intersection of the
  EViews sample (when set) and the command's `if` condition. `keep if`
  and SPSS `SELECT IF` physically drop rows.
- `summarize`/`DESCRIPTIVES` use the non-missing values of each variable
  separately. Regression and correlation use complete cases (listwise
  for regression, pairwise for correlation). The t-test drops cases with
  a missing outcome or group value and needs exactly two groups.
- Regression solves the normal equations by Gauss-Jordan inversion with
  partial pivoting; a singular design (for example exact collinearity)
  is an error naming the command line. Standard errors are the
  classical $\sigma^2 (X^\top X)^{-1}$ ones with $\sigma^2$ from the
  residual sum of squares; the reported `t` is estimate over standard
  error and `p` its two-sided Student-t tail probability.
- The t-test is the pooled-variance two-sample test; the difference is
  mean of the larger group value minus mean of the smaller.

## Output blocks

- `summary`: one row per summarized variable (n, mean, sd, min, max).
- `regression`: one row per term (model text, term, estimate, standard
  error, t, p); the constant is labelled `_cons` (Stata), `(Constant)`
  (SPSS) or `c` (EViews).
- `ttest`: statistic rows (group counts and means, difference, standard
  error, t, degrees of freedom, p).
- `correlation`: the full matrix in long form.
- `dataset`: the variables left after the last statement, with the row
  count and missing count of each, so transforms are auditable.
- `scalars` (EViews): the defined scalars and their values.

## Edge cases

- An empty script, an unknown command, an unknown variable, or an
  unsupported option is an error carrying the one-based script line.
- A regression with no more complete observations than parameters, or a
  singular design, is an error rather than a partial result.
- A summary of an all-missing variable reports `n = 0` and undefined
  statistics; a constant variable has an undefined standard deviation in
  a correlation and a zero-variance group gives an undefined t-test
  standard error. Undefined cells carry the reason in every table.
- `generate` into an existing name (Stata) and `replace` of a missing
  name (Stata) are errors; SPSS `COMPUTE`/`IF` and EViews `series`
  replace freely, matching the dialects.

## Verification anchors

One synthetic anchor ($n = 12$, variables `x`, `g`, `y`, `z`, `t`) is
shared by the three dialect tests in
`tests/suite/script_run.rs`. The Stata script builds
$w = 2x + z$ (plus 1 where `g = 1`), summarizes, regresses `y` on `x`
and `z`, runs the t-test and a correlation, then drops and keeps
variables. The SPSS script computes the same `W`, keeps cases with
`X > 2` (11 rows), and reports the same families of tables. The EViews
program builds `w` and `x2 = x^2`, takes `@mean` scalars, sets
`smpl 3 10`, writes a series inside the sample (missing outside it) and
estimates `y` on a constant and `x` over rows 3-10. Regression
coefficients, standard errors, t statistics and p-values were recomputed
with statsmodels 0.15.0 (`OLS`) and SciPy (`ttest_ind` with equal
variances) from the same anchor arrays; summaries and correlations with
numpy. The `stat-lang` crate also carries unit tests for the dialect
traits (Stata's missing-value ordering, SPSS's false missing
comparisons, division by zero, the EViews sample).

## Search log

Subset boundaries follow the command references in the three manuals
listed above (Stata 18, IBM SPSS Statistics, EViews 13), consulted as
official documentation only. The regression and t-test twins are
statsmodels and SciPy on the anchor data, following the repository's
usual twin practice for T2 claims.
