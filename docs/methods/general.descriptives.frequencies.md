# Frequencies

Method ID: `general.descriptives.frequencies`. Profiles: `neutral`, `spss`, `stata`.

Counts how often each value occurs, with percentages, cumulative percentages, missing values and modes.

## When to use it

Use it for variables with few different values: categories, answers on a scale, counts. It also shows wrong codes
and how many cases are missing for which reason. For measurements with many different values, use Explore.

## Assumptions

There are no statistical assumptions. The percentages describe these cases; for statements about a population, see
Confidence intervals for proportions. Case weights count as frequencies and may have fractions.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Order of the values | `order` | `value_ascending`, `value_descending`, `count_descending`, `count_ascending` | `value_ascending` |
| Largest number of rows (advanced) | `max_categories` | whole number, 1 to 10000 | `200` |
| Bar chart | `charts` | `true` or `false` | `true` |

## Output

- `statistics`: valid and missing cases, number of different values, the mode and its count. If several values are
  equally frequent, all are listed. If no value occurs twice, there is no mode.
- `frequencies_1`, `frequencies_2` and so on, one for each variable: count, percentage of all cases, percentage of valid
  cases and cumulative percentage. Values that are declared missing have their own rows.
- A bar chart for each variable with at most 50 different values.
- If there are more values than the largest number of rows, the rest is combined in one row.

## References

- SAS Institute Inc. Base SAS 9.4 Procedures Guide: Statistical Procedures, The UNIVARIATE Procedure. <http://support.sas.com/documentation/cdl/en/procstat/67528/HTML/default/procstat_univariate_examples02.htm> Used for: A published example with several modes.

## Verification

T2, compared with published values.

- SPSS Frequencies output for 30 test scores (scribd.com/doc/139516624)
- SAS UNIVARIATE example 4.2, modes of 30 exam scores
