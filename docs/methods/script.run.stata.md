# Run a Stata script

Method ID: `script.run.stata`. Profiles: `neutral`, `stata`.

Runs a subset of Stata commands over the input dataset and reports the summary, regression, t-test and correlation tables produced by the script.

## When to use it

Use it to rerun an existing Stata do-file on the dataset supplied with the request: variables are built or replaced, rows are kept, dropped or sorted, and the requested summaries, regressions, t-tests and correlations are reported as tables.

## Assumptions

- Only the documented subset runs: generate/gen, replace, drop, keep, sort, summarize, regress, ttest and correlate, plus the no-op file and housekeeping commands use, sysuse, set, version and clear. Anything else is rejected with the line number.
- The data are the numeric columns of the request dataset; file-loading commands such as use are accepted syntactically and do not load anything.
- Missing values are NaN. As in Stata, a missing value is greater than every number in comparisons; division by zero gives a missing value.
- Variable names are case-sensitive, as in Stata. Case weights and split groups are not used.
- summarize, regress, ttest and correlate use complete cases over the rows selected by an if condition; the regression standard errors are the classical ones.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Script | `script` | text | empty |

## Output

Each summarize, regress, ttest and correlate command appends rows to the summary, regression, ttest or correlation table. The dataset table lists the variables and missing counts after the last command, so transforms can be checked.

## References

- StataCorp LP. (2023). Stata 18 programming reference manual. College Station, TX: StataCorp LLC. Used for: Syntax of the supported Stata (.do) command subset. (citation not checked)

## Verification

T2, compared with published values.

- Direct implementation of the documented Stata subset on a synthetic anchor (n=12): the regression and the pooled t-test were recomputed with statsmodels 0.15.0 and SciPy; see docs/literature/script-run.md
