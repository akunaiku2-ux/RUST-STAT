# x

## When to use it

Use it to say how precisely a sample determines a proportion, for example the share of customers who would buy
again. The interval of Wilson suits every sample size. Clopper-Pearson never covers less than the chosen level, at the
price of longer intervals. Wald is offered for comparison with textbooks: with small samples, or a proportion near 0 or
1, it misses the true value far too often.

## Assumptions

- The cases are independent, and each has the same probability of falling into the category.
- The population is much larger than the sample.
- Case weights count as frequencies. For survey weights, clusters or strata the intervals are too narrow.

## Output

- `proportions`: for each variable, category and kind of interval the count, the number of valid cases, the proportion,
  its standard error `sqrt(p(1 - p)/n)` and the limits.
- The category is the last one in ascending order by default, so that 1 is counted in a variable with 0 and 1. All
  split groups use the same category.
- Limits of Wald and Agresti-Coull outside 0 to 1 are cut off there.
- The interval of Jeffreys starts at 0 without any success and ends at 1 without any failure.
