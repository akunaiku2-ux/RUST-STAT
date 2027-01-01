//! `general.assumptions`. Specification: `docs/literature/assumptions.md`.

pub mod anderson_darling;
mod bartlett;
pub mod box_m;
mod brown_forsythe;
mod levene;
pub mod lilliefors;
pub mod little_mcar;
pub mod mahalanobis_outliers;
pub mod mauchly_sphericity;
mod normality;
pub mod shapiro_wilk;
pub mod variances;

use stat_contract::{Profile, Reference};
use stat_data::method::MethodRegistry;

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(normality::ShapiroWilkTest);
    registry.register(normality::LillieforsTest);
    registry.register(normality::AndersonDarlingTest);
    registry.register(levene::Levene);
    registry.register(bartlett::Bartlett);
    registry.register(brown_forsythe::BrownForsythe);
    registry.register(mauchly_sphericity::MauchlySphericity);
    registry.register(box_m::BoxMTest);
    registry.register(mahalanobis_outliers::MahalanobisOutliers);
    registry.register(little_mcar::LittleMcarTest);
}

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// The most groups with a chart of their own.
const CHARTS: usize = 12;

/// The most categories of the grouping variable.
const LEVELS: usize = 100;

/// `c[0] + c[1] x + c[2] x^2 + ...`
fn polynomial(coefficients: &[f64], x: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

fn zimmerman() -> Reference {
    Reference::new(
        "zimmerman_2004",
        "Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British \
         Journal of Mathematical and Statistical Psychology, 57(1), 173-181.",
        "Mengapa uji ini tidak dipakai untuk memilih uji berikutnya.",
        "Why this test is not used to choose the next test.",
    )
    .with_doi("10.1348/000711004849222")
    .verified()
}
