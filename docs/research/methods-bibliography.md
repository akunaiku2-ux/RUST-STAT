# Verified bibliography for methods (task R-002)

Every DOI below was resolved through the Crossref REST API on 2026-12-23
(`https://api.crossref.org/works?filter=doi:...&select=DOI,title,author,container-title,volume,page,issued`).
Author, title, year and location were compared with the returned record. Entries are grouped by the
ledger task that will use them first.

What this list does and does not establish:

- It proves that the reference exists and is attributed correctly. It does **not** prove that a
  formula was read in it. Before a method is written, its task opens the source, cross-checks each
  formula against a second source (master prompt B.2) and records that in `docs/literature/`.
- Years are the Crossref `issued` year, which is the online date for some recent papers and can
  precede the volume year. Older JSTOR records carry only the first page.
- Capitalisation and obvious OCR errors in Crossref titles are normalised (for example "fbietkan"
  for "Friedman" in Iman and Davenport, "StructuraS-Change" in Hansen).
- "(authors not queried)" and "(not shown)" mark fields that were not part of the response read.
  Complete them before the entry is cited in the catalogue.

## C-003: linear algebra and summation

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Golub | 1965 | Numerical methods for solving linear least squares problems | Numerische Mathematik 7, 206-216 | `10.1007/BF01436075` |
| Golub, Reinsch | 1970 | Singular value decomposition and least squares solutions | Numerische Mathematik 14, 403-420 | `10.1007/BF02163027` |
| Demmel, Veselić | 1992 | Jacobi's Method is More Accurate than QR | SIAM J. Matrix Analysis and Applications 13, 1204-1245 | `10.1137/0613074` |
| Drmač, Veselić | 2008 | New Fast and Accurate Jacobi SVD Algorithm. I | SIAM J. Matrix Analysis and Applications 29, 1322-1342 | `10.1137/050639193` |
| Demmel, Grigori, Hoemmen, Langou | 2012 | Communication-optimal Parallel and Sequential QR and LU Factorizations | SIAM J. Scientific Computing 34, A206-A239 | `10.1137/080731992` |
| Higham | 2002 | Accuracy and Stability of Numerical Algorithms | SIAM (book) | `10.1137/1.9780898718027` |
| Higham | 1993 | The Accuracy of Floating Point Summation | SIAM J. Scientific Computing 14, 783-799 | `10.1137/0914050` |
| Ogita, Rump, Oishi | 2005 | Accurate Sum and Dot Product | SIAM J. Scientific Computing 26, 1955-1988 | `10.1137/030601818` |
| Businger, Golub | 1965 | Linear least squares solutions by Householder transformations | Numerische Mathematik 7, 269-276 | `10.1007/BF01436084` |
| Björck | 1967 | Iterative refinement of linear least squares solutions I | BIT 7, 257-278 | `10.1007/BF01939321` |
| Cheng, Higham | 1998 | A Modified Cholesky Algorithm Based on a Symmetric Indefinite Factorization | SIAM J. Matrix Analysis and Applications 19, 1097-1110 | `10.1137/S0895479896302898` |
| Higham | 2002 | Computing the nearest correlation matrix: a problem from finance | IMA J. Numerical Analysis 22, 329-343 | `10.1093/imanum/22.3.329` |
| Drmač, Bujanović | 2008 | On the Failure of Rank-Revealing QR Factorization Software: A Case Study | ACM TOMS 35, 1-28 | `10.1145/1377612.1377616` |
| Drmač, Veselić | 2008 | New Fast and Accurate Jacobi SVD Algorithm. II | SIAM J. Matrix Analysis and Applications 29, 1343-1362 | `10.1137/05063920X` |
| Demmel, Hida, Riedy, Li | 2009 | Extra-Precise Iterative Refinement for Overdetermined Least Squares Problems | ACM TOMS 35, 1-32 | `10.1145/1462173.1462177` |

## C-008: probability distributions

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Wichura | 1988 | Algorithm AS 241: The Percentage Points of the Normal Distribution | Applied Statistics 37, 477 | `10.2307/2347330` |
| Didonato, Morris | 1992 | Algorithm 708: Significant digit computation of the incomplete beta function ratios | ACM TOMS 18, 360-373 | `10.1145/131766.131776` |
| DiDonato, Morris | 1986 | Computation of the incomplete gamma function ratios and their inverse | ACM TOMS 12, 377-393 | `10.1145/22721.23109` |
| Gil, Segura, Temme | 2012 | Efficient and Accurate Algorithms for the Computation and Inversion of the Incomplete Gamma Function Ratios | SIAM J. Scientific Computing 34, A2965-A2981 | `10.1137/120872553` |
| Copenhaver, Holland | 1988 | Computation of the distribution of the maximum studentized range statistic with application to multiple significance testing of simple effects | J. Statistical Computation and Simulation 30, 1-15 | `10.1080/00949658808811082` |
| Lund, Lund | 1983 | Algorithm AS 190: Probabilities and Upper Quantiles for the Studentized Range | Applied Statistics 32, 204 | `10.2307/2347300` |
| Lenth | 1989 | Algorithm AS 243: Cumulative Distribution Function of the Non-Central t Distribution | Applied Statistics 38, 185 | `10.2307/2347693` |
| Ding | 1992 | Algorithm AS 275: Computing the Non-Central chi-squared Distribution Function | Applied Statistics 41, 478 | `10.2307/2347584` |
| Davies | 1980 | Algorithm AS 155: The Distribution of a Linear Combination of chi-squared Random Variables | Applied Statistics 29, 323 | `10.2307/2346911` |
| Genz | 2004 | Numerical computation of rectangular bivariate and trivariate normal and t probabilities | Statistics and Computing 14, 251-260 | `10.1023/B:STCO.0000035304.20635.31` |
| Genz | 1992 | Numerical Computation of Multivariate Normal Probabilities | J. Computational and Graphical Statistics 1, 141-149 | `10.1080/10618600.1992.10477010` |
| Devroye | 1987 | A simple generator for discrete log-concave distributions | Computing 39, 87-91 | `10.1007/BF02307716` |
| Marsaglia, Tsang | 2000 | A simple method for generating gamma variables | ACM TOMS 26, 363-372 | `10.1145/358407.358414` |
| Marsaglia, Bray | 1964 | A Convenient Method for Generating Normal Variables | SIAM Review 6, 260-264 | `10.1137/1006063` |
| Trefethen, Weideman | 2014 | The Exponentially Convergent Trapezoidal Rule | SIAM Review 56, 385-458 | `10.1137/130932132` |
| Chandrupatla | 1997 | A new hybrid quadratic/bisection algorithm for finding the zero of a nonlinear function without using derivatives | Advances in Engineering Software 28, 145-149 | `10.1016/s0965-9978(96)00051-8` |
| Benton, Krishnamoorthy | 2003 | Computing discrete mixtures of continuous distributions: noncentral chisquare, noncentral t and the distribution of the square of the sample multiple correlation coefficient | Computational Statistics & Data Analysis 43, 249-267 | `10.1016/S0167-9473(02)00283-9` |
| Patnaik | 1949 | The non-central chi-squared and F distributions and their applications | Biometrika 36, 202-232 | `10.1093/biomet/36.1-2.202` |

## C-009: optimisation, root finding

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Nelder, Mead | 1965 | A Simplex Method for Function Minimization | The Computer Journal 7, 308-313 | `10.1093/comjnl/7.4.308` |
| Lagarias, Reeds, Wright, Wright | 1998 | Convergence Properties of the Nelder-Mead Simplex Method in Low Dimensions | SIAM J. Optimization 9, 112-147 | `10.1137/S1052623496303470` |
| Liu, Nocedal | 1989 | On the limited memory BFGS method for large scale optimization | Mathematical Programming 45, 503-528 | `10.1007/BF01589116` |
| Moré, Thuente | 1994 | Line search algorithms with guaranteed sufficient decrease | ACM TOMS 20, 286-307 | `10.1145/192115.192132` |
| Marquardt | 1963 | An Algorithm for Least-Squares Estimation of Nonlinear Parameters | J. SIAM 11, 431-441 | `10.1137/0111030` |
| Brent | 1971 | An algorithm with guaranteed convergence for finding a zero of a function | The Computer Journal 14, 422-425 | `10.1093/comjnl/14.4.422` |
| Moré | 1978 | The Levenberg-Marquardt algorithm: Implementation and theory | Lecture Notes in Mathematics, 105-116 | `10.1007/BFb0067700` |
| Moré, Garbow, Hillstrom | 1981 | Testing Unconstrained Optimization Software | ACM TOMS 7, 17-41 | `10.1145/355934.355936` |
| Hager, Zhang | 2005 | A New Conjugate Gradient Method with Guaranteed Descent and an Efficient Line Search | SIAM J. Optimization 16, 170-192 | `10.1137/030601880` |
| Hager, Zhang | 2006 | Algorithm 851 | ACM TOMS 32, 113-137 | `10.1145/1132973.1132979` |
| Kelley | 1999 | Detection and Remediation of Stagnation in the Nelder-Mead Algorithm Using a Sufficient Decrease Condition | SIAM J. Optimization 10, 43-55 | `10.1137/S1052623497315203` |
| Gao, Han | 2012 | Implementing the Nelder-Mead simplex algorithm with adaptive parameters | Computational Optimization and Applications 51, 259-277 | `10.1007/s10589-010-9329-3` |
| Conn, Gould, Toint | 2000 | Trust Region Methods | SIAM | `10.1137/1.9780898719857` |
| Piessens, de Doncker-Kapenga, Überhuber, Kahaner | 1983 | Quadpack | Springer | `10.1007/978-3-642-61786-7` |
| Laurie | 1997 | Calculation of Gauss-Kronrod quadrature rules | Mathematics of Computation 66, 1133-1145 | `10.1090/S0025-5718-97-00861-2` |
| Gonnet | 2010 | Increasing the Reliability of Adaptive Quadrature Using Explicit Interpolants | ACM TOMS 37, 1-32 | `10.1145/1824801.1824804` |

## C-011: robust covariance

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| White | 1980 | A Heteroskedasticity-Consistent Covariance Matrix Estimator and a Direct Test for Heteroskedasticity | Econometrica 48, 817 | `10.2307/1912934` |
| MacKinnon, White | 1985 | Some heteroskedasticity-consistent covariance matrix estimators with improved finite sample properties | J. Econometrics 29, 305-325 | `10.1016/0304-4076(85)90158-7` |
| Long, Ervin | 2000 | Using Heteroscedasticity Consistent Standard Errors in the Linear Regression Model | The American Statistician 54, 217-224 | `10.1080/00031305.2000.10474549` |
| Cribari-Neto | 2004 | Asymptotic inference under heteroskedasticity of unknown form | Computational Statistics & Data Analysis 45, 215-233 | `10.1016/S0167-9473(02)00366-3` |
| Newey, West | 1987 | A Simple, Positive Semi-Definite, Heteroskedasticity and Autocorrelation Consistent Covariance Matrix | Econometrica 55, 703 | `10.2307/1913610` |
| Andrews | 1991 | Heteroskedasticity and Autocorrelation Consistent Covariance Matrix Estimation | Econometrica 59, 817 | `10.2307/2938229` |
| Newey, West | 1994 | Automatic Lag Selection in Covariance Matrix Estimation | Review of Economic Studies 61, 631-653 | `10.2307/2297912` |
| (authors not queried) | 2004 | Econometric Computing with HC and HAC Covariance Matrix Estimators | J. Statistical Software 11 | `10.18637/jss.v011.i10` |
| Driscoll, Kraay | 1998 | Consistent Covariance Matrix Estimation with Spatially Dependent Panel Data | Review of Economics and Statistics 80, 549-560 | `10.1162/003465398557825` |
| Cameron, Gelbach, Miller | 2011 | Robust Inference With Multiway Clustering | J. Business & Economic Statistics 29, 238-249 | `10.1198/jbes.2010.07136` |
| Cameron, Miller | 2015 | A Practitioner's Guide to Cluster-Robust Inference | J. Human Resources 50, 317-372 | `10.3368/jhr.50.2.317` |
| Pustejovsky, Tipton | 2017 | Small-Sample Methods for Cluster-Robust Variance Estimation and Hypothesis Testing in Fixed Effects Models | J. Business & Economic Statistics 36, 672-683 | `10.1080/07350015.2016.1247004` |
| MacKinnon, Nielsen, Webb | 2023 | Cluster-robust inference: A guide to empirical practice | J. Econometrics 232, 272-299 | `10.1016/j.jeconom.2022.04.001` |
| MacKinnon, Nielsen, Webb | 2023 | Fast and reliable jackknife and bootstrap methods for cluster-robust inference | J. Applied Econometrics 38, 671-694 | `10.1002/jae.2969` |
| Imbens, Kolesár | 2016 | Robust Standard Errors in Small Samples: Some Practical Advice | Review of Economics and Statistics 98, 701-712 | `10.1162/REST_a_00552` |
| Cribari-Neto, Souza, Vasconcellos | 2007 | Inference Under Heteroskedasticity and Leveraged Data | Communications in Statistics - Theory and Methods 36, 1877-1888 | `10.1080/03610920601126589` |
| Zeileis | 2006 | Object-oriented Computation of Sandwich Estimators | J. Statistical Software 16 | `10.18637/jss.v016.i09` |
| Zeileis, Köll, Graham | 2020 | Various Versatile Variances: An Object-Oriented Implementation of Clustered Covariances in R | J. Statistical Software 95 | `10.18637/jss.v095.i01` |
| Hoechle | 2007 | Robust Standard Errors for Panel Regressions with Cross-Sectional Dependence | Stata Journal 7, 281-312 | `10.1177/1536867X0700700301` |

## C-012: resampling and random numbers

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Efron | 1979 | Bootstrap Methods: Another Look at the Jackknife | Annals of Statistics 7, 1-26 | `10.1214/aos/1176344552` |
| Efron | 1987 | Better Bootstrap Confidence Intervals | JASA 82, 171-185 | `10.1080/01621459.1987.10478410` |
| Künsch | 1989 | The Jackknife and the Bootstrap for General Stationary Observations | Annals of Statistics 17, 1217-1241 | `10.1214/aos/1176347265` |
| Politis, Romano | 1994 | The Stationary Bootstrap | JASA 89, 1303-1313 | `10.1080/01621459.1994.10476870` |
| Cameron, Gelbach, Miller | 2008 | Bootstrap-Based Improvements for Inference with Clustered Errors | Review of Economics and Statistics 90, 414-427 | `10.1162/rest.90.3.414` |
| Davidson, Flachaire | 2008 | The wild bootstrap, tamed at last | J. Econometrics 146, 162-169 | `10.1016/j.jeconom.2008.08.003` |
| Salmon, Moraes, Dror, Shaw | 2011 | Parallel random numbers | Proc. SC11, 1-12 | `10.1145/2063384.2063405` |
| Efron, Tibshirani | 1994 | An Introduction to the Bootstrap | Chapman and Hall/CRC | `10.1201/9780429246593` |
| Davison, Hinkley | 1997 | Bootstrap Methods and their Application | Cambridge University Press | `10.1017/cbo9780511802843` |
| DiCiccio, Efron | 1996 | Bootstrap confidence intervals | Statistical Science 11, 189-228 | `10.1214/ss/1032280214` |
| Hesterberg | 2015 | What Teachers Should Know About the Bootstrap: Resampling in the Undergraduate Statistics Curriculum | American Statistician 69, 371-386 | `10.1080/00031305.2015.1089789` |
| Efron, Narasimhan | 2020 | The Automatic Construction of Bootstrap Confidence Intervals | J. Computational and Graphical Statistics 29, 608-619 | `10.1080/10618600.2020.1714633` |
| Phipson, Smyth | 2010 | Permutation P-values Should Never Be Zero: Calculating Exact P-values When Permutations Are Randomly Drawn | Statistical Applications in Genetics and Molecular Biology 9 | `10.2202/1544-6115.1585` |
| Besag, Clifford | 1991 | Sequential Monte Carlo p-values | Biometrika 78, 301-304 | `10.1093/biomet/78.2.301` |
| Lemire | 2019 | Fast Random Integer Generation in an Interval | ACM Trans. Modeling and Computer Simulation 29, 1-12 | `10.1145/3230636` |
| Politis, White | 2004 | Automatic Block-Length Selection for the Dependent Bootstrap | Econometric Reviews 23, 53-70 | `10.1081/ETC-120028836` |
| Patton, Politis, White | 2009 | Correction to "Automatic Block-Length Selection for the Dependent Bootstrap" by D. Politis and H. White | Econometric Reviews 28, 372-375 | `10.1080/07474930802459016` |
| Mammen | 1993 | Bootstrap and Wild Bootstrap for High Dimensional Linear Models | Annals of Statistics 21, 255-285 | `10.1214/aos/1176349025` |
| MacKinnon, Webb | 2017 | Wild Bootstrap Inference for Wildly Different Cluster Sizes | J. Applied Econometrics 32, 233-254 | `10.1002/jae.2508` |
| MacKinnon, Webb | 2018 | The wild bootstrap for few (treated) clusters | Econometrics Journal 21, 114-135 | `10.1111/ectj.12107` |
| Roodman, Nielsen, MacKinnon, Webb | 2019 | Fast and wild: Bootstrap inference in Stata using boottest | Stata Journal 19, 4-60 | `10.1177/1536867X19830877` |

## C-010: formulas and design matrices

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Wilkinson, Rogers | 1973 | Symbolic Description of Factorial Models for Analysis of Variance | Applied Statistics 22, 392 | `10.2307/2346786` |
| Nelder | 1977 | A Reformulation of Linear Models | JRSS A 140, 48 | `10.2307/2344517` |
| Schad, Vasishth, Hohenstein, Kliegl | 2020 | How to capitalize on a priori contrasts in linear (mixed) models: A tutorial | J. Memory and Language 110, 104038 | `10.1016/j.jml.2019.104038` |
| Forsythe | 1957 | Generation and Use of Orthogonal Polynomials for Data-Fitting with a Digital Computer | J. SIAM 5, 74-88 | `10.1137/0105007` |
| Brubeck, Nakatsukasa, Trefethen | 2021 | Vandermonde with Arnoldi | SIAM Review 63, 405-415 | `10.1137/19M130100X` |
| De Boor | 1972 | On calculating with B-splines | J. Approximation Theory 6, 50-62 | `10.1016/0021-9045(72)90080-9` |
| Durrleman, Simon | 1989 | Flexible regression models with cubic splines | Statistics in Medicine 8, 551-561 | `10.1002/sim.4780080504` |
| Harrell | 2015 | Regression Modeling Strategies | Springer | `10.1007/978-3-319-19425-7` |

## C-013, C-014: state space, EM, MCMC

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Kalman | 1960 | A New Approach to Linear Filtering and Prediction Problems | J. Basic Engineering 82, 35-45 | `10.1115/1.3662552` |
| Gardner, Harvey, Phillips | 1980 | Algorithm AS 154: An Algorithm for Exact Maximum Likelihood Estimation of Autoregressive-Moving Average Models by Means of Kalman Filtering | Applied Statistics 29, 311 | `10.2307/2346910` |
| De Jong | 1991 | The Diffuse Kalman Filter | Annals of Statistics 19, 1073-1083 | `10.1214/aos/1176348139` |
| Koopman | 1997 | Exact Initial Kalman Filtering and Smoothing for Nonstationary Time Series Models | JASA 92, 1630-1638 | `10.1080/01621459.1997.10473685` |
| Koopman, Durbin | 2000 | Fast Filtering and Smoothing for Multivariate State Space Models | J. Time Series Analysis 21, 281-296 | `10.1111/1467-9892.00186` |
| Koopman, Durbin | 2003 | Filtering and smoothing of state vector for diffuse state-space models | J. Time Series Analysis 24, 85-98 | `10.1111/1467-9892.00294` |
| Francke, Koopman, De Vos | 2010 | Likelihood functions for state space models with diffuse initial conditions | J. Time Series Analysis 31, 407-414 | `10.1111/j.1467-9892.2010.00673.x` |
| Durbin, Koopman | 2012 | Time Series Analysis by State Space Methods | Oxford University Press | `10.1093/acprof:oso/9780199641178.001.0001` |
| Helske | 2017 | KFAS: Exponential Family State Space Models in R | J. Statistical Software 78 | `10.18637/jss.v078.i10` |
| Bartlett | 1946 | On the Theoretical Specification and Sampling Properties of Autocorrelated Time-Series | JRSS B 8, 27-41 | `10.2307/2983611` |
| Levinson | 1946 | The Wiener (Root Mean Square) Error Criterion in Filter Design and Prediction | J. Mathematics and Physics 25, 261-278 | `10.1002/sapm1946251261` |
| Dempster, Laird, Rubin | 1977 | Maximum Likelihood from Incomplete Data Via the EM Algorithm | JRSS B 39, 1-22 | `10.1111/j.2517-6161.1977.tb01600.x` |
| Vehtari, Gelman, Simpson, Carpenter, Bürkner | 2021 | Rank-Normalization, Folding, and Localization: An Improved R-hat for Assessing Convergence of MCMC (with Discussion) | Bayesian Analysis 16, 667-718 | `10.1214/20-BA1221` |

## C-101, C-102: general.descriptives, general.crosstabs

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Hyndman, Fan | 1996 | Sample Quantiles in Statistical Packages | The American Statistician 50, 361-365 | `10.1080/00031305.1996.10473566` |
| Dixon, Tukey | 1968 | Approximate Behavior of the Distribution of Winsorized t (Trimming/Winsorization 2) | Technometrics 10, 83-98 | `10.1080/00401706.1968.10490537` |
| McGill, Tukey, Larsen | 1978 | Variations of Box Plots | The American Statistician 32, 12-16 | `10.1080/00031305.1978.10479236` |
| Freedman, Diaconis | 1981 | On the histogram as a density estimator: L2 theory | Z. Wahrscheinlichkeitstheorie verw. Gebiete 57, 453-476 | `10.1007/BF01025868` |
| Frigge, Hoaglin, Iglewicz | 1989 | Some Implementations of the Boxplot | The American Statistician 43, 50-54 | `10.1080/00031305.1989.10475612` |
| Joanes, Gill | 1998 | Comparing measures of sample skewness and kurtosis | JRSS D 47, 183-189 | `10.1111/1467-9884.00122` |
| Wilson | 1927 | Probable Inference, the Law of Succession, and Statistical Inference | JASA 22, 209-212 | `10.1080/01621459.1927.10502953` |
| Clopper, Pearson | 1934 | The use of confidence or fiducial limits illustrated in the case of the binomial | Biometrika 26, 404-413 | `10.1093/biomet/26.4.404` |
| Agresti, Coull | 1998 | Approximate is Better than "Exact" for Interval Estimation of Binomial Proportions | The American Statistician 52, 119-126 | `10.1080/00031305.1998.10480550` |
| Newcombe | 1998 | Two-sided confidence intervals for the single proportion: comparison of seven methods | Statistics in Medicine 17, 857-872 | `10.1002/(SICI)1097-0258(19980430)17:8<857::AID-SIM777>3.0.CO;2-E` |
| Brown, Cai, DasGupta | 2001 | Interval Estimation for a Binomial Proportion | Statistical Science 16, 101-133 | `10.1214/ss/1009213286` |
| Mehta, Patel | 1983 | A Network Algorithm for Performing Fisher's Exact Test in r x c Contingency Tables | JASA 78, 427-434 | `10.1080/01621459.1983.10477989` |
| Bergsma | 2013 | A bias-correction for Cramér's V and Tschuprow's T | J. Korean Statistical Society 42, 323-328 | `10.1016/j.jkss.2012.10.002` |
| Newcombe | 1998 | Interval estimation for the difference between independent proportions: comparison of eleven methods | Statistics in Medicine 17, 873-890 | `10.1002/(sici)1097-0258(19980430)17:8<873::aid-sim779>3.0.co;2-i` |
| Anscombe | 1956 | On estimating binomial response relations | Biometrika 43, 461-464 | `10.1093/biomet/43.3-4.461` |
| Katz, Baptista, Azen, Pike | 1978 | Obtaining Confidence Intervals for the Risk Ratio in Cohort Studies | Biometrics 34, 469 | `10.2307/2530610` |
| Woolf | 1955 | On estimating the relation between blood group and disease | Annals of Human Genetics 19, 251-253 | `10.1111/j.1469-1809.1955.tb01348.x` |
| Miettinen, Nurminen | 1985 | Comparative analysis of two rates | Statistics in Medicine 4, 213-226 | `10.1002/sim.4780040211` |
| Campbell | 2007 | Chi-squared and Fisher-Irwin tests of two-by-two tables with small sample recommendations | Statistics in Medicine 26, 3661-3675 | `10.1002/sim.2832` |
| Hope | 1968 | A Simplified Monte Carlo Significance Test Procedure | JRSS B 30, 582-598 | `10.1111/j.2517-6161.1968.tb00759.x` |
| Patefield | 1981 | Algorithm AS 159: An Efficient Method of Generating Random R x C Tables with Given Row and Column Totals | Applied Statistics 30, 91 | `10.2307/2346669` |
| Goodman, Kruskal | 1954 | Measures of Association for Cross Classifications | JASA 49, 732-764 | `10.1080/01621459.1954.10501231` |
| Goodman, Kruskal | 1963 | Measures of Association for Cross Classifications III: Approximate Sampling Theory | JASA 58, 310-364 | `10.1080/01621459.1963.10500850` |
| Cochran | 1954 | Some Methods for Strengthening the Common chi-squared Tests | Biometrics 10, 417 | `10.2307/3001616` |
| Lydersen, Fagerland, Laake | 2009 | Recommended tests for association in 2x2 tables | Statistics in Medicine 28, 1159-1175 | `10.1002/sim.3531` |
| Fagerland, Lydersen, Laake | 2015 | Recommended confidence intervals for two independent binomial proportions | Statistical Methods in Medical Research 24, 224-254 | `10.1177/0962280211415469` |
| Fagerland | 2012 | Exact and mid-p confidence intervals for the odds ratio | Stata Journal 12, 505-514 | `10.1177/1536867X1201200311` |
| Koopman | 1984 | Confidence Intervals for the Ratio of Two Binomial Proportions | Biometrics 40, 513 | `10.2307/2531405` |
| Agresti, Caffo | 2000 | Simple and Effective Confidence Intervals for Proportions and Differences of Proportions Result from Adding Two Successes and Two Failures | American Statistician 54, 280-288 | `10.1080/00031305.2000.10474560` |
| Smithson | 2003 | Confidence Intervals | book | `10.4135/9781412983761` |

## C-103, C-104: general.assumptions, general.ttest

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Royston | 1992 | Approximating the Shapiro-Wilk W-test for non-normality | Statistics and Computing 2, 117-119 | `10.1007/BF01891203` |
| Royston | 1995 | Remark AS R94: A Remark on Algorithm AS 181: The W-test for Normality | Applied Statistics 44, 547 | `10.2307/2986146` |
| Shapiro, Wilk | 1965 | An analysis of variance test for normality (complete samples) | Biometrika 52, 591-611 | `10.1093/biomet/52.3-4.591` |
| Lilliefors | 1967 | On the Kolmogorov-Smirnov Test for Normality with Mean and Variance Unknown | JASA 62, 399-402 | `10.1080/01621459.1967.10482916` |
| Dallal, Wilkinson | 1986 | An Analytic Approximation to the Distribution of Lilliefors's Test Statistic for Normality | The American Statistician 40, 294-296 | `10.1080/00031305.1986.10475419` |
| Brown, Forsythe | 1974 | Robust Tests for the Equality of Variances | JASA 69, 364-367 | `10.1080/01621459.1974.10482955` |
| Conover, Johnson, Johnson | 1981 | A Comparative Study of Tests for Homogeneity of Variances, with Applications to the Outer Continental Shelf Bidding Data | Technometrics 23, 351-361 | `10.1080/00401706.1981.10487680` |
| Bartlett | 1937 | Properties of sufficiency and statistical tests | Proc. Royal Society A 160, 268-282 | `10.1098/rspa.1937.0109` |
| Welch | 1947 | The generalization of 'Student's' problem when several different population variances are involved | Biometrika 34, 28-35 | `10.1093/biomet/34.1-2.28` |
| Satterthwaite | 1946 | An Approximate Distribution of Estimates of Variance Components | Biometrics Bulletin 2, 110 | `10.2307/3002019` |
| Delacre, Lakens, Leys | 2017 | Why Psychologists Should by Default Use Welch's t-test Instead of Student's t-test | International Review of Social Psychology 30, 92-101 | `10.5334/irsp.82` |
| Stephens | 1974 | EDF Statistics for Goodness of Fit and Some Comparisons | JASA 69, 730-737 | `10.1080/01621459.1974.10480196` |
| Zimmerman | 2004 | A note on preliminary tests of equality of variances | British J. Mathematical and Statistical Psychology 57, 173-181 | `10.1348/000711004849222` |
| Rochon, Gondan, Kieser | 2012 | To test or not to test: Preliminary assessment of normality when comparing two independent samples | BMC Medical Research Methodology 12 | `10.1186/1471-2288-12-81` |
| Hedges | 1981 | Distribution Theory for Glass's Estimator of Effect size and Related Estimators | J. Educational Statistics 6, 107-128 | `10.3102/10769986006002107` |
| Cumming, Finch | 2001 | A Primer on the Understanding, Use, and Calculation of Confidence Intervals that are Based on Central and Noncentral Distributions | Educational and Psychological Measurement 61, 532-574 | `10.1177/0013164401614002` |
| Goulet-Pelletier, Cousineau | 2018 | A review of effect sizes and their confidence intervals, Part I: The Cohen's d family | The Quantitative Methods for Psychology 14, 242-265 | `10.20982/tqmp.14.4.p242` |
| Goulet-Pelletier, Cousineau | 2020 | Erratum to Appendix C of "A review of effect sizes and their confidence intervals, Part I: The Cohen's d family" | The Quantitative Methods for Psychology 16, 422-423 | `10.20982/tqmp.16.4.p422` |
| Fitts | 2020 | Commentary on "A review of effect sizes and their confidence intervals, Part I: The Cohen's d family": The degrees of freedom for paired samples designs | The Quantitative Methods for Psychology 16, 281-294 | `10.20982/tqmp.16.4.p281` |
| Cousineau, Goulet-Pelletier | 2021 | A study of confidence intervals for Cohen's dp in within-subject designs with new proposals | The Quantitative Methods for Psychology 17, 51-75 | `10.20982/tqmp.17.1.p051` |
| Delacre, Lakens, Ley, Liu, Leys | 2021 | Why Hedges' g*s based on the non-pooled standard deviation should be reported with Welch's t-test | PsyArXiv | `10.31234/osf.io/tu6mp` |

## C-105, C-106: general.anova, general.posthoc

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Welch | 1951 | On the comparison of several mean values: an alternative approach | Biometrika 38, 330-336 | `10.1093/biomet/38.3-4.330` |
| Pillai | 1955 | Some New Test Criteria in Multivariate Analysis | Annals of Mathematical Statistics 26, 117-121 | `10.1214/aoms/1177728599` |
| Kramer | 1956 | Extension of Multiple Range Tests to Group Means with Unequal Numbers of Replications | Biometrics 12, 307 | `10.2307/3001469` |
| Hayter | 1984 | A Proof of the Conjecture that the Tukey-Kramer Multiple Comparisons Procedure is Conservative | Annals of Statistics 12, 61-75 | `10.1214/aos/1176346392` |
| Games, Howell | 1976 | Pairwise Multiple Comparison Procedures with Unequal N's and/or Variances: A Monte Carlo Study | J. Educational Statistics 1, 113-125 | `10.3102/10769986001002113` |
| Langsrud | 2003 | ANOVA for unbalanced data: Use Type II instead of Type III sums of squares | Statistics and Computing 13, 163-167 | `10.1023/A:1023260610025` |
| Delacre, Leys, Mora, Lakens | 2019 | Taking Parametric Assumptions Seriously: Arguments for the Use of Welch's F-test instead of the Classical F-test in One-Way ANOVA | International Review of Social Psychology 32, 13 | `10.5334/irsp.198` |
| Steiger | 2004 | Beyond the F Test: Effect Size Confidence Intervals and Tests of Close Fit in the Analysis of Variance and Contrast Analysis | Psychological Methods 9, 164-182 | `10.1037/1082-989X.9.2.164` |
| Lakens | 2013 | Calculating and reporting effect sizes to facilitate cumulative science: a practical primer for t-tests and ANOVAs | Frontiers in Psychology 4 | `10.3389/fpsyg.2013.00863` |
| Okada | 2013 | Is Omega Squared Less Biased? a Comparison of Three Major Effect Size Indices in One-Way Anova | Behaviormetrika 40, 129-147 | `10.2333/bhmk.40.129` |
| Olejnik, Algina | 2003 | Generalized Eta and Omega Squared Statistics: Measures of Effect Size for Some Common Research Designs | Psychological Methods 8, 434-447 | `10.1037/1082-989X.8.4.434` |
| Searle, Speed, Milliken | 1980 | Population Marginal Means in the Linear Model: An Alternative to Least Squares Means | The American Statistician 34, 216-221 | `10.1080/00031305.1980.10483031` |
| Dunn | 1961 | Multiple Comparisons among Means | Journal of the American Statistical Association 56, 52-64 | `10.1080/01621459.1961.10482090` |
| Sauder, DeMars | 2019 | An Updated Recommendation for Multiple Comparisons | Advances in Methods and Practices in Psychological Science 2, 26-44 | `10.1177/2515245918808784` |
| Lee, Lee | 2018 | What is the proper way to apply the multiple comparison test? | Korean Journal of Anesthesiology 71, 353-360 | `10.4097/kja.d.18.00242` |

## C-107, C-108: general.nonpar, general.corr

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Mann, Whitney | 1947 | On a Test of Whether one of Two Random Variables is Stochastically Larger than the Other | Annals of Mathematical Statistics 18, 50-60 | `10.1214/aoms/1177730491` |
| Wilcoxon | 1945 | Individual Comparisons by Ranking Methods | Biometrics Bulletin 1, 80 | `10.2307/3001968` |
| Kruskal, Wallis | 1952 | Use of Ranks in One-Criterion Variance Analysis | JASA 47, 583-621 | `10.1080/01621459.1952.10483441` |
| Friedman | 1937 | The Use of Ranks to Avoid the Assumption of Normality Implicit in the Analysis of Variance | JASA 32, 675-701 | `10.1080/01621459.1937.10503522` |
| Iman, Davenport | 1980 | Approximations of the critical region of the Friedman statistic | Communications in Statistics - Theory and Methods 9, 571-595 | `10.1080/03610928008827904` |
| Kendall | 1938 | A new measure of rank correlation | Biometrika 30, 81-93 | `10.1093/biomet/30.1-2.81` |
| Knight | 1966 | A Computer Method for Calculating Kendall's Tau with Ungrouped Data | JASA 61, 436-439 | `10.1080/01621459.1966.10480879` |
| Fieller, Hartley, Pearson | 1957 | Tests for rank correlation coefficients. I | Biometrika 44, 470-481 | `10.1093/biomet/44.3-4.470` |
| Best, Roberts | 1975 | Algorithm AS 89: The Upper Tail Probabilities of Spearman's Rho | Applied Statistics 24, 377 | `10.2307/2347111` |
| Pratt | 1959 | Remarks on Zeros and Ties in the Wilcoxon Signed Rank Procedures | JASA 54, 655-667 | `10.1080/01621459.1959.10501526` |
| Hodges, Lehmann | 1963 | Estimates of Location Based on Rank Tests | Annals of Mathematical Statistics 34, 598-611 | `10.1214/aoms/1177704172` |
| Conover, Iman | 1981 | Rank Transformations as a Bridge between Parametric and Nonparametric Statistics | The American Statistician 35, 124-129 | `10.1080/00031305.1981.10479327` |
| Fritz, Morris, Richler | 2012 | Effect size estimates: Current use, calculations, and interpretation | J. Experimental Psychology: General 141, 2-18 | `10.1037/a0024338` |
| Divine, Norton, Barón, Juarez-Colunga | 2018 | The Wilcoxon-Mann-Whitney Procedure Fails as a Test of Medians | The American Statistician 72, 278-286 | `10.1080/00031305.2017.1305291` |
| Bonett, Wright | 2000 | Sample Size Requirements for Estimating Pearson, Kendall and Spearman Correlations | Psychometrika 65, 23-28 | `10.1007/BF02294183` |
| Ruscio | 2008 | Constructing Confidence Intervals for Spearman's Rank Correlation with Ordinal Data: A Simulation Study Comparing Analytic and Bootstrap Methods | J. Modern Applied Statistical Methods 7, 416-434 | `10.22237/jmasm/1225512360` |
| Bishara, Hittner | 2016 | Confidence intervals for correlations when data are not normal | Behavior Research Methods 49, 294-309 | `10.3758/s13428-016-0702-8` |
| Bauer | 1972 | Constructing Confidence Sets Using Rank Statistics | Journal of the American Statistical Association 67, 687-690 | `10.1080/01621459.1972.10481279` |
| Kendall, Babington Smith | 1939 | The Problem of m Rankings | Annals of Mathematical Statistics 10, 275-287 | `10.1214/aoms/1177732186` |
| Pearson | 1900 | On the Criterion That a Given System of Deviations from the Probable in the Case of a Correlated System of Variables Is Such That It Can Be Reasonably Supposed to Have Arisen from Random Sampling | Philosophical Magazine 50, 157-175 | `10.1080/14786440009463897` |
| Spearman | 1904 | The Proof and Measurement of Association between Two Things | The American Journal of Psychology 15, 72 | `10.2307/1412159` |

## C-109 to C-112: general.reliability, dimred, cluster, discriminant

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Cronbach | 1951 | Coefficient Alpha and the Internal Structure of Tests | Psychometrika 16, 297-334 | `10.1007/BF02310555` |
| Feldt | 1965 | The Approximate Sampling Distribution of Kuder-Richardson Reliability Coefficient Twenty | Psychometrika 30, 357-370 | `10.1007/BF02289499` |
| McNeish | 2018 | Thanks coefficient alpha, we'll take it from here. | Psychological Methods 23, 412-433 | `10.1037/met0000144` |
| Hayes, Coutts | 2020 | Use Omega Rather than Cronbach's Alpha for Estimating Reliability. But… | Communication Methods and Measures 14, 1-24 | `10.1080/19312458.2020.1718629` |
| Kelley, Pornprasertmanit | 2016 | Confidence intervals for population reliability coefficients: Evaluation of methods, recommendations, and software for composite measures | Psychological Methods 21, 69-92 | `10.1037/a0040086` |
| Flora | 2020 | Your Coefficient Alpha Is Probably Wrong, but Which Coefficient Omega Is Right? A Tutorial on Using R to Obtain Better Reliability Estimates | Advances in Methods and Practices in Psychological Science 3, 484-501 | `10.1177/2515245920951747` |
| Horn | 1965 | A Rationale and Test for the Number of Factors in Factor Analysis | Psychometrika 30, 179-185 | `10.1007/BF02289447` |
| Jöreskog | 1967 | Some Contributions to Maximum Likelihood Factor Analysis | Psychometrika 32, 443-482 | `10.1007/BF02289658` |
| Kaiser | 1958 | The Varimax Criterion for Analytic Rotation in Factor Analysis | Psychometrika 23, 187-200 | `10.1007/BF02289233` |
| Kaiser | 1974 | An Index of Factorial Simplicity | Psychometrika 39, 31-36 | `10.1007/BF02291575` |
| Jennrich, Sampson | 1966 | Rotation for Simple Loadings | Psychometrika 31, 313-323 | `10.1007/BF02289465` |
| Bernaards, Jennrich | 2005 | Gradient Projection Algorithms and Software for Arbitrary Rotation Criteria in Factor Analysis | Educational and Psychological Measurement 65, 676-696 | `10.1177/0013164404272507` |
| Lloyd | 1982 | Least squares quantization in PCM | IEEE Trans. Information Theory 28, 129-137 | `10.1109/TIT.1982.1056489` |
| Hartigan, Wong | 1979 | Algorithm AS 136: A K-Means Clustering Algorithm | Applied Statistics 28, 100 | `10.2307/2346830` |
| Ward | 1963 | Hierarchical Grouping to Optimize an Objective Function | JASA 58, 236-244 | `10.1080/01621459.1963.10500845` |
| Murtagh, Legendre | 2014 | Ward's Hierarchical Agglomerative Clustering Method: Which Algorithms Implement Ward's Criterion? | J. Classification 31, 274-295 | `10.1007/s00357-014-9161-z` |
| Fisher | 1936 | The use of multiple measurements in taxonomic problems | Annals of Eugenics 7, 179-188 | `10.1111/j.1469-1809.1936.tb02137.x` |

## C-113 to C-118: general.reg, glm, mixed, survival, diag, missing

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Albert, Anderson | 1984 | On the existence of maximum likelihood estimates in logistic regression models | Biometrika 71, 1-10 | `10.1093/biomet/71.1.1` |
| McCullagh | 1980 | Regression Models for Ordinal Data | JRSS B 42, 109-127 | `10.1111/j.2517-6161.1980.tb01109.x` |
| Cook | 1977 | Detection of Influential Observation in Linear Regression | Technometrics 19, 15-18 | `10.1080/00401706.1977.10489493` |
| Nelder, Wedderburn | 1972 | Generalized Linear Models | JRSS A 135, 370 | `10.2307/2344614` |
| Lawless | 1987 | Negative binomial and mixed Poisson regression | Canadian J. Statistics 15, 209-225 | `10.2307/3314912` |
| Laird, Ware | 1982 | Random-Effects Models for Longitudinal Data | Biometrics 38, 963 | `10.2307/2529876` |
| Bates, Mächler, Bolker, Walker | 2015 | Fitting Linear Mixed-Effects Models Using lme4 | J. Statistical Software 67 | `10.18637/jss.v067.i01` |
| Kenward, Roger | 1997 | Small Sample Inference for Fixed Effects from Restricted Maximum Likelihood | Biometrics 53, 983 | `10.2307/2533558` |
| Kaplan, Meier | 1958 | Nonparametric Estimation from Incomplete Observations | JASA 53, 457-481 | `10.1080/01621459.1958.10501452` |
| Cox | 1972 | Regression Models and Life-Tables | JRSS B 34, 187-202 | `10.1111/j.2517-6161.1972.tb00899.x` |
| Breslow | 1974 | Covariance Analysis of Censored Survival Data | Biometrics 30, 89 | `10.2307/2529620` |
| Efron | 1977 | The Efficiency of Cox's Likelihood Function for Censored Data | JASA 72, 557-565 | `10.1080/01621459.1977.10480613` |
| Hanley, McNeil | 1982 | The meaning and use of the area under a receiver operating characteristic (ROC) curve. | Radiology 143, 29-36 | `10.1148/radiology.143.1.7063747` |
| DeLong, DeLong, Clarke-Pearson | 1988 | Comparing the Areas under Two or More Correlated Receiver Operating Characteristic Curves: A Nonparametric Approach | Biometrics 44, 837 | `10.2307/2531595` |
| Rubin | 1976 | Inference and missing data | Biometrika 63, 581-592 | `10.1093/biomet/63.3.581` |
| Little | 1988 | A Test of Missing Completely at Random for Multivariate Data with Missing Values | JASA 83, 1198-1202 | `10.1080/01621459.1988.10478722` |

## C-119, C-120: econ.ts

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Dickey, Fuller | 1979 | Distribution of the Estimators for Autoregressive Time Series with a Unit Root | JASA 74, 427-431 | `10.1080/01621459.1979.10482531` |
| Said, Dickey | 1984 | Testing for unit roots in autoregressive-moving average models of unknown order | Biometrika 71, 599-607 | `10.1093/biomet/71.3.599` |
| MacKinnon | 1996 | Numerical distribution functions for unit root and cointegration tests | J. Applied Econometrics 11, 601-618 | `10.1002/(SICI)1099-1255(199611)11:6<601::AID-JAE417>3.0.CO;2-T` |
| (authors not queried) | 1988 | Testing for a unit root in time series regression | Biometrika 75, 335-346 | `10.1093/biomet/75.2.335` |
| Kwiatkowski, Phillips, Schmidt, Shin | 1992 | Testing the null hypothesis of stationarity against the alternative of a unit root | J. Econometrics 54, 159-178 | `10.1016/0304-4076(92)90104-Y` |
| Zivot, Andrews | 1992 | Further Evidence on the Great Crash, the Oil-Price Shock, and the Unit-Root Hypothesis | J. Business & Economic Statistics 10, 251-270 | `10.1080/07350015.1992.10509904` |
| Hodrick, Prescott | 1997 | Postwar U.S. Business Cycles: An Empirical Investigation | J. Money, Credit and Banking 29, 1 | `10.2307/2953682` |
| Hamilton | 2018 | Why You Should Never Use the Hodrick-Prescott Filter | Review of Economics and Statistics 100, 831-843 | `10.1162/rest_a_00706` |
| Hyndman, Khandakar | 2008 | Automatic Time Series Forecasting: The forecast Package for R | J. Statistical Software 27 | `10.18637/jss.v027.i03` |
| Pesaran, Shin, Smith | 2001 | Bounds testing approaches to the analysis of level relationships | J. Applied Econometrics 16, 289-326 | `10.1002/jae.616` |
| Narayan | 2005 | The saving and investment nexus for China: evidence from cointegration tests | Applied Economics 37, 1979-1990 | `10.1080/00036840500278103` |
| Kripfganz, Schneider | 2020 | Response Surface Regressions for Critical Value Bounds and Approximate p-values in Equilibrium Correction Models | Oxford Bulletin of Economics and Statistics 82, 1456-1481 | `10.1111/obes.12377` |
| Engle, Granger | 1987 | Co-Integration and Error Correction: Representation, Estimation, and Testing | Econometrica 55, 251 | `10.2307/1913236` |
| Johansen | 1988 | Statistical analysis of cointegration vectors | J. Economic Dynamics and Control 12, 231-254 | `10.1016/0165-1889(88)90041-3` |
| Johansen | 1991 | Estimation and Hypothesis Testing of Cointegration Vectors in Gaussian Vector Autoregressive Models | Econometrica 59, 1551 | `10.2307/2938278` |
| MacKinnon, Haug, Michelis | 1999 | Numerical distribution functions of likelihood ratio tests for cointegration | J. Applied Econometrics 14, 563-577 | `10.1002/(SICI)1099-1255(199909/10)14:5<563::AID-JAE530>3.0.CO;2-R` |
| Sims | 1980 | Macroeconomics and Reality | Econometrica 48, 1 | `10.2307/1912017` |
| Granger | 1969 | Investigating Causal Relations by Econometric Models and Cross-spectral Methods | Econometrica 37, 424 | `10.2307/1912791` |
| Bollerslev | 1986 | Generalized autoregressive conditional heteroskedasticity | J. Econometrics 31, 307-327 | `10.1016/0304-4076(86)90063-1` |
| Nelson | 1991 | Conditional Heteroskedasticity in Asset Returns: A New Approach | Econometrica 59, 347 | `10.2307/2938260` |
| Glosten, Jagannathan, Runkle | 1993 | On the Relation between the Expected Value and the Volatility of the Nominal Excess Return on Stocks | J. Finance 48, 1779-1801 | `10.1111/j.1540-6261.1993.tb05128.x` |
| Bollerslev, Wooldridge | 1992 | Quasi-maximum likelihood estimation and inference in dynamic models with time-varying covariances | Econometric Reviews 11, 143-172 | `10.1080/07474939208800229` |
| Fiorentini, Calzolari, Panattoni | 1996 | Analytic derivatives and the computation of GARCH estimates | J. Applied Econometrics 11, 399-417 | `10.1002/(SICI)1099-1255(199607)11:4<399::AID-JAE401>3.0.CO;2-R` |
| Diebold, Mariano | 1995 | Comparing Predictive Accuracy | J. Business & Economic Statistics 13, 253-263 | `10.1080/07350015.1995.10524599` |
| Hyndman, Koehler | 2006 | Another look at measures of forecast accuracy | International J. Forecasting 22, 679-688 | `10.1016/j.ijforecast.2006.03.001` |

## C-121: econ.diag

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Breusch | 1978 | Testing for autocorrelation in dynamic linear models | Australian Economic Papers 17, 334-355 | `10.1111/j.1467-8454.1978.tb00635.x` |
| Godfrey | 1978 | Testing Against General Autoregressive and Moving Average Error Models when the Regressors Include Lagged Dependent Variables | Econometrica 46, 1293 | `10.2307/1913829` |
| Engle | 1982 | Autoregressive Conditional Heteroscedasticity with Estimates of the Variance of United Kingdom Inflation | Econometrica 50, 987 | `10.2307/1912773` |
| Jarque, Bera | 1980 | Efficient tests for normality, homoscedasticity and serial independence of regression residuals | Economics Letters 6, 255-259 | `10.1016/0165-1765(80)90024-5` |
| Jarque, Bera | 1987 | A Test for Normality of Observations and Regression Residuals | International Statistical Review 55, 163 | `10.2307/1403192` |
| Chow | 1960 | Tests of Equality Between Sets of Coefficients in Two Linear Regressions | Econometrica 28, 591 | `10.2307/1910133` |
| Andrews | 1993 | Tests for Parameter Instability and Structural Change With Unknown Change Point | Econometrica 61, 821 | `10.2307/2951764` |
| Hansen | 1997 | Approximate Asymptotic P Values for Structural-Change Tests | J. Business & Economic Statistics 15, 60-67 | `10.1080/07350015.1997.10524687` |
| Bai, Perron | 1998 | Estimating and Testing Linear Models with Multiple Structural Changes | Econometrica 66, 47 | `10.2307/2998540` |
| Bai, Perron | 2002 | Computation and analysis of multiple structural change models | J. Applied Econometrics 18, 1-22 | `10.1002/jae.659` |
| Brown, Durbin, Evans | 1975 | Techniques for Testing the Constancy of Regression Relationships Over Time | JRSS B 37, 149-163 | `10.1111/j.2517-6161.1975.tb01532.x` |
| Breusch, Pagan | 1979 | A Simple Test for Heteroscedasticity and Random Coefficient Variation | Econometrica 47, 1287 | `10.2307/1911963` |
| Koenker | 1981 | A note on studentizing a test for heteroscedasticity | J. Econometrics 17, 107-112 | `10.1016/0304-4076(81)90062-2` |
| Durbin, Watson | 1950 | Testing for serial correlation in least squares regression. I | Biometrika 37, 409-428 | `10.1093/biomet/37.3-4.409` |
| Ljung, Box | 1978 | On a measure of lack of fit in time series models | Biometrika 65, 297-303 | `10.1093/biomet/65.2.297` |

## C-122 to C-124: econ.panel, econ.micro, econ.post

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Hausman | 1978 | Specification Tests in Econometrics | Econometrica 46, 1251 | `10.2307/1913827` |
| Swamy, Arora | 1972 | The Exact Finite Sample Properties of the Estimators of Coefficients in the Error Components Regression Models | Econometrica 40, 261 | `10.2307/1909405` |
| Guimarães, Portugal | 2010 | A Simple Feasible Procedure to fit Models with High-dimensional Fixed Effects | The Stata Journal 10, 628-649 | `10.1177/1536867X1101000406` |
| Arellano, Bond | 1991 | Some Tests of Specification for Panel Data: Monte Carlo Evidence and an Application to Employment Equations | Review of Economic Studies 58, 277 | `10.2307/2297968` |
| (authors not queried) | 1995 | Another look at the instrumental variable estimation of error-components models | J. Econometrics 68, 29-51 | `10.1016/0304-4076(94)01642-D` |
| Blundell, Bond | 1998 | Initial conditions and moment restrictions in dynamic panel data models | J. Econometrics 87, 115-143 | `10.1016/S0304-4076(98)00009-8` |
| Windmeijer | 2005 | A finite sample correction for the variance of linear efficient two-step GMM estimators | J. Econometrics 126, 25-51 | `10.1016/j.jeconom.2004.02.005` |
| Roodman | 2009 | How to do Xtabond2: An Introduction to Difference and System GMM in Stata | The Stata Journal 9, 86-136 | `10.1177/1536867X0900900106` |
| Tobin | 1958 | Estimation of Relationships for Limited Dependent Variables | Econometrica 26, 24 | `10.2307/1907382` |
| Heckman | 1979 | Sample Selection Bias as a Specification Error | Econometrica 47, 153 | `10.2307/1912352` |
| Koenker, Bassett | 1978 | Regression Quantiles | Econometrica 46, 33 | `10.2307/1913643` |
| Koenker, D'Orey | 1987 | Algorithm AS 229: Computing Regression Quantiles | Applied Statistics 36, 383 | `10.2307/2347802` |
| Akaike | 1974 | A new look at the statistical model identification | IEEE Trans. Automatic Control 19, 716-723 | `10.1109/TAC.1974.1100705` |
| Schwarz | 1978 | Estimating the Dimension of a Model | Annals of Statistics 6, 461-464 | `10.1214/aos/1176344136` |

## C-125 to C-129: causal.did, sdid, matching, rdd, experiment

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Callaway, Sant'Anna | 2021 | Difference-in-Differences with multiple time periods | J. Econometrics 225, 200-230 | `10.1016/j.jeconom.2020.12.001` |
| Sun, Abraham | 2021 | Estimating dynamic treatment effects in event studies with heterogeneous treatment effects | J. Econometrics 225, 175-199 | `10.1016/j.jeconom.2020.09.006` |
| Borusyak, Jaravel, Spiess | 2024 | Revisiting Event-Study Designs: Robust and Efficient Estimation | Review of Economic Studies 91, 3253-3285 | `10.1093/restud/rdae007` |
| Dube, Girardi, Jordà, Taylor | 2025 | A Local Projections Approach to Difference-in-Differences | J. Applied Econometrics 40, 741-758 | `10.1002/jae.70000` |
| Rambachan, Roth | 2023 | A More Credible Approach to Parallel Trends | Review of Economic Studies 90, 2555-2591 | `10.1093/restud/rdad018` |
| Roth | 2022 | Pretest with Caution: Event-Study Estimates after Testing for Parallel Trends | AER: Insights 4, 305-322 | `10.1257/aeri.20210236` |
| Goodman-Bacon | 2021 | Difference-in-differences with variation in treatment timing | J. Econometrics 225, 254-277 | `10.1016/j.jeconom.2021.03.014` |
| Roth, Sant'Anna, Bilinski, Poe | 2023 | What's trending in difference-in-differences? A synthesis of the recent econometrics literature | J. Econometrics 235, 2218-2244 | `10.1016/j.jeconom.2023.03.008` |
| Callaway, Goodman-Bacon, Sant'Anna | 2026 | Difference-in-Differences with a Continuous Treatment | American Economic Review 116, 4437-4483 | `10.1257/aer.20240137` |
| Arkhangelsky, Athey, Hirshberg, Imbens, Wager | 2021 | Synthetic Difference-in-Differences | American Economic Review 111, 4088-4118 | `10.1257/aer.20190159` |
| Rosenbaum, Rubin | 1983 | The central role of the propensity score in observational studies for causal effects | Biometrika 70, 41-55 | `10.1093/biomet/70.1.41` |
| Robins et al. | (not shown) | Estimation of Regression Coefficients When Some Regressors are not Always Observed | (not shown) | `10.1080/01621459.1994.10476818` |
| Abadie, Imbens | 2006 | Large Sample Properties of Matching Estimators for Average Treatment Effects | Econometrica 74, 235-267 | `10.1111/j.1468-0262.2006.00655.x` |
| Abadie, Imbens | (not shown) | Matching on the Estimated Propensity Score | (not shown) | `10.3982/ECTA11293` |
| Austin | 2009 | Balance diagnostics for comparing the distribution of baseline covariates between treatment groups in propensity-score matched samples | Statistics in Medicine 28, 3083-3107 | `10.1002/sim.3697` |
| Calonico, Cattaneo, Titiunik | 2014 | Robust Nonparametric Confidence Intervals for Regression-Discontinuity Designs | Econometrica 82, 2295-2326 | `10.3982/ECTA11757` |
| Calonico, Cattaneo, Farrell, Titiunik | 2019 | Regression Discontinuity Designs Using Covariates | Review of Economics and Statistics 101, 442-451 | `10.1162/rest_a_00760` |
| Calonico, Cattaneo, Farrell | 2019 | Optimal bandwidth choice for robust bias-corrected inference in regression discontinuity designs | The Econometrics Journal 23, 192-210 | `10.1093/ectj/utz022` |

## C-130 to C-133: sem.pls, sem.eval, sem.cb

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| Dijkstra, Henseler | 2015 | Consistent Partial Least Squares Path Modeling | MIS Quarterly 39, 297-316 | `10.25300/MISQ/2015/39.2.02` |
| Nitzl, Roldan, Cepeda | 2016 | Mediation analysis in partial least squares path modeling | Industrial Management & Data Systems 116, 1849-1864 | `10.1108/IMDS-07-2015-0302` |
| Henseler, Chin | 2010 | A Comparison of Approaches for the Analysis of Interaction Effects Between Latent Variables Using Partial Least Squares Path Modeling | Structural Equation Modeling 17, 82-109 | `10.1080/10705510903439003` |
| Sarstedt, Hair, Cheah, Becker, Ringle | 2019 | How to Specify, Estimate, and Validate Higher-Order Constructs in PLS-SEM | Australasian Marketing Journal 27, 197-211 | `10.1016/j.ausmj.2019.05.003` |
| Henseler, Ringle, Sarstedt | 2016 | Testing measurement invariance of composites using partial least squares | International Marketing Review 33, 405-431 | `10.1108/IMR-09-2014-0304` |
| Hahn, Johnson, Herrmann, Huber | 2002 | Capturing Customer Heterogeneity using a Finite Mixture PLS Approach | Schmalenbach Business Review 54, 243-269 | `10.1007/BF03396655` |
| Park, Gupta | 2012 | Handling Endogenous Regressors by Joint Estimation Using Copulas | Marketing Science 31, 567-586 | `10.1287/mksc.1120.0718` |
| Hult et al. | (not shown) | Addressing Endogeneity in International Marketing Applications of Partial Least Squares Structural Equation Modeling | (not shown) | `10.1509/jim.17.0151` |
| Becker, Proksch, Ringle | 2021 | Revisiting Gaussian copulas to handle endogenous regressors | J. Academy of Marketing Science 50, 46-66 | `10.1007/s11747-021-00805-y` |
| Shmueli et al. | 2019 | Predictive model assessment in PLS-SEM: guidelines for using PLSpredict | European J. Marketing 53, 2322-2347 | `10.1108/EJM-02-2019-0189` |
| Liengaard et al. | 2020 | Prediction: Coveted, Yet Forsaken? Introducing a Cross-Validated Predictive Ability Test in Partial Least Squares Path Modeling | Decision Sciences 52, 362-392 | `10.1111/deci.12445` |
| Sharma, Liengaard, Hair, Sarstedt, Ringle | 2022 | Predictive model assessment and selection in composite-based modeling using PLS-SEM: extensions and guidelines for using CVPAT | European J. Marketing 57, 1662-1677 | `10.1108/EJM-08-2020-0636` |
| Ringle, Sarstedt | 2016 | Gain more insight from your PLS-SEM results | Industrial Management & Data Systems 116, 1865-1886 | `10.1108/IMDS-10-2015-0449` |
| Dul | 2015 | Necessary Condition Analysis (NCA) | Organizational Research Methods 19, 10-52 | `10.1177/1094428115584005` |
| Dul, van der Laan, Kuik | (not shown) | A Statistical Significance Test for Necessary Condition Analysis | (not shown) | `10.1177/1094428118795272` |
| Hair, Sarstedt, Ringle, Sharma, Liengaard | 2024 | Going beyond the untold facts in PLS-SEM and moving forward | European J. Marketing 58, 81-106 | `10.1108/EJM-08-2023-0645` |
| Henseler, Ringle, Sarstedt | 2014 | A new criterion for assessing discriminant validity in variance-based structural equation modeling | J. Academy of Marketing Science 43, 115-135 | `10.1007/s11747-014-0403-8` |
| Roemer, Schuberth, Henseler | 2021 | HTMT2 - an improved criterion for assessing discriminant validity in structural equation modeling | Industrial Management & Data Systems 121, 2637-2650 | `10.1108/IMDS-02-2021-0082` |
| Fornell, Larcker | 1981 | Evaluating Structural Equation Models with Unobservable Variables and Measurement Error | J. Marketing Research 18, 39-50 | `10.1177/002224378101800104` |
| Satorra, Bentler | 2001 | A Scaled Difference Chi-Square Test Statistic for Moment Structure Analysis | Psychometrika 66, 507-514 | `10.1007/BF02296192` |
| Hu, Bentler | 1999 | Cutoff criteria for fit indexes in covariance structure analysis: Conventional criteria versus new alternatives | Structural Equation Modeling 6, 1-55 | `10.1080/10705519909540118` |
| Rosseel | 2012 | lavaan: An R Package for Structural Equation Modeling | J. Statistical Software 48 | `10.18637/jss.v048.i02` |

## C-015: reporting

| Authors | Year | Title | Location | DOI |
|---|---|---|---|---|
| American Psychological Association | 2020 | Publication manual of the American Psychological Association (7th ed.) | book | `10.1037/0000165-000` |
| Cole | 2015 | Too many digits: the presentation of numerical data | Archives of Disease in Childhood 100, 608-609 | `10.1136/archdischild-2014-307149` |
| Lang, Altman | 2015 | Basic statistical reporting for articles published in Biomedical Journals: The "Statistical Analyses and Methods in the Published Literature" or the SAMPL Guidelines | International Journal of Nursing Studies 52, 5-9 | `10.1016/j.ijnurstu.2014.09.006` |
| Assel et al. | 2019 | Guidelines for Reporting of Statistics for Clinical Research in Urology | European Urology 75, 358-367 | `10.1016/j.eururo.2018.12.014` |

## Rejected candidates

Three DOIs guessed from memory did not match and were discarded: `10.3982/QE1675` (no record),
`10.1093/ectj/utaa015` (an unrelated erratum) and `10.1111/j.2517-6161.1976.tb01599.x` (a paper on
sequential binomial tests). Nothing may enter the catalogue with `verified: true` without a lookup.

Total: 325 verified records.
