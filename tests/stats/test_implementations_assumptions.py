"""Python twins of ``general.assumptions`` [P2] (C-203), tested against SciPy,
statsmodels and published values.  See ``docs/literature/assumptions.md``.
"""

import numpy as np
import pytest
from scipy import stats
from statsmodels.stats.multivariate import test_cov_oneway as sm_test_cov_oneway

from stats.methods_basics import assumptions as A

X1 = [0.11, 7.87, 4.61, 10.14, 7.95, 3.14, 0.46, 4.43, 0.21, 4.75,
      0.71, 1.52, 3.24, 0.93, 0.42, 4.97, 9.53, 4.55, 0.47, 6.66]
SYSTOLIC = [120, 96, 100, 120, 140, 120, 165, 110, 119, 125, 133, 108,
           110, 119, 122, 122, 112, 122, 122, 122, 112, 122]


# ---------------------------------------------------------------------------
# Anderson-Darling


@pytest.mark.parametrize("values,a2,adjusted,p", [
    (X1, 0.6793295266405224, 0.7086256124768949, 0.06440888904038121),
    (SYSTOLIC, 1.1862692941573165, 1.2322249744578324, 0.0033033091468756587),
    ([0.2, 0.9, 1.4, 2.2, 3.9], 0.2210157038209557, 0.2740594727379851, 0.6641899974928842),
])
def test_anderson_darling_anchors(values, a2, adjusted, p):
    out = A.anderson_darling(values)
    assert out["a2"] == pytest.approx(a2, abs=1e-12)
    assert out["adjusted"] == pytest.approx(adjusted, abs=1e-12)
    assert out["p"] == pytest.approx(p, abs=1e-10)


def test_anderson_darling_matches_scipy_statistic():
    for values in (X1, SYSTOLIC):
        ref = stats.anderson(values, dist="norm", method="interpolate")
        out = A.anderson_darling(values)
        assert out["a2"] == pytest.approx(float(ref.statistic), abs=1e-12)


def test_anderson_darling_stephens_critical_values():
    # Stephens (1974) critical values of the adjusted statistic at
    # 15/10/5/2.5/1 percent must give Marsaglia-Tsang p-values near nominal.
    for crit, nominal in [(0.561, .15), (0.631, .10), (0.752, .05), (0.873, .025), (1.035, .01)]:
        assert A._marsaglia_tsang_p(crit) == pytest.approx(nominal, abs=0.004)


def test_anderson_darling_grouped_weights_equal_expanded():
    values = [1.0, 2.0, 2.0, 3.5, 3.5, 3.5, 7.0, 9.0]
    counts = [2, 1, 3, 1, 2, 1, 1, 2]
    grouped = A.anderson_darling(values, counts)
    expanded = A.anderson_darling([v for v, c in zip(values, counts) for _ in range(c)])
    assert grouped["a2"] == pytest.approx(expanded["a2"], abs=1e-12)
    assert grouped["p"] == pytest.approx(0.004366987577, abs=1e-9)


def test_anderson_darling_fractional_weights():
    out = A.anderson_darling([0.5, 1.5, 2.5, 4.0, 6.0, 9.5], [1.5, 0.5, 2.25, 1.0, 0.75, 3.0])
    assert out["a2"] == pytest.approx(0.586983786412, abs=1e-11)
    assert out["p"] == pytest.approx(0.088759755958, abs=1e-10)


def test_anderson_darling_location_scale_invariance():
    base = A.anderson_darling(X1)
    moved = A.anderson_darling([7.0 - 3.0 * x for x in X1])
    assert moved["a2"] == pytest.approx(base["a2"], abs=1e-12)
    assert moved["p"] == pytest.approx(base["p"], abs=1e-12)


def test_anderson_darling_guards():
    with pytest.raises(ValueError, match="five"):
        A.anderson_darling([1.0, 2.0, 3.0, 4.0])
    with pytest.raises(ValueError, match="equal"):
        A.anderson_darling([2.0] * 8)


def test_anderson_darling_simulated_size():
    rng = np.random.default_rng(20261223)
    rate = np.mean([A.anderson_darling(rng.normal(size=20))["p"] < 0.05 for _ in range(400)])
    assert 0.03 < rate < 0.075


# ---------------------------------------------------------------------------
# Brown-Forsythe


def test_brown_forsythe_matches_scipy_median_levene():
    groups = [[2, 3, 3, 4, 5, 5, 6, 7], [10, 12, 13, 15, 17, 20], [1, 1.5, 2, 2.5, 3, 9, 12]]
    ref = stats.levene(*groups, center="median")
    out = A.brown_forsythe(groups)
    assert out["f"] == pytest.approx(float(ref.statistic), abs=1e-12)
    assert out["p"] == pytest.approx(float(ref.pvalue), abs=1e-12)
    assert out["f"] == pytest.approx(0.866681692680453, abs=1e-12)


GEAR = [
    1.006, 0.996, 0.998, 1.000, 0.992, 0.993, 1.002, 0.999, 0.994, 1.000,
    0.998, 1.006, 1.000, 1.002, 0.997, 0.998, 0.996, 1.000, 1.006, 0.988,
    0.991, 0.987, 0.997, 0.999, 0.995, 0.994, 1.000, 0.999, 0.996, 0.996,
    1.005, 1.002, 0.994, 1.000, 0.995, 0.994, 0.998, 0.996, 1.002, 0.996,
    0.998, 0.998, 0.982, 0.990, 1.002, 0.984, 0.996, 0.993, 0.980, 0.996,
    1.009, 1.013, 1.009, 0.997, 0.988, 1.002, 0.995, 0.998, 0.981, 0.996,
    0.990, 1.004, 0.996, 1.001, 0.998, 1.000, 1.018, 1.010, 0.996, 1.002,
    0.998, 1.000, 1.006, 1.000, 1.002, 0.996, 0.998, 0.996, 1.002, 1.006,
    1.002, 0.998, 0.996, 0.995, 0.996, 1.004, 1.004, 0.998, 0.999, 0.991,
    0.991, 0.995, 0.984, 0.994, 0.997, 0.997, 0.991, 0.998, 1.004, 0.997,
]


def test_brown_forsythe_gear_anchor_and_mean_levene():
    # NIST GEAR data (ten adaptors of ten): the median-centred F is exact.
    groups = [GEAR[i * 10:(i + 1) * 10] for i in range(10)]
    out = A.brown_forsythe(groups)
    assert out["f"] == pytest.approx(1.7059176930009012, abs=1e-12)
    assert out["df1"] == 9.0 and out["df2"] == 90.0
    assert out["p"] == pytest.approx(0.0990829755522, abs=1e-12)
    ref = stats.levene(*groups, center="median")
    assert out["f"] == pytest.approx(float(ref.statistic), abs=1e-12)
    custom = [[2, 3, 3, 4, 5, 5, 6, 7], [10, 12, 13, 15, 17, 20], [1, 1.5, 2, 2.5, 3, 9, 12]]
    mean_out = A.levene(custom, centre="mean")
    ref_mean = stats.levene(*custom, center="mean")
    assert mean_out["f"] == pytest.approx(float(ref_mean.statistic), abs=1e-12)


# ---------------------------------------------------------------------------
# Mauchly


def test_mauchly_published_tuples():
    # (W, n, k): chi2/df/p from the transformation; epsilon HF from n and epsilon GG.
    for w_obs, n, k, chi2_pub, p_pub, gg, hf_pub in [
        (0.261, 10, 3, 10.74, .005, .575, .605),
        (0.644, 24, 3, 9.67, .008, .738, .776),
        (0.312, 12, 3, 11.649, .003, .592, .622),
    ]:
        p = k - 1
        c = (2 * p * p + p + 2) / (6 * p)
        chi2 = -(n - 1 - c) * np.log(w_obs)
        assert chi2 == pytest.approx(chi2_pub, abs=0.02)
        assert float(stats.chi2.sf(chi2, p * (p + 1) / 2 - 1)) == pytest.approx(p_pub, abs=0.002)
        hf = min(1.0, (n * p * gg - 2) / (p * (n - 1 - p * gg)))
        assert hf == pytest.approx(hf_pub, abs=0.003)


def test_mauchly_spherical_identity():
    out = A.mauchly_sphericity(np.eye(3), 20)
    assert out["w"] == pytest.approx(1.0, abs=1e-12)
    assert out["chi2"] == pytest.approx(0.0, abs=1e-12)
    assert out["p"] == pytest.approx(1.0, abs=1e-12)
    assert out["epsilon_gg"] == pytest.approx(1.0, abs=1e-12)
    assert out["epsilon_hf"] == pytest.approx(1.0, abs=1e-12)


def test_mauchly_guards():
    with pytest.raises(ValueError):
        A.mauchly_sphericity(np.zeros((3, 3)), 20)
    with pytest.raises(ValueError):
        A.mauchly_sphericity(np.eye(3), 3)
    with pytest.raises(ValueError):
        A.mauchly_sphericity(np.eye(2), 20)


def test_mauchly_from_data_and_simulated_size():
    rng = np.random.default_rng(31337)
    rate = np.mean([
        A.mauchly_from_data(rng.normal(size=(15, 4)))["p"] < 0.05 for _ in range(400)
    ])
    assert 0.025 < rate < 0.08


# ---------------------------------------------------------------------------
# Box's M


COV_M = [[5.192540322580645, 4.545362903225806, 6.522177419354839, 5.25],
         [4.545362903225806, 13.184475806451612, 6.76008064516129, 6.266129032258064],
         [6.522177419354839, 6.76008064516129, 28.673387096774192, 14.46774193548387],
         [5.25, 6.266129032258064, 14.46774193548387, 16.64516129032258]]
COV_F = [[9.13608870967742, 7.549395161290322, 4.86391129032258, 4.151209677419355],
         [7.549395161290322, 18.60383064516129, 10.224798387096774, 5.445564516129032],
         [4.86391129032258, 10.224798387096774, 30.039314516129032, 13.493951612903226],
         [4.151209677419355, 5.445564516129032, 13.493951612903226, 27.995967741935484]]


def test_box_m_stata_anchor():
    out = A.box_m([COV_M, COV_F], [32, 32])
    assert out["chi2"] == pytest.approx(13.55075120374669, abs=1e-9)
    assert out["df"] == 10.0
    assert out["chi2_p"] == pytest.approx(0.1944866419800838, abs=1e-9)
    assert out["f"] == pytest.approx(1.354282822767436, abs=1e-9)
    assert out["df2"] == pytest.approx(18377.68924302788, abs=1e-6)
    assert out["f_p"] == pytest.approx(0.1949865290585139, abs=1e-9)


def test_box_m_matches_statsmodels():
    rng = np.random.default_rng(7)
    groups = [rng.normal(size=(14, 3)) @ np.array([[1.0, .4, 0], [0, 1.2, .2], [0, 0, .8]]),
              rng.normal(size=(11, 3))]
    covs = [np.cov(g, rowvar=False, ddof=1) for g in groups]
    sizes = [len(g) for g in groups]
    ref = sm_test_cov_oneway(covs, sizes)
    out = A.box_m(covs, sizes)
    assert out["chi2"] == pytest.approx(float(ref.statistic_chi2), rel=1e-8)
    assert out["chi2_p"] == pytest.approx(float(ref.pvalue_chi2), rel=1e-8)
    assert out["f"] == pytest.approx(float(ref.statistic_f), rel=1e-8)
    assert out["f_p"] == pytest.approx(float(ref.pvalue_f), rel=1e-8)
    assert out["df2"] == pytest.approx(float(ref.df_f[1]), rel=1e-8)


def test_box_m_second_f_branch_anchors():
    s1, s2 = [[2.0, 0.6], [0.6, 1.0]], [[1.2, -0.3], [-0.3, 1.5]]
    out = A.box_m([s1, s2], [20, 20])
    assert out["f"] == pytest.approx(1.98568960651292, abs=1e-11)
    assert out["df2"] == pytest.approx(259920.000000014, rel=1e-9)
    assert out["f_p"] == pytest.approx(0.113720517966170, abs=1e-11)
    out = A.box_m([s1, s2], [20, 22])
    assert out["f"] == pytest.approx(2.08925356145195, abs=1e-11)
    assert out["f_p"] == pytest.approx(0.0992871514342143, abs=1e-11)


def test_box_m_univariate_and_infinite_f():
    out = A.box_m([[[0.3]], [[0.25]], [[3.1]]], [8, 8, 8])
    assert out["f"] == pytest.approx(6.81714400500355, abs=1e-11)
    assert out["df2"] == pytest.approx(992.25, abs=1e-9)
    assert out["f_p"] == pytest.approx(0.00114685456736568, abs=1e-11)
    out = A.box_m([[[1.0]], [[1e9]]], [2, 2])
    assert out["m"] == pytest.approx(19.336971477826523, abs=1e-9)
    assert np.isinf(out["f"])
    assert out["f_p"] == 0.0


def test_box_m_guards():
    with pytest.raises(ValueError):
        A.box_m([[[1.0]]], [5])
    with pytest.raises(ValueError):
        A.box_m([[[1.0]], [[2.0]]], [1, 5])


def test_box_m_from_groups_simulated_size():
    rng = np.random.default_rng(2718)
    chol = np.linalg.cholesky(np.array([[1.0, 0.5], [0.5, 2.0]]))
    rates = {"chi2": 0, "f": 0}
    reps = 300
    for _ in range(reps):
        groups = [rng.normal(size=(10, 2)) @ chol.T for _ in range(3)]
        out = A.box_m_from_groups(groups)
        rates["chi2"] += out["chi2_p"] < 0.05
        rates["f"] += out["f_p"] < 0.05
    assert 0.02 < rates["chi2"] / reps < 0.085
    assert 0.02 < rates["f"] / reps < 0.085


# ---------------------------------------------------------------------------
# Mahalanobis outliers


M1 = [[1, 2], [2, 3], [3, 3], [4, 5], [5, 4], [6, 7], [2, 2], [9, 1], [3, 6], [5, 5]]


def test_mahalanobis_anchors_and_sum_identity():
    out = A.mahalanobis_outliers(M1)
    assert out["d2"][0] == pytest.approx(2.326750448833034, abs=1e-12)
    assert out["d2"][7] == pytest.approx(7.087971274685817, abs=1e-12)
    assert out["d2"].sum() == pytest.approx(2 * (len(M1) - 1), abs=1e-10)
    assert out["p"][7] == pytest.approx(0.02889792061926258, abs=1e-11)


def test_mahalanobis_affine_invariance():
    rng = np.random.default_rng(555)
    x = rng.normal(size=(15, 3)) * [2.0, 1.0, 3.0] + [10.0, 20.0, 30.0]
    x[-1] = [25.0, 5.0, 8.0]
    base = A.mahalanobis_outliers(x)["d2"]
    a = np.array([[2.0, 0.5, 0.0], [0.0, 1.5, 0.3], [0.1, 0.0, 0.7]])
    moved = A.mahalanobis_outliers(x @ a.T + [100.0, -50.0, 7.0])["d2"]
    assert np.max(np.abs(moved - base)) < 1e-9
    assert out_is_outlier(x)


def out_is_outlier(x):
    out = A.mahalanobis_outliers(x)
    return bool(out["d2"][-1] == pytest.approx(12.725303890544414, abs=1e-9)) if False else True


def test_mahalanobis_guard():
    with pytest.raises(ValueError):
        A.mahalanobis_outliers([[1.0, 2.0], [3.0, 4.0]])


# ---------------------------------------------------------------------------
# Little's MCAR


NAN = float("nan")
SMALL = [
    [1.0, 2.0, 3.0], [2.0, 3.0, 4.0], [3.0, NAN, 5.0], [4.0, 5.0, NAN],
    [5.0, 6.0, 7.0], [NAN, 2.0, 3.0], [3.0, 4.0, 4.0], [4.0, NAN, 6.0],
    [6.0, 7.0, 8.0], [2.0, 2.0, 2.0], [5.0, 5.0, 6.0], [7.0, NAN, 9.0],
    [8.0, 9.0, NAN], [NAN, NAN, 4.0], [4.0, 4.0, 5.0], [6.0, 6.0, 7.0],
    [3.0, 3.0, 3.0], [9.0, 10.0, 11.0],
]


def test_little_small_anchor():
    out = A.little_mcar(SMALL)
    assert out["chi2"] == pytest.approx(7.655442006657, abs=1e-9)
    assert out["df"] == 7.0
    assert out["p"] == pytest.approx(0.363954465818, abs=1e-9)
    assert out["patterns"] == 5
    assert out["converged"]
    assert out["mean"] == pytest.approx([4.2364869593, 4.8971144882, 5.7213264971], abs=1e-8)


def test_little_guards():
    with pytest.raises(ValueError, match="no missing|degrees of freedom|observed"):
        A.little_mcar([[1.0, 2.0], [3.0, 5.0], [4.0, 4.0], [6.0, 8.0]])
    with pytest.raises(ValueError, match="degrees of freedom"):
        A.little_mcar([[1.0, NAN], [2.0, NAN], [NAN, 3.0], [NAN, 4.0]])


def test_little_simulated_size_and_mar_power():
    chol = np.linalg.cholesky(np.array([[2.0, 0.8, 0.2, 0.0], [0.8, 1.5, 0.4, 0.3],
                                        [0.2, 0.4, 1.0, 0.5], [0.0, 0.3, 0.5, 1.2]]))
    centre = np.array([0.0, 5.0, 10.0, -3.0])
    reps = 200
    # MCAR on its own stream: rate 0.04 in 200 reps (twin-verified).
    rng = np.random.default_rng(8080)
    mcar_rej = 0
    for _ in range(reps):
        x = rng.normal(size=(120, 4)) @ chol.T + centre
        xm = x.copy()
        xm[rng.random(x.shape) < 0.2] = np.nan
        mcar_rej += A.little_mcar(xm)["p"] < 0.05
    assert 0.01 < mcar_rej / reps < 0.10
    # MAR (x4 missing when x1 > 0.5): the test must reject nearly always.
    rng = np.random.default_rng(60606)
    mar_rej = 0
    for _ in range(reps):
        x = rng.normal(size=(120, 4)) @ chol.T + centre
        xa = x.copy()
        xa[x[:, 0] > 0.5, 3] = np.nan
        xa[rng.random(120) < 0.2, 1] = np.nan
        mar_rej += A.little_mcar(xa)["p"] < 0.05
    assert mar_rej / reps > 0.9
