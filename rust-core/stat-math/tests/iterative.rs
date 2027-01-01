//! EM and Metropolis-Hastings against independently recomputed values, and the
//! convergence diagnostics on chains whose behaviour is known by construction.
//! The mixture data and fitted parameters were recomputed with a NumPy EM
//! implementation (seed 7); the diagnostic anchors are the textbook values of the
//! Gelman-Rubin and effective-sample-size formulas on constructed chains.

use stat_math::iterative::{
    EmModel, EmSettings, McmcSettings, effective_sample_size, metropolis_hastings,
    random_walk_step, rhat, run_em, split_rhat,
};
use stat_math::random::RandomBits;

/// SplitMix64, a small generator for tests only (as in `sampling.rs`).
struct SplitMix(u64);

impl RandomBits for SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn close(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "{actual} against {expected}"
    );
}

/// Two-component one-dimensional Gaussian mixture.
struct Mixture {
    data: &'static [f64],
}

#[derive(Clone)]
struct MixtureParams {
    weights: [f64; 2],
    means: [f64; 2],
    sds: [f64; 2],
}

struct MixtureStats {
    counts: [f64; 2],
    sums: [f64; 2],
    squares: [f64; 2],
}

fn component_density(x: f64, mean: f64, sd: f64) -> f64 {
    let z = (x - mean) / sd;
    libm::exp(-0.5 * z * z) / (sd * (2.0 * core::f64::consts::PI).sqrt())
}

impl EmModel for Mixture {
    type Parameters = MixtureParams;
    type Statistics = MixtureStats;

    fn e_step(&self, parameters: &Self::Parameters) -> Self::Statistics {
        let mut stats = MixtureStats {
            counts: [0.0, 0.0],
            sums: [0.0, 0.0],
            squares: [0.0, 0.0],
        };
        for &x in self.data {
            let mut responsibilities = [0.0, 0.0];
            let mut total = 0.0;
            for k in 0..2 {
                responsibilities[k] = parameters.weights[k]
                    * component_density(x, parameters.means[k], parameters.sds[k]);
                total += responsibilities[k];
            }
            for k in 0..2 {
                let responsibility = responsibilities[k] / total;
                stats.counts[k] += responsibility;
                stats.sums[k] += responsibility * x;
                stats.squares[k] += responsibility * x * x;
            }
        }
        stats
    }

    fn m_step(&self, statistics: &Self::Statistics) -> Self::Parameters {
        let n = self.data.len() as f64;
        let mut parameters = MixtureParams {
            weights: [0.0, 0.0],
            means: [0.0, 0.0],
            sds: [0.0, 0.0],
        };
        for k in 0..2 {
            let count = statistics.counts[k];
            let mean = statistics.sums[k] / count;
            let variance = (statistics.squares[k] / count - mean * mean).max(1e-12);
            parameters.weights[k] = count / n;
            parameters.means[k] = mean;
            parameters.sds[k] = variance.sqrt();
        }
        parameters
    }

    fn log_likelihood(&self, parameters: &Self::Parameters) -> f64 {
        let mut total = 0.0;
        for &x in self.data {
            let mut density = 0.0;
            for k in 0..2 {
                density += parameters.weights[k]
                    * component_density(x, parameters.means[k], parameters.sds[k]);
            }
            total += libm::log(density);
        }
        total
    }
}

/// NumPy `default_rng(7)`: 60 draws N(-2, 0.8) then 60 draws N(2.5, 1.2).
const MIXTURE_DATA: [f64; 120] = [
    -1.9990158773140139,
    -1.761003569993224,
    -2.219310284289774,
    -2.7124734710058194,
    -2.363736628137378,
    -2.79331724399717,
    -1.951885117922049,
    -0.9278278035563732,
    -2.3937652148410637,
    -2.4963799198559524,
    -1.6081263598518414,
    -1.7144903934719513,
    -1.9156686008016812,
    -2.744374435766564,
    -2.023401457970619,
    -1.4437574444333698,
    -3.0753716378280656,
    -2.3660926088321745,
    -3.5209781918406753,
    -3.031630191827981,
    -3.473388030233386,
    -2.188072904859745,
    -3.013957185154963,
    -1.7829885129426388,
    -1.8745991307006198,
    -2.1495447557039635,
    -4.0134077686564105,
    -2.430954316677309,
    -2.0388007563208577,
    -1.909352811197354,
    -3.224108612404315,
    -2.3822026208271447,
    -2.7828152624453115,
    -2.6470697915404795,
    -1.151281101291137,
    -2.6460277402655175,
    -2.0260173639564165,
    -1.2924881060934608,
    -2.4668803461946416,
    -2.089361559667328,
    -1.9116286854004154,
    -1.9489745805959504,
    -2.980044661134155,
    -1.9390878156983935,
    -0.9129412626067699,
    -3.237715742502786,
    -1.3124938495827214,
    -1.904516779442735,
    -2.513176315285777,
    -0.39966676292606174,
    -1.3901922303322305,
    -2.9594311216841787,
    -1.9403870169828292,
    -1.5386483330638518,
    -2.1510257002805995,
    -1.4536717862438353,
    -2.0532138561195326,
    -1.4662019513325375,
    -0.8491819266750784,
    -2.5405298008045225,
    2.7437663324675308,
    1.944030908153902,
    2.652722093470997,
    1.0753665665798322,
    1.8048380841967921,
    2.264564832634604,
    3.578516646520489,
    3.8742664089449583,
    0.911766649018894,
    1.5464291608155407,
    3.276284107088106,
    0.10909625899060682,
    1.9441961620571597,
    2.3832556891958934,
    4.0084179727441835,
    3.327284680684907,
    2.107343895733363,
    2.057708927080049,
    2.19976551937849,
    4.328235280547392,
    1.9863700689125594,
    2.1355835339623246,
    2.9231068807423184,
    2.355075465896254,
    2.263258926441133,
    1.1631194282187325,
    2.486174238353742,
    1.967702532430697,
    3.899353331428267,
    3.2837062032413966,
    2.4710276643880813,
    3.3020572279208125,
    2.092156537944221,
    3.7625516301123363,
    2.493520527194048,
    3.2000588250164967,
    0.9509281056118155,
    2.9160160586541157,
    0.4741550591601502,
    0.057605266072081385,
    2.1346277467462755,
    1.4200868708816858,
    2.696863354854667,
    5.193707951783259,
    1.501932182305502,
    1.751267696267313,
    2.7464847352776385,
    3.0916159496948277,
    2.28831272091309,
    2.2528836036961404,
    3.342955546144653,
    3.123889164440678,
    1.2595890015115736,
    2.4049824176609897,
    2.542344218393769,
    1.2346184535410676,
    2.8118069208092358,
    1.4704522273881473,
    3.6664800495004513,
    2.731295095126087,
];

#[test]
fn em_gaussian_mixture_recovers_the_twin_fit() {
    let model = Mixture {
        data: &MIXTURE_DATA,
    };
    let initial = MixtureParams {
        weights: [0.5, 0.5],
        means: [-1.5, 1.5],
        sds: [1.0, 1.0],
    };
    let result = run_em(
        &model,
        initial,
        &EmSettings {
            max_iterations: 1000,
            tolerance: 1e-12,
        },
    );
    assert!(result.converged);
    assert_eq!(result.history.len(), result.iterations + 1);
    for window in result.history.windows(2) {
        assert!(
            window[1] >= window[0] - 1e-9,
            "log-likelihood decreased: {} to {}",
            window[0],
            window[1]
        );
    }
    close(result.log_likelihood, -232.1752718553, 1e-9);
    for (actual, expected) in result
        .parameters
        .means
        .iter()
        .zip([-2.16826654, 2.39186491])
    {
        close(*actual, expected, 1e-7);
    }
    for (actual, expected) in result.parameters.sds.iter().zip([0.70868501, 1.01789571]) {
        close(*actual, expected, 1e-7);
    }
    for (actual, expected) in result
        .parameters
        .weights
        .iter()
        .zip([0.49904421, 0.50095579])
    {
        close(*actual, expected, 1e-7);
    }
}

#[test]
fn em_stopping_rules_are_respected() {
    let model = Mixture {
        data: &MIXTURE_DATA,
    };
    let initial = MixtureParams {
        weights: [0.5, 0.5],
        means: [-1.5, 1.5],
        sds: [1.0, 1.0],
    };
    let one = run_em(
        &model,
        initial.clone(),
        &EmSettings {
            max_iterations: 1,
            tolerance: 1e-12,
        },
    );
    assert_eq!(one.iterations, 1);
    assert!(!one.converged);
    assert_eq!(one.history.len(), 2);

    let lax = run_em(
        &model,
        initial,
        &EmSettings {
            max_iterations: 1000,
            tolerance: 1e9,
        },
    );
    assert!(lax.converged);
    assert_eq!(lax.iterations, 1);
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn sd(values: &[f64]) -> f64 {
    let centre = mean(values);
    let squares: f64 = values
        .iter()
        .map(|value| (value - centre) * (value - centre))
        .sum();
    (squares / (values.len() - 1) as f64).sqrt()
}

/// Unnormalized log density of N(2, 0.5^2).
fn log_target(x: &f64) -> f64 {
    let z = (*x - 2.0) / 0.5;
    -0.5 * z * z
}

#[test]
fn random_walk_metropolis_samples_the_target() {
    let settings = McmcSettings {
        warmup: 500,
        draws: 4000,
        thin: 1,
    };
    let result = metropolis_hastings(
        0.0,
        &log_target,
        &|x: &f64, random: &mut SplitMix| random_walk_step(x, 0.7, random),
        &mut SplitMix(42),
        &settings,
    );
    assert_eq!(result.samples.len(), 4000);
    assert_eq!(result.proposals, 4500);
    let centre = mean(&result.samples);
    assert!((2.0 - centre).abs() < 0.08, "mean {centre} against 2");
    let spread = sd(&result.samples);
    assert!((0.5 - spread).abs() < 0.08, "sd {spread} against 0.5");
    let rate = result.acceptance_rate();
    assert!((0.25..0.75).contains(&rate), "acceptance {rate}");
}

#[test]
fn independence_metropolis_uses_the_hastings_correction() {
    // Proposal q = N(2, 0.8^2), target N(2, 0.5^2). Without the correction the
    // stationary distribution would have sd 0.424, outside the band asserted here.
    let log_q = |x: f64| {
        let z = (x - 2.0) / 0.8;
        -0.5 * z * z
    };
    let settings = McmcSettings {
        warmup: 500,
        draws: 4000,
        thin: 1,
    };
    let result = metropolis_hastings(
        0.0,
        &log_target,
        &|x: &f64, random: &mut SplitMix| {
            let candidate = 2.0 + 0.8 * random.normal();
            (candidate, log_q(*x) - log_q(candidate))
        },
        &mut SplitMix(7),
        &settings,
    );
    let spread = sd(&result.samples);
    assert!((0.5 - spread).abs() < 0.06, "sd {spread} against 0.5");
    let centre = mean(&result.samples);
    assert!((2.0 - centre).abs() < 0.08, "mean {centre} against 2");
}

#[test]
fn thinning_keeps_the_requested_number_of_draws() {
    let settings = McmcSettings {
        warmup: 10,
        draws: 100,
        thin: 3,
    };
    let result = metropolis_hastings(
        2.0,
        &log_target,
        &|x: &f64, random: &mut SplitMix| random_walk_step(x, 0.7, random),
        &mut SplitMix(3),
        &settings,
    );
    assert_eq!(result.samples.len(), 100);
    assert_eq!(result.proposals, 10 + 300);
}

#[test]
fn two_chains_agree_after_warmup() {
    let settings = McmcSettings {
        warmup: 300,
        draws: 2000,
        thin: 1,
    };
    let mut chains = Vec::new();
    for (seed, start) in [(1_u64, 0.0), (2_u64, 4.0)] {
        let result = metropolis_hastings(
            start,
            &log_target,
            &|x: &f64, random: &mut SplitMix| random_walk_step(x, 0.7, random),
            &mut SplitMix(seed),
            &settings,
        );
        chains.push(result.samples);
    }
    let diagnostic = split_rhat(&chains);
    assert!(diagnostic < 1.01, "split R-hat {diagnostic}");
    let ess = effective_sample_size(&chains);
    assert!(ess > 400.0, "ESS {ess} of 4000 draws");
}

fn normal_chain(seed: u64, n: usize) -> Vec<f64> {
    let mut random = SplitMix(seed);
    (0..n).map(|_| random.normal()).collect()
}

#[test]
fn rhat_identities() {
    let chain = normal_chain(5, 2000);
    let same = rhat(&[chain.clone(), chain.clone()]);
    close(same, (1999.0_f64 / 2000.0).sqrt(), 1e-12);

    let shifted: Vec<f64> = chain.iter().map(|value| value + 5.0).collect();
    let apart = rhat(&[chain.clone(), shifted]);
    assert!(apart > 3.0, "R-hat {apart} for chains 5 apart");

    assert!(rhat(std::slice::from_ref(&chain)).is_nan());

    let mut level_shift = normal_chain(6, 2000);
    for value in level_shift.iter_mut().skip(1000) {
        *value += 4.0;
    }
    let split = split_rhat(&[level_shift]);
    assert!(split > 2.0, "split R-hat {split} for a level shift");
    assert!(split_rhat(&[vec![1.0, 2.0]]).is_nan());
}

#[test]
fn effective_sample_size_matches_the_theory() {
    let independent = normal_chain(11, 4000);
    let ess = effective_sample_size(&[independent]);
    assert!(
        (3000.0..5200.0).contains(&ess),
        "ESS {ess} of 4000 iid draws"
    );

    let mut random = SplitMix(12);
    let mut ar = Vec::with_capacity(4000);
    let mut current = 0.0;
    for _ in 0..4000 {
        current = 0.9 * current + (1.0 - 0.81_f64).sqrt() * random.normal();
        ar.push(current);
    }
    let ess_ar = effective_sample_size(&[ar]);
    assert!(
        (50.0..700.0).contains(&ess_ar),
        "ESS {ess_ar} of an AR(1) chain, theory near 210"
    );

    assert!(effective_sample_size(&[vec![1.0; 100]]).is_nan());
}
