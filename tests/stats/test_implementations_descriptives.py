"""Python exposure of ``general.descriptives`` [P2] cores (C-201) and the
methods registry (C-203 `methods_registry` / `descriptives_exposure` tasks).
"""

import numpy as np
import pytest
from scipy import stats
from scipy.stats import gaussian_kde
from scipy.stats.mstats import winsorize

from stats.methods_basics import descriptives as D
from stats.methods_basics import registry

SAMPLE = [3.1, 1.2, 4.5, 2.2, 5.9, 3.3, 2.8, 6.1, 2.5, 4.0, 3.7, 1.9, 12.0]


def test_percentile_rules_against_numpy():
    x = np.arange(1.0, 21.0)
    assert D.percentile(x, 25, "type_6") == pytest.approx(float(np.quantile(x, .25, method="weibull")))
    assert D.percentile(x, 25, "type_7") == pytest.approx(float(np.quantile(x, .25, method="linear")))
    assert D.percentile(x, 50, "type_8") == pytest.approx(float(np.quantile(x, .5, method="median_unbiased")))
    # Type 2 (averaged inverted CDF) is the median rule of the engine.
    assert D.percentile(x, 50, "type_2") == pytest.approx(float(np.quantile(x, .5, method="averaged_inverted_cdf")))


def test_robust_location_against_scipy():
    out = D.robust_location(SAMPLE)
    assert out["median"] == pytest.approx(float(np.median(SAMPLE)))
    assert out["mad"] == pytest.approx(float(np.median(np.abs(np.array(SAMPLE) - np.median(SAMPLE)))))
    # Winsorised/trimmed means match scipy on a length-20 sample where the
    # 20% cut is a whole number of cases at each end.
    x20 = np.arange(1.0, 21.0)
    out20 = D.robust_location(x20, trim_percent=20.0)
    assert out20["winsorised_mean"] == pytest.approx(float(winsorize(x20, limits=(0.2, 0.2)).mean()), abs=1e-12)
    assert out20["trimmed_mean"] == pytest.approx(float(stats.trim_mean(x20, 0.2)), abs=1e-12)
    # Hodges-Lehmann: median of Walsh averages, computed independently here.
    walsh = [(a + b) / 2 for i, a in enumerate(SAMPLE) for b in SAMPLE[i:]]
    assert out["hodges_lehmann"] == pytest.approx(float(np.median(walsh)))
    assert abs(out["huber"] - out["median"]) < 2.0


def test_outlier_screening_against_numpy_type8():
    x = np.array(SAMPLE)
    out = D.outlier_screening(x)
    assert out["q1"] == pytest.approx(float(np.quantile(x, .25, method="median_unbiased")))
    assert out["q3"] == pytest.approx(float(np.quantile(x, .75, method="median_unbiased")))
    assert out["upper"] == pytest.approx(out["q3"] + 1.5 * out["iqr"])
    assert any(o["value"] == 12.0 for o in out["outliers"])


def test_kernel_density_scott_matches_scipy():
    x = np.array(SAMPLE)
    ref = gaussian_kde(x, bw_method="scott")
    out = D.kernel_density(x, bandwidth="scott")
    sd = x.std(ddof=1)
    assert out["bandwidth"] == pytest.approx(float(ref.factor * sd), rel=1e-12)
    # Densities at the same bandwidth agree wherever scipy evaluates them.
    probe = np.linspace(1.5, 11.0, 20)
    assert ref.evaluate(probe) == pytest.approx(
        np.interp(probe, out["grid"], out["density"]), abs=1e-3
    )
    silver = D.kernel_density(x, bandwidth="silverman")
    assert 0.0 < silver["bandwidth"] < out["bandwidth"] * 1.5
    # The grid spans only the data range (as in the Rust chart), so the mass
    # inside it is below 1 but most of it.
    inside = float(np.trapezoid(silver["density"], silver["grid"]))
    assert 0.8 < inside < 1.0


def test_weighted_statistics_formulas():
    values = [2.0, 4.0, 9.0, 3.0]
    weights = [1.0, 2.0, 1.0, 0.5]
    out = D.weighted_statistics(values, weights)
    w = np.array(weights)
    x = np.array(values)
    mean = float((w * x).sum() / w.sum())
    assert out["mean"] == pytest.approx(mean)
    s = float((w * (x - mean) ** 2).sum())
    assert out["var_frequency"] == pytest.approx(s / (w.sum() - 1.0))
    assert out["var_reliability"] == pytest.approx(s / (w.sum() - (w * w).sum() / w.sum()))
    assert out["effective_n"] == pytest.approx(w.sum() ** 2 / (w * w).sum())
    plain = D.weighted_statistics(values)
    assert plain["var_frequency"] == pytest.approx(float(np.var(values, ddof=1)))
    assert plain["var_reliability"] == pytest.approx(float(np.var(values, ddof=1)))


def test_registry_covers_contracted_ids():
    ids = set(registry.METHODS)
    expected = {
        "general.assumptions.anderson_darling",
        "general.assumptions.brown_forsythe",
        "general.assumptions.mauchly_sphericity",
        "general.assumptions.box_m",
        "general.assumptions.mahalanobis_outliers",
        "general.assumptions.little_mcar",
        "general.crosstabs.mcnemar",
        "general.crosstabs.cochran_q",
        "general.crosstabs.mantel_haenszel",
        "general.crosstabs.cohens_kappa",
        "general.descriptives.robust_location",
        "general.descriptives.outlier_screening",
        "general.descriptives.kernel_density",
        "general.descriptives.weighted_statistics",
    }
    assert expected <= ids
    for entry in registry.METHODS.values():
        assert callable(entry["function"])
        assert entry["verification"] in {"certified", "published", "reference_impl", "property_only"}
