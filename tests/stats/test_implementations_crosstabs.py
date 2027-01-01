"""Python twins of ``general.crosstabs`` [P2] (C-202), tested against statsmodels.

See ``docs/literature/crosstabs.md`` (published anchors and formula choices).
"""

import numpy as np
import pytest
from statsmodels.stats.contingency_tables import StratifiedTable, cochrans_q, mcnemar
from statsmodels.stats.inter_rater import cohens_kappa as sm_kappa

from stats.methods_basics import crosstabs as C


# ---------------------------------------------------------------------------
# McNemar


def test_mcnemar_matches_statsmodels():
    table = [[11, 19], [13, 57]]
    out = C.mcnemar(table)
    ref = mcnemar(table, exact=False, correction=False)
    assert out["chi2_uncorrected"] == pytest.approx(float(ref.statistic), abs=1e-12)
    assert out["p_uncorrected"] == pytest.approx(float(ref.pvalue), abs=1e-12)
    ref_c = mcnemar(table, exact=False, correction=True)
    assert out["chi2_corrected"] == pytest.approx(float(ref_c.statistic), abs=1e-12)
    ref_e = mcnemar(table, exact=True)
    assert out["exact_p"] == pytest.approx(float(ref_e.pvalue), abs=1e-12)
    assert out["odds_ratio"] == pytest.approx(19 / 13, abs=1e-12)


def test_mcnemar_woolf_interval_and_no_discordant():
    out = C.mcnemar([[11, 19], [13, 57]])
    lo, hi = out["or_ci"]
    half = 1.959963984540054 * np.sqrt(1 / 19 + 1 / 13)
    assert lo == pytest.approx(float(np.exp(np.log(19 / 13) - half)), abs=1e-12)
    assert hi == pytest.approx(float(np.exp(np.log(19 / 13) + half)), abs=1e-12)
    empty = C.mcnemar([[5, 0], [0, 3]])
    assert empty["exact_p"] == 1.0
    assert np.isnan(empty["chi2_corrected"])


# ---------------------------------------------------------------------------
# Cochran's Q


def test_cochrans_q_matches_statsmodels_and_mcnemar_k2():
    x = [[1, 0, 1], [0, 0, 1], [1, 1, 1], [0, 1, 0], [1, 1, 0], [1, 0, 0]]
    ref = cochrans_q(x)
    out = C.cochrans_q(x)
    assert out["q"] == pytest.approx(float(ref.statistic), abs=1e-12)
    assert out["p"] == pytest.approx(float(ref.pvalue), abs=1e-12)
    assert out["df"] == float(ref.df)
    # k = 2 reduces to McNemar's uncorrected statistic.
    paired = [[1, 1], [1, 0], [0, 1], [0, 0], [1, 0], [0, 1]]
    q2 = C.cochrans_q(paired)
    mc = C.mcnemar([[2, 2], [2, 1]])
    assert q2["q"] == pytest.approx(mc["chi2_uncorrected"], abs=1e-12)


def test_cochrans_q_weighted_is_replicated():
    x = [[1, 0, 1], [0, 1, 0], [1, 1, 0]]
    weighted = C.cochrans_q(x, weights=[2.0, 1.0, 3.0])
    replicated = C.cochrans_q(x + [x[0], x[2], x[2]])
    assert weighted["q"] == pytest.approx(replicated["q"], abs=1e-12)


# ---------------------------------------------------------------------------
# Mantel-Haenszel


TABS = [np.array([[10, 3], [5, 12]]), np.array([[8, 4], [6, 9]]), np.array([[7, 2], [3, 5]])]


def test_mantel_haenszel_matches_statsmodels():
    ref = StratifiedTable(TABS)
    out = C.mantel_haenszel(TABS)
    assert out["odds_ratio"] == pytest.approx(float(ref.oddsratio_pooled), abs=1e-12)
    cmh = ref.test_null_odds()
    assert out["cmh"] == pytest.approx(float(cmh.statistic), abs=1e-10)
    assert out["cmh_p"] == pytest.approx(float(cmh.pvalue), abs=1e-10)
    lo, hi = ref.oddsratio_pooled_confint()
    assert out["or_ci"][0] == pytest.approx(float(lo), rel=1e-9)
    assert out["or_ci"][1] == pytest.approx(float(hi), rel=1e-9)


def test_mantel_haenszel_simulated_size():
    rng = np.random.default_rng(4242)
    rej = 0
    reps = 300
    for _ in range(reps):
        tabs = []
        for _ in range(4):
            a = rng.binomial(30, 0.4)
            b = 30 - a
            c = rng.binomial(30, 0.4)
            d = 30 - c
            tabs.append(np.array([[a, b], [c, d]]))
        rej += C.mantel_haenszel(tabs)["cmh_p"] < 0.05
    assert 0.015 < rej / reps < 0.09


# ---------------------------------------------------------------------------
# Cohen's kappa


def test_cohens_kappa_matches_statsmodels():
    table = [[20, 5, 3], [4, 18, 6], [2, 7, 15]]
    ref = sm_kappa(table)
    out = C.cohens_kappa(table)
    assert out["kappa"] == pytest.approx(float(ref.kappa), abs=1e-12)
    assert out["var"] == pytest.approx(float(ref.var_kappa), abs=1e-12)
    assert out["var0"] == pytest.approx(float(ref.var_kappa0), abs=1e-12)
    assert out["z"] == pytest.approx(float(ref.z_value), abs=1e-10)
    assert out["se"] == pytest.approx(float(ref.std_kappa), abs=1e-12)
    lo, hi = out["ci"]
    assert lo == pytest.approx(float(ref.kappa_low), abs=1e-12)
    assert hi == pytest.approx(float(ref.kappa_upp), abs=1e-12)


def test_cohens_kappa_extremes():
    perfect = C.cohens_kappa([[10, 0], [0, 8]])
    assert perfect["kappa"] == pytest.approx(1.0)
    with pytest.raises(ValueError, match="undefined"):
        C.cohens_kappa([[5, 0], [0, 0]])
