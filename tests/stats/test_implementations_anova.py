"""Statistical tests of the Python twins in ``stats.methods_basics.anova``.

Anchors: statsmodels ``AnovaRM`` (repeated measures), statsmodels OLS
Type III with sum coding on balanced data (n-way factorial), statsmodels
OLS ``t_test`` (planned contrast), SciPy F tails, and independent NumPy
recomputations documented in ``docs/literature/anova.md``.
"""

from __future__ import annotations

import numpy as np
import pytest
from scipy import stats

from stats.methods_basics.anova import (
    contrast_coefficients,
    mixed_design,
    nway_factorial,
    planned_contrast,
    polynomial_trend,
    repeated_measures,
    welch_oneway,
)

WELCH_GROUPS = [[10, 12, 11, 13, 9], [20, 22, 19, 21, 30, 28], [5, 7, 6, 8, 4, 6, 9]]
CONTRAST_GROUPS = [
    [2, 4, 4, 4, 5, 5, 7, 9],
    [6, 8, 7, 7, 8, 9, 7, 8],
    [10, 12, 11, 11, 12, 13, 11, 12],
]


def close(actual, expected, rel=1e-9):
    return abs(actual - expected) <= rel * max(1.0, abs(expected))


def rm_matrix():
    rng = np.random.default_rng(7)
    subj = rng.normal(0, 1, (8, 1))
    noise = rng.normal(0, 0.5, (8, 3))
    return subj + np.array([0.0, 0.6, 1.2]) + noise


def mixed_blocks():
    rng = np.random.default_rng(7)
    subj = rng.normal(0, 1, (8, 1))
    noise = rng.normal(0, 0.5, (8, 3))
    _ = subj + np.array([0.0, 0.6, 1.2]) + noise  # consume the same stream as the probe
    blocks = []
    for g in range(2):
        base = rng.normal(g * 0.8, 1, (6, 1))
        blocks.append(base + np.array([0.0, 0.6, 1.2]) + g * np.array([0.0, 0.3, 0.6]) + rng.normal(0, 0.5, (6, 3)))
    return blocks


# ----------------------------------------------------------------------- Welch


def test_welch_hand_anchor():
    got = welch_oneway(WELCH_GROUPS)
    assert close(got["f"], 38.35087544281871)
    assert close(got["df1"], 2.0)
    assert close(got["df2"], 8.96083770813119)
    assert close(got["p"], 4.047683714093404e-05)
    assert close(got["p"], float(stats.f.sf(got["f"], got["df1"], got["df2"])))


def test_welch_guards_and_calibration():
    assert welch_oneway([[1, 2, 3]]) is None
    assert welch_oneway([[1, 1, 1], [1, 2, 3]]) is None
    assert welch_oneway([[1], [1, 2, 3]]) is None
    rng = np.random.default_rng(20261223)
    reps = 600
    rejected = 0
    for _ in range(reps):
        groups = [rng.standard_normal(8), 2 * rng.standard_normal(10), rng.standard_normal(6)]
        rejected += welch_oneway(groups)["p"] < 0.05
    rate = rejected / reps
    assert 0.02 < rate < 0.09, rate


# ---------------------------------------------------------- repeated measures


def test_repeated_measures_anova_rm_anchor():
    import pandas as pd
    from statsmodels.stats.anova import AnovaRM

    y = rm_matrix()
    got = repeated_measures(y)
    rows = [
        {"y": float(y[s, t]), "time": f"T{t}", "subj": f"S{s}"}
        for s in range(8)
        for t in range(3)
    ]
    table = AnovaRM(pd.DataFrame(rows), "y", "subj", within=["time"]).fit().anova_table
    assert close(got["f"], float(table.loc["time", "F Value"]))
    assert close(got["f"], 14.007853, 1e-6)
    assert close(got["p"], float(table.loc["time", "Pr > F"]))
    assert close(got["df_time"], float(table.loc["time", "Num DF"]))
    assert close(got["df_resid"], float(table.loc["time", "Den DF"]))
    assert close(got["ss_time"], 5.507046170257366)
    assert close(got["ss_resid"], 2.751979476997194)


def test_repeated_measures_guards():
    assert repeated_measures([[1.0, 2.0]]) is None
    assert repeated_measures([[1.0], [2.0]]) is None
    same = repeated_measures([[1.0, 1.0], [2.0, 2.0]])
    assert same["ss_time"] == 0.0 and same["ss_resid"] == 0.0


# ------------------------------------------------------------------ mixed design


def test_mixed_design_hand_decomposition():
    blocks = mixed_blocks()
    got = mixed_design(blocks)
    y = np.stack(blocks)
    grand = y.mean()
    # Independent partition check: the five sums of squares add to the total.
    total = float(((y - grand) ** 2).sum())
    parts = (
        got["ss_between"]
        + got["ss_subjects"]
        + got["ss_within"]
        + got["ss_interaction"]
        + got["ss_resid"]
    )
    assert close(parts, total, 1e-10)
    assert got["df_between"] == 1.0 and got["df_subjects"] == 10.0
    assert got["df_within"] == 2.0 and got["df_interaction"] == 2.0 and got["df_resid"] == 20.0
    # Within-effects equal an AnovaRM fit on the pooled data when the between
    # factor is ignored only for the time main effect numerator/denominator
    # structure is NOT assumed; instead check each F against its own ratio.
    assert close(got["f_within"], (got["ss_within"] / 2.0) / (got["ss_resid"] / 20.0))
    assert close(
        got["p_interaction"],
        float(stats.f.sf(got["f_interaction"], 2.0, 20.0)),
    )


def test_mixed_design_calibration():
    rng = np.random.default_rng(20261223)
    reps = 300
    hits = {"between": 0, "within": 0, "interaction": 0}
    for _ in range(reps):
        blocks = [
            rng.standard_normal((6, 1)) + rng.normal(0, 0.5, (6, 3)) for _ in range(2)
        ]
        got = mixed_design(blocks)
        hits["between"] += got["p_between"] < 0.05
        hits["within"] += got["p_within"] < 0.05
        hits["interaction"] += got["p_interaction"] < 0.05
    for name, count in hits.items():
        rate = count / reps
        assert 0.015 < rate < 0.10, (name, rate)


def test_mixed_design_guards():
    assert mixed_design([np.ones((2, 2))]) is None
    assert mixed_design([np.ones((3, 2)), np.ones((2, 2))]) is None  # unbalanced subjects
    assert mixed_design([np.ones((1, 3)), np.ones((1, 3))]) is None  # one subject per group


# -------------------------------------------------------------------- n-way


def balanced_cells(seed=11):
    rng = np.random.default_rng(seed)
    cells = {}
    rows = []
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                vals = []
                for _ in range(4):
                    y = 10 + 2 * a + 3 * b - c + 1.5 * a * b + 0.5 * b * c + rng.normal(0, 0.7)
                    vals.append(float(y))
                    rows.append({"y": float(y), "Fa": a, "Fb": b, "Fc": c})
                cells[(a, b, c)] = vals
    return cells, rows


def test_nway_against_statsmodels_type3_sum_coding():
    import pandas as pd
    import statsmodels.api as sm
    from statsmodels.formula.api import ols

    cells, rows = balanced_cells()
    got = nway_factorial(cells)
    table = sm.stats.anova_lm(
        ols("y ~ C(Fa,Sum)*C(Fb,Sum)*C(Fc,Sum)", data=pd.DataFrame(rows)).fit(), typ=3
    )
    names = {
        (0,): "C(Fa, Sum)",
        (1,): "C(Fb, Sum)",
        (2,): "C(Fc, Sum)",
        (0, 1): "C(Fa, Sum):C(Fb, Sum)",
        (0, 2): "C(Fa, Sum):C(Fc, Sum)",
        (1, 2): "C(Fb, Sum):C(Fc, Sum)",
        (0, 1, 2): "C(Fa, Sum):C(Fb, Sum):C(Fc, Sum)",
    }
    for term in got["terms"]:
        row = table.loc[names[term["term"]]]
        assert close(term["ss"], float(row["sum_sq"]), 1e-9)
        assert close(term["f"], float(row["F"]), 1e-9)
        assert close(term["p"], float(row["PR(>F)"]), 1e-9)
    assert close(got["ss_error"], float(table.loc["Residual", "sum_sq"]), 1e-9)
    assert close(got["df_error"], float(table.loc["Residual", "df"]))


def test_nway_guards():
    cells, _ = balanced_cells()
    short = dict(cells)
    short[(0, 0, 0)] = short[(0, 0, 0)][:3]
    assert nway_factorial(short) is None  # unbalanced
    missing = dict(cells)
    del missing[(1, 1, 1)]
    assert nway_factorial(missing) is None  # empty cell
    assert nway_factorial({}) is None


# -------------------------------------------------------------- planned contrasts


def test_planned_contrast_hand_anchors():
    for coeffs, ss, f, p in [
        ((1, -1, 0), 25.0, 11.931818181818182, 0.0023750548707628027),
        ((1, 1, -2), 147.0, 70.1590909090909, 3.9122715002329245e-08),
        ((-1, 2, -1), 3.0, 1.4318181818181817, 0.24480298581504203),
    ]:
        got = planned_contrast(CONTRAST_GROUPS, coeffs)
        assert close(got["ss"], ss)
        assert close(got["f"], f)
        assert close(got["p"], p)
        assert close(got["t"] ** 2, f)


def test_planned_contrast_against_statsmodels_ols():
    import pandas as pd
    from statsmodels.formula.api import ols

    rows = [
        {"y": float(v), "g": f"G{i}"}
        for i, grp in enumerate(CONTRAST_GROUPS)
        for v in grp
    ]
    fit = ols("y ~ C(g)", data=pd.DataFrame(rows)).fit()
    # Cell means: G0 = b0, G1 = b0 + b1, G2 = b0 + b2. (1,-1,0) is -b1.
    result = fit.t_test(np.array([[0.0, -1.0, 0.0]]))
    t_ols = float(np.asarray(result.tvalue).squeeze())
    p_ols = float(np.asarray(result.pvalue).squeeze())
    got = planned_contrast(CONTRAST_GROUPS, (1, -1, 0))
    assert close(got["t"], t_ols)
    assert close(got["p"], p_ols)


def test_planned_contrast_kinds():
    for kind in ("helmert", "deviation", "simple", "difference", "repeated"):
        rows = contrast_coefficients(kind, 4)
        assert len(rows) == 3
        for _, coeffs in rows:
            assert abs(sum(coeffs)) < 1e-12
            got = planned_contrast(CONTRAST_GROUPS + [[1, 2, 3, 4]], coeffs)
            assert got is not None and got["ss"] >= 0.0
    # Helmert rows for k=4 are (1,-1,0,0), (1,1,-2,0), (1,1,1,-3).
    assert [c for _, c in contrast_coefficients("helmert", 4)] == [
        [1.0, -1.0, 0.0, 0.0],
        [1.0, 1.0, -2.0, 0.0],
        [1.0, 1.0, 1.0, -3.0],
    ]
    assert contrast_coefficients("custom", 3, custom=[2, -1, -1]) == [("custom", [2.0, -1.0, -1.0])]
    assert contrast_coefficients("custom", 3, custom=[1, 1]) == []


def test_planned_contrast_guards():
    assert planned_contrast(CONTRAST_GROUPS, (1, -1)) is None
    assert planned_contrast(CONTRAST_GROUPS, (1, 1, 1)) is None
    assert planned_contrast(CONTRAST_GROUPS, (0, 0, 0)) is None
    assert planned_contrast([[1, 2]], (1,)) is None


# ------------------------------------------------------------ polynomial trend


def test_polynomial_partition_and_anchors():
    rows = polynomial_trend(CONTRAST_GROUPS)
    assert [r["degree"] for r in rows] == [1, 2]
    assert close(sum(r["ss"] for r in rows), rows[0]["ssb"], 1e-10)
    assert close(rows[0]["ss"], 169.0)
    assert close(rows[1]["ss"], 3.0)
    single = polynomial_trend(CONTRAST_GROUPS, degree=2)
    assert len(single) == 1 and single[0]["degree"] == 2
    assert close(single[0]["ss"], 3.0)


def test_polynomial_against_direct_ss():
    # Independent check: each trend SS equals the contrast SS of its
    # orthogonal-polynomial coefficients computed by hand from the group data.
    groups = [[3, 5, 4, 6], [7, 8, 6, 9], [10, 11, 9, 12], [13, 15, 14, 16]]
    rows = polynomial_trend(groups)
    coeffs_linear = np.array([-3.0, -1.0, 1.0, 3.0]) / np.sqrt(20.0)
    manual = planned_contrast(groups, coeffs_linear)
    assert close(rows[0]["ss"], manual["ss"], 1e-10)
    assert close(rows[0]["f"], manual["f"], 1e-10)
    assert polynomial_trend([[1, 2, 3]]) is None
    assert polynomial_trend([[1], [2]]) is None
