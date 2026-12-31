# Run an EViews program

Method ID: `script.run.eviews`. Profiles: `neutral`, `eviews`.

Runs a subset of EViews program commands over the input dataset and reports the regression and scalar results produced by the program.

## When to use it

Use it to rerun the program core of an EViews program file (.prg) on the supplied dataset: series and scalars are built, the sample is set with smpl, and equation ... .ls regressions are reported.

## Assumptions

- series/genr, scalar, equation ... .ls, smpl, sort and stop are executed; wfopen, workfile, fetch, import and read are accepted as no-ops because the data arrive with the request. freeze, show, print, save and wfcreate are rejected.
- Names are folded to lowercase, as EViews does.
- smpl a b limits later commands to rows a to b (one-based); series assignments write missing values outside the sample, and smpl @all restores all rows.
- An equation includes a constant only when c is listed among its regressors; parenthesised estimation options are rejected.
- Scalars come from numbers, other scalars and the @mean/@sum/@sd/@var/@min/@max aggregates over the current sample.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Script | `script` | text | empty |

## Output

Equation commands append rows to the regression table, with the constant row labelled c when present. Scalars are listed in the scalars table, and the dataset table shows the final variables, observation count and missing counts.

## References

- IHS Markit. EViews 13 user's guide. Irvine, CA: IHS Markit. Used for: Syntax of the supported EViews (.prg) command subset. (citation not checked)

## Verification

T2, compared with published values.

- Direct implementation of the documented EViews subset on a synthetic anchor (n=12): the regression on the sample rows was recomputed with statsmodels 0.15.0; see docs/literature/script-run.md
