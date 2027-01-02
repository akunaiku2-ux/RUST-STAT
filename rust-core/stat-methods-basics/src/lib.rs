//! Descriptive statistics and the classical tests.
//!
//! The formulas and their sources are in `docs/literature/<module>.md`. [`sample`] holds the
//! statistics of one weighted sample, `frame` reads variables, case weights and split groups.

mod anova;
pub mod assumptions;
pub mod causal_did;
pub mod causal_experiment;
pub mod causal_matching;
pub mod causal_rdd;
pub mod causal_sdid;
pub mod cluster;
mod comparison;
pub mod corr;
pub mod crosstabs;
pub mod descriptives;
pub mod diag;
pub mod dimred;
pub mod discriminant;
pub mod econ_diag;
pub mod econ_micro;
pub mod econ_panel;
pub mod econ_post;
pub mod econ_ts;
pub mod effect_size;
mod frame;
pub mod glm;
pub mod irt;
pub mod lca;
pub mod missing;
pub mod mixed;
pub mod nonpar;
pub mod posthoc;
pub mod power;
pub mod reg;
pub mod reliability;
pub mod sample;
pub mod script_run;
pub mod sem_cb;
pub mod sem_eval;
pub mod sem_pls;
pub mod survival;
mod ttest;

pub use anova::{crossed, variation};
pub use assumptions::{
    anderson_darling, box_m, lilliefors, little_mcar, mahalanobis_outliers, mauchly_sphericity,
    shapiro_wilk, variances,
};
pub use crosstabs::{effects, exact};
pub use descriptives::proportion;
pub use ttest::{means, standardized};

use stat_data::method::MethodRegistry;

/// Registers the methods of this crate.
pub fn register(registry: &mut MethodRegistry) {
    descriptives::register(registry);
    crosstabs::register(registry);
    assumptions::register(registry);
    ttest::register(registry);
    anova::register(registry);
    posthoc::register(registry);
    effect_size::register(registry);
    power::register(registry);
    nonpar::register(registry);
    corr::register(registry);
    reliability::register(registry);
    dimred::register(registry);
    cluster::register(registry);
    discriminant::register(registry);
    reg::register(registry);
    glm::register(registry);
    mixed::register(registry);
    irt::register(registry);
    lca::register(registry);
    missing::register(registry);
    diag::register(registry);
    survival::register(registry);
    econ_ts::register(registry);
    econ_diag::register(registry);
    econ_panel::register(registry);
    econ_micro::register(registry);
    econ_post::register(registry);
    causal_did::register(registry);
    causal_sdid::register(registry);
    causal_matching::register(registry);
    causal_rdd::register(registry);
    causal_experiment::register(registry);
    sem_pls::register(registry);
    sem_cb::register(registry);
    sem_eval::register(registry);
    script_run::register(registry);
}
