//! The interface between the engine and the statistical methods (protocol P.6,
//! `docs/agent/INTERFACE_METHODS.md`). `stat-api` runs methods; AGEN-2 implements them and
//! registers them in `stat_methods::register_all`.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Profile, ValidationReport,
};

use crate::DatasetView;

/// A statistical method. The engine calls it only with a request that satisfies the slots and
/// options of the descriptor.
pub trait Method: Send + Sync {
    /// The catalog entry. Its ID must be in the method registry
    /// (`contracts/v1/method-registry.json` or the additions file).
    fn descriptor(&self) -> MethodDescriptor;

    fn id(&self) -> String {
        self.descriptor().id
    }

    /// Checks beyond the descriptor, for example that groups have enough cases.
    fn validate(&self, _cx: &ValidateCx<'_>, _request: &MethodRequest) -> ValidationReport {
        ValidationReport::new()
    }

    /// Computes the result. A loop that can run for long calls `cx.check_cancelled()?` at least
    /// once a second.
    fn run(&self, cx: &mut RunCx<'_>, request: &MethodRequest)
    -> Result<MethodResult, EngineError>;
}

/// What `validate` sees.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ValidateCx<'a> {
    pub data: DatasetView<'a>,
}

impl<'a> ValidateCx<'a> {
    pub fn new(data: DatasetView<'a>) -> Self {
        Self { data }
    }
}

/// What `run` sees.
#[derive(Debug)]
#[non_exhaustive]
pub struct RunCx<'a> {
    pub data: DatasetView<'a>,
    pub profile: Profile,
    /// Seeds every random draw, with `ChaCha20Rng`.
    pub rng_seed: u64,
    /// Threads that the method may use; results must not depend on it.
    pub threads: usize,
    monitor: Monitor,
}

impl<'a> RunCx<'a> {
    /// A context with the profile and seed of the request.
    pub fn new(data: DatasetView<'a>, request: &MethodRequest) -> Self {
        Self {
            data,
            profile: request.profile,
            rng_seed: request.seed,
            threads: std::thread::available_parallelism().map_or(1, NonZeroUsize::get),
            monitor: Monitor::default(),
        }
    }

    /// Reports progress to, and takes cancellation from, this monitor.
    #[must_use]
    pub fn with_monitor(mut self, monitor: Monitor) -> Self {
        self.monitor = monitor;
        self
    }

    /// A handle that other threads can use.
    pub fn monitor(&self) -> &Monitor {
        &self.monitor
    }

    /// Percent done (0 to 100) and the current step, for the user interface.
    pub fn progress(&self, percent: u8, stage: &str) {
        self.monitor.progress(percent, stage);
    }

    /// Fails with `E_CANCELLED` once the user has cancelled the run.
    pub fn check_cancelled(&self) -> Result<(), EngineError> {
        self.monitor.check_cancelled()
    }
}

/// Progress and cancellation of one run, shared between threads.
#[derive(Debug, Clone, Default)]
pub struct Monitor {
    state: Arc<State>,
}

#[derive(Debug, Default)]
struct State {
    cancelled: AtomicBool,
    percent: AtomicU8,
    stage: Mutex<String>,
}

impl Monitor {
    pub fn cancel(&self) {
        self.state.cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.state.cancelled.load(Ordering::Relaxed)
    }

    pub fn check_cancelled(&self) -> Result<(), EngineError> {
        if self.is_cancelled() {
            return Err(EngineError::cancelled());
        }
        Ok(())
    }

    pub fn progress(&self, percent: u8, stage: &str) {
        self.state
            .percent
            .store(percent.min(100), Ordering::Relaxed);
        let mut current = self
            .state
            .stage
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *current != stage {
            stage.clone_into(&mut current);
        }
    }

    /// The last reported percent and stage.
    pub fn current(&self) -> (u8, String) {
        let stage = self
            .state
            .stage
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (self.state.percent.load(Ordering::Relaxed), stage.clone())
    }
}

/// The implemented methods by ID.
#[derive(Default)]
pub struct MethodRegistry {
    methods: BTreeMap<String, Arc<dyn Method>>,
    problems: Vec<String>,
}

impl MethodRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a method. A second method with the same ID is refused and listed in `problems`.
    pub fn register(&mut self, method: impl Method + 'static) {
        let id = method.id();
        if self.methods.contains_key(&id) {
            self.problems.push(format!("`{id}` is registered twice"));
            return;
        }
        self.methods.insert(id, Arc::new(method));
    }

    pub fn get(&self, id: &str) -> Option<Arc<dyn Method>> {
        self.methods.get(id).cloned()
    }

    /// The registered methods, ordered by ID.
    pub fn methods(&self) -> impl Iterator<Item = &dyn Method> {
        self.methods.values().map(Arc::as_ref)
    }

    /// Mistakes made while registering; the tests of `stat-api` expect none.
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}

#[cfg(test)]
mod tests {
    use stat_contract::ErrorCode;

    use super::*;
    use crate::testing::DatasetBuilder;

    struct CountRows;

    impl Method for CountRows {
        fn descriptor(&self) -> MethodDescriptor {
            MethodDescriptor::new("general.test.count", "Hitung", "Count")
        }

        fn run(
            &self,
            cx: &mut RunCx<'_>,
            _request: &MethodRequest,
        ) -> Result<MethodResult, EngineError> {
            cx.progress(200, "rows");
            cx.check_cancelled()?;
            let mut result = MethodResult::new();
            result.warn("W_ROWS", &cx.data.n_rows().to_string(), "rows");
            Ok(result)
        }
    }

    #[test]
    fn a_method_reports_progress_and_stops_when_cancelled() {
        let data = DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0])
            .build()
            .expect("consistent");
        let request = MethodRequest::new("general.test.count", "ds-1");
        let monitor = Monitor::default();
        let mut cx = RunCx::new(DatasetView::new(&data), &request).with_monitor(monitor.clone());
        let result = CountRows.run(&mut cx, &request).expect("runs");
        assert_eq!(result.warnings[0].message_id, "2");
        assert_eq!(monitor.current(), (100, "rows".to_string()));
        monitor.cancel();
        let error = CountRows.run(&mut cx, &request).expect_err("cancelled");
        assert_eq!(error.code, ErrorCode::Cancelled);
    }

    #[test]
    fn registering_an_id_twice_is_a_problem() {
        let mut registry = MethodRegistry::new();
        registry.register(CountRows);
        assert!(registry.problems().is_empty());
        registry.register(CountRows);
        assert_eq!(registry.problems().len(), 1);
        assert_eq!(registry.methods().count(), 1);
        assert!(registry.get("general.test.count").is_some());
    }
}
