//! A method run on a thread of its own.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use stat_contract::{
    CONTRACT_VERSION, EngineError, ErrorCode, JobState, JobStatus, MethodRequest, MethodResult,
};
use stat_data::method::{Method, Monitor, RunCx};
use stat_data::{Dataset, DatasetView};

use crate::{engine, error};

/// A running method. Dropping the job cancels it.
pub struct Job {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    monitor: Monitor,
    /// The answer of `poll` once the run has ended.
    outcome: Mutex<Option<String>>,
}

impl Job {
    /// Runs a method with a request that passed validation.
    pub(crate) fn start(
        method: Arc<dyn Method>,
        data: Arc<Dataset>,
        request: MethodRequest,
    ) -> Result<Arc<Self>, EngineError> {
        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);
        thread::Builder::new()
            .name("nalar-job".to_string())
            .spawn(move || worker.run(method.as_ref(), &data, &request))
            .map_err(|error| EngineError::internal(format!("cannot start a thread: {error}")))?;
        Ok(Arc::new(Self { shared }))
    }

    /// `{state, progress, stage, result?, error?}`; the result stays available until the job is
    /// dropped.
    pub fn poll(&self) -> String {
        if let Some(status) = self.shared.outcome().as_ref() {
            return status.clone();
        }
        let (progress, stage) = self.shared.monitor.current();
        status_json(JobState::Running, progress, stage, None, None)
    }

    /// Asks the method to stop; it does so at its next check.
    pub fn cancel(&self) {
        self.shared.monitor.cancel();
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}

impl fmt::Debug for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Job").finish_non_exhaustive()
    }
}

impl Shared {
    fn outcome(&self) -> MutexGuard<'_, Option<String>> {
        self.outcome.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self, method: &dyn Method, data: &Dataset, request: &MethodRequest) {
        let result = error::caught(|| {
            let view = DatasetView::new(data);
            let mut cx = RunCx::new(view, request).with_monitor(self.monitor.clone());
            cx.check_cancelled()?;
            method.run(&mut cx, request)
        });
        let (progress, stage) = self.monitor.current();
        let status = match result {
            Ok(mut result) => {
                stamp(&mut result, request);
                status_json(JobState::Succeeded, 100, stage, Some(result), None)
            }
            Err(failure) => {
                let state = if failure.code == ErrorCode::Cancelled {
                    JobState::Cancelled
                } else {
                    JobState::Failed
                };
                status_json(state, progress, stage, None, Some(failure))
            }
        };
        *self.outcome() = Some(status);
    }
}

/// Sets the fields of a result that belong to the engine.
fn stamp(result: &mut MethodResult, request: &MethodRequest) {
    result.contract = CONTRACT_VERSION.to_string();
    result.method_id = request.method_id.clone();
    result.profile = request.profile;
    result.seed = request.seed;
    result.engine_version = engine::VERSION.to_string();
    result.options_effective = request.options.clone();
}

fn status_json(
    state: JobState,
    progress: u8,
    stage: String,
    result: Option<MethodResult>,
    failure: Option<EngineError>,
) -> String {
    let status = JobStatus {
        state,
        progress,
        stage,
        result,
        error: failure,
    };
    error::answer(|| error::to_json(&status))
}
