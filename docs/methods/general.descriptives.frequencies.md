# x

## When to use it

Use it for variables with few different values: categories, answers on a scale, counts. It also shows wrong codes
and how many cases are missing for which reason. For measurements with many different values, use Explore.

## Assumptions

There are no statistical assumptions. The percentages describe these cases; for statements about a population, see
Confidence intervals for proportions. Case weights count as frequencies and may have fractions.

## Output

- `statistics`: valid and missing cases, number of different values, the mode and its count. If several values are
  equally frequent, all are listed. If no value occurs twice, there is no mode.
- `frequencies_1`, `frequencies_2` and so on, one for each variable: count, percentage of all cases, percentage of valid
  cases and cumulative percentage. Values that are declared missing have their own rows.
- A bar chart for each variable with at most 50 different values.
- If there are more values than the largest number of rows, the rest is combined in one row.
