"""Python twin of the Rust crate ``stat-methods-basics``.

Modules mirror the Rust crate layout: `assumptions`, `crosstabs`, `descriptives`, `ttest`,
plus the `registry` mapping contracted method IDs to implementations.
"""

from . import assumptions, crosstabs, descriptives, registry, ttest
from .assumptions import (
    anderson_darling,
    box_m,
    brown_forsythe,
    little_mcar,
    mahalanobis_outliers,
    mauchly_sphericity,
)
from .crosstabs import cochrans_q, cohens_kappa, mantel_haenszel, mcnemar
from .descriptives import (
    kernel_density,
    outlier_screening,
    robust_location,
    weighted_statistics,
)
from .ttest import (
    exact_binomial,
    hotelling_t2,
    one_proportion_z,
    tost,
    two_proportions_z,
    variance_ratio_f,
)

__all__ = [
    "assumptions",
    "crosstabs",
    "descriptives",
    "registry",
    "anderson_darling",
    "box_m",
    "brown_forsythe",
    "little_mcar",
    "mahalanobis_outliers",
    "mauchly_sphericity",
    "cochrans_q",
    "cohens_kappa",
    "mantel_haenszel",
    "mcnemar",
    "kernel_density",
    "outlier_screening",
    "robust_location",
    "weighted_statistics",
    "ttest",
    "exact_binomial",
    "hotelling_t2",
    "one_proportion_z",
    "tost",
    "two_proportions_z",
    "variance_ratio_f",
]
