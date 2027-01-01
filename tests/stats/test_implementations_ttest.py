"""Statistical tests of the Python twins in ``stats.methods_basics.ttest``.

Anchors: R ``prop.test``/``binom.test`` values reproduced in the tests of
statsmodels 0.15 (main), statsmodels ``ttost_ind``/``proportions_ztest``/
``confint_proportions_2indep``, and SciPy values computed live.
"""

from __future__ import annotations

import numpy as np
import pytest
from scipy import stats

from stats.methods_basics.ttest import (
    exact_binomial,
    hotelling_t2,
    one_proportion_z,
    tost,
    two_proportions_z,
    variance_ratio_f,
)

SLEEP1 = [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0]
SLEEP2 = [1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4]
PLAIN = [20.0, 23.0, 21.0, 25.0, 18.0, 17.0, 18.0, 24.0, 20.0, 24.0, 23.0, 19.0]
TREATED = [24.0, 25.0, 21.0, 22.0, 23.0, 18.0, 17.0, 28.0, 24.0, 27.0, 21.0, 23.0]
HOTEL = [
    [3.0, 5.0, 2.0],
    [4.0, 6.0, 3.0],
    [5.0, 6.0, 2.0],
    [4.0, 7.0, 4.0],
    [6.0, 8.0, 3.0],
    [5.0, 7.0, 5.0],
    [7.0, 9.0, 4.0],
    [6.0, 8.0, 6.0],
    [5.0, 6.0, 3.0],
    [4.0, 5.0, 2.0],
]


def close(actual, expected, rel=1e-9):
    return abs(actual - expected) <= rel * max(1.0, abs(expected))


# ---------------------------------------------------------------- equivalence


def test_tost_against_statsmodels():
    from statsmodels.stats.weightstats import ttost_ind

    for equal_var, usevar in [(False, "unequal"), (True, "pooled")]:
        got = tost(SLEEP2, SLEEP1, -0.5, 0.5, equal_var=equal_var)
        p_tost, (t1, p1, df1), (t2, p2, df2) = ttost_ind(
            SLEEP2, SLEEP1, -0.5, 0.5, usevar=usevar
        )
        assert close(got["p_tost"], float(p_tost))
        assert close(got["t_low"], float(t1)) and close(got["p_low"], float(p1))
        assert close(got["t_upp"], float(t2)) and close(got["p_upp"], float(p2))
        assert close(got["df"], float(df1)) and close(got["df"], float(df2))
        assert got["p_tost"] == max(got["p_low"], got["p_upp"])
    narrow = tost(SLEEP2, SLEEP1, -0.5, 0.5)
    wide = tost(SLEEP2, SLEEP1, -3.0, 3.0)
    assert close(narrow["p_tost"], 0.8901099612514477)
    assert close(wide["p_tost"], 0.05597891453224451)
    assert close(wide["t_low"], 5.394003595626447)
    assert close(wide["t_upp"], -1.6723766606527417)


def test_tost_guards_and_boundary_size():
    assert tost(SLEEP2, SLEEP1, 0.5, -0.5) is None
    assert tost([1.0, 1.0, 1.0], [2.0, 2.0, 2.0], -1.0, 1.0) is None
    assert tost([1.0], SLEEP1, -1.0, 1.0) is None
    rng = np.random.default_rng(20261223)
    reps = 800
    rejected = 0
    for _ in range(reps):
        a = rng.standard_normal(15)
        b = rng.standard_normal(15) + 0.8  # true diff at the lower bound
        got = tost(a, b, -0.8, 0.8)
        rejected += got["p_tost"] < 0.05
    rate = rejected / reps
    assert 0.02 < rate < 0.085, rate


# ----------------------------------------------------------------- proportions


def test_one_proportion_z_r_anchor():
    got = one_proportion_z(73, 86, 0.9)
    # R prop.test(smokers2[1], patients[1], p = 0.9, correct = FALSE):
    # X-squared = 2.501291989664086, p-value = 0.113752943640092,
    # CI (Wilson) [0.758364348004061, 0.9094787701686766].
    assert close(got["phat"], 0.848837209302326)
    assert got["z"] < 0.0 and close(got["z"] ** 2, 2.501291989664086, 1e-12)
    assert close(got["p"], 0.113752943640092)
    assert close(got["ci_low"], 0.758364348004061)
    assert close(got["ci_high"], 0.9094787701686766)
    less = one_proportion_z(73, 86, 0.9, alternative="less")
    greater = one_proportion_z(73, 86, 0.9, alternative="greater")
    assert close(less["p"], float(stats.norm.cdf(got["z"])))
    assert close(greater["p"], float(stats.norm.sf(got["z"])))
    flipped = one_proportion_z(84, 86, 0.9, alternative="greater")
    assert flipped["z"] > 0.0


def test_one_proportion_z_guards():
    assert one_proportion_z(5, 10, 0.0) is None
    assert one_proportion_z(5, 10, 1.0) is None
    assert one_proportion_z(11, 10, 0.5) is None
    assert one_proportion_z(0, 0, 0.5) is None


def test_two_proportions_z_anchors():
    from statsmodels.stats.proportion import (
        confint_proportions_2indep,
        proportions_ztest,
    )

    got = two_proportions_z(5, 83, 12, 99)
    stat, pval = proportions_ztest([5, 12], [83, 99], value=None)
    assert close(got["z"], float(stat))
    assert close(got["z"], -1.4078304151258787)
    assert close(got["p"], 0.15918129181156992)
    assert close(got["p"], float(pval))
    lo, hi = confint_proportions_2indep(5, 83, 12, 99, method="wald")
    assert close(got["ci_low"], float(lo)) and close(got["ci_high"], float(hi))
    assert close(got["ci_low"], -0.14315020978794332)
    assert close(got["ci_high"], 0.021207895074544264)


def test_two_proportions_z_guards():
    assert two_proportions_z(0, 10, 0, 10) is None  # pooled proportion 0
    assert two_proportions_z(10, 10, 10, 10) is None  # pooled proportion 1
    assert two_proportions_z(-1, 10, 0, 10) is None
    assert two_proportions_z(0, 0, 0, 10) is None


# -------------------------------------------------------------- exact binomial


@pytest.mark.parametrize(
    "alternative,p_value,ci",
    [
        ("less", 0.982022657605858, (0.0, 0.2659460862574313)),
        ("greater", 0.02654424571169085, (0.1735252778065201, 1.0)),
        ("two-sided", 0.0437479701823997, (0.1660633298083073, 0.2752683640289254)),
    ],
)
def test_exact_binomial_r_anchors(alternative, p_value, ci):
    # R binom.test(51, 235, 1/6) for the three alternatives.
    got = exact_binomial(51, 235, 1.0 / 6.0, alternative=alternative)
    assert close(got["p"], p_value)
    assert close(got["ci_low"], ci[0]) and close(got["ci_high"], ci[1])
    live = stats.binomtest(51, 235, 1.0 / 6.0, alternative=alternative)
    assert close(got["p"], float(live.pvalue))
    scipy_ci = live.proportion_ci(confidence_level=0.95, method="exact")
    assert close(got["ci_low"], scipy_ci.low) and close(got["ci_high"], scipy_ci.high)


def test_exact_binomial_grid_against_scipy():
    for count, n, pi0 in [(0, 10, 0.5), (10, 10, 0.5), (3, 12, 0.25), (17, 20, 0.8), (7, 7, 0.3)]:
        for alternative in ("two-sided", "less", "greater"):
            got = exact_binomial(count, n, pi0, alternative=alternative)
            live = stats.binomtest(count, n, pi0, alternative=alternative)
            assert close(got["p"], float(live.pvalue), 1e-12), (count, n, pi0, alternative)
            scipy_ci = live.proportion_ci(confidence_level=0.95, method="exact")
            assert close(got["ci_low"], scipy_ci.low, 1e-12)
            assert close(got["ci_high"], scipy_ci.high, 1e-12)


def test_exact_binomial_guards():
    assert exact_binomial(5, 10, 0.0) is None
    assert exact_binomial(5, 10, 1.0) is None
    assert exact_binomial(5.5, 10, 0.5) is None
    assert exact_binomial(11, 10, 0.5) is None


# -------------------------------------------------------------- variance ratio


def test_variance_ratio_f_fuel():
    v_treated = float(np.var(TREATED, ddof=1))
    v_plain = float(np.var(PLAIN, ddof=1))
    assert close(v_treated, 10.568181818181818)
    assert close(v_plain, 7.454545454545454)
    got = variance_ratio_f(v_treated, 12, v_plain, 12)
    assert close(got["ratio"], 1.4176829268292683)
    assert close(got["f"], 1.4176829268292683)
    assert close(got["p"], 0.5724753821114466)
    assert close(got["ci_low"], 0.4081190989720682)
    assert close(got["ci_high"], 4.924603837667384)
    law = stats.f(11, 11)
    less = variance_ratio_f(v_treated, 12, v_plain, 12, alternative="less")
    greater = variance_ratio_f(v_treated, 12, v_plain, 12, alternative="greater")
    assert close(less["p"], float(law.cdf(got["f"])))
    assert close(greater["p"], float(law.sf(got["f"])))
    shifted = variance_ratio_f(v_treated, 12, v_plain, 12, ratio0=2.0)
    assert close(shifted["f"], got["ratio"] / 2.0)
    assert close(shifted["p"], float(min(1.0, 2 * min(law.cdf(shifted["f"]), law.sf(shifted["f"])))))
    assert (shifted["ci_low"], shifted["ci_high"]) == (got["ci_low"], got["ci_high"])


def test_variance_ratio_f_guards():
    assert variance_ratio_f(0.0, 12, 1.0, 12) is None
    assert variance_ratio_f(1.0, 1, 1.0, 12) is None
    assert variance_ratio_f(1.0, 12, 1.0, 12, ratio0=0.0) is None
    assert variance_ratio_f(1.0, 12, 1.0, 12, ratio0=-1.0) is None


# ------------------------------------------------------------------ Hotelling


def test_hotelling_t2_anchors():
    got = hotelling_t2(HOTEL, 0.0)
    assert close(got["t2"], 279.6240786240788)
    assert close(got["f"], 72.49513149513153)
    assert close(got["p"], 1.2313279780010127e-05)
    assert got["df1"] == 3.0 and got["df2"] == 7.0
    # Scalar mu0 = 5 with an independent explicit-inverse computation.
    x = np.array(HOTEL, dtype=float)
    d = x.mean(axis=0) - 5.0
    expected_t2 = float(len(x) * d @ np.linalg.inv(np.cov(x, rowvar=False)) @ d)
    got5 = hotelling_t2(HOTEL, 5.0)
    assert close(got5["t2"], expected_t2)
    vector = hotelling_t2(HOTEL, [5.0, 6.5, 3.5])
    assert close(vector["t2"], 3.837837837837837)
    assert close(vector["p"], 0.44900761251480026)


def test_hotelling_t2_guards_and_calibration():
    assert hotelling_t2(HOTEL[:3], 0.0) is None  # n == p
    collinear = [[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [3.0, 6.0, 9.0], [4.0, 8.0, 12.0], [5.0, 10.0, 15.0]]
    assert hotelling_t2(collinear, 0.0) is None
    rng = np.random.default_rng(20261223)
    reps = 600
    rejected = 0
    for _ in range(reps):
        y = rng.standard_normal((20, 3))
        got = hotelling_t2(y, 0.0)
        rejected += got["p"] < 0.05
    rate = rejected / reps
    assert 0.02 < rate < 0.09, rate
