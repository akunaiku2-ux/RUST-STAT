# Run an SPSS script

Method ID: `script.run.spss`. Profiles: `neutral`, `spss`.

Runs a subset of SPSS commands over the input dataset and reports the summary, regression and t-test tables produced by the script.

## When to use it

Use it to rerun the data-management and reporting core of an SPSS syntax file (.sps) on the supplied dataset: COMPUTE and IF build variables, SELECT IF keeps cases, and DESCRIPTIVES, REGRESSION and T-TEST produce the reported tables.

## Assumptions

- GET FILE and EXECUTE are accepted as no-ops; COMPUTE, IF, SELECT IF, SORT CASES, DESCRIPTIVES, FREQUENCIES, REGRESSION (/METHOD=ENTER) and T-TEST are executed. TEMPORARY and other commands are rejected with the line number.
- Variable names are folded to lowercase, as SPSS does.
- Missing values are NaN; as in SPSS, every comparison with a missing operand is false, and the elementwise MIN and MAX functions ignore missing arguments.
- DESCRIPTIVES reports the mean, sample standard deviation, minimum and maximum of the non-missing values; REGRESSION includes a constant unless /INTERCEPT EXCLUDE is given.
- The t-test is the pooled-variance test on the two observed groups; the literal values in /GROUPS are parsed but the observed groups are used.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Script | `script` | text | empty |

## Output

DESCRIPTIVES and FREQUENCIES append rows to the summary table, REGRESSION to the regression table and T-TEST to the ttest table; the constant row is labelled (Constant). The dataset table lists the variables and missing counts after the last command.

## References

- IBM Corp. IBM SPSS Statistics base programming reference guide. Armonk, NY: IBM Corp. Used for: Syntax of the supported SPSS (.sps) command subset. (citation not checked)

## Verification

T2, compared with published values.

- Direct implementation of the documented SPSS subset on a synthetic anchor (n=12): the regression and the pooled t-test were recomputed with statsmodels 0.15.0 and SciPy; see docs/literature/script-run.md
