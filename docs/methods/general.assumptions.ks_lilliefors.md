## When to use it

Use it to compare the distribution of a sample with a normal distribution when the mean and the standard deviation are
not known beforehand, or to reproduce the SPSS table "Tests of Normality". The Shapiro-Wilk test usually has more power;
this test also works for more than 5,000 cases. The Q-Q plot shows where the data depart.

Do not use it as a gate that decides which test comes next (Rochon et al. 2012).

## Assumptions

- The cases are independent and the variable is continuous. Ties enlarge the distance.
- The mean and the standard deviation come from the same data. Tables of the ordinary Kolmogorov-Smirnov test are wrong
  in that case; this test accounts for it.
- Case weights are frequencies.

## Output

- `tests`: number of cases, mean, standard deviation, the largest distance `D` between the two distributions, and `p`.
- `p` is an approximation. Up to .10 it is that of Dallal and Wilkinson (1986), as in other software. Above, it is that of
  Abdi and Molin (2007), good to about two decimals. SPSS prints `.200*` as a lower bound where this table shows an
  estimate. Above .90 no number is given. The approximation needs five cases.
- `monte_carlo_p` with its standard error, if simulations are asked for: the share of random normal samples of the same
  size with a distance at least as large, `(reached + 1) / (simulations + 1)`. The same seed gives the same numbers.
- The Q-Q plots are left out for more than 12 groups.
