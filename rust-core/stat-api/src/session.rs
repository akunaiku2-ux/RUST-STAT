//! A session: its datasets and the operations of A.7.1.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use stat_contract::{
    CONTRACT_VERSION, EngineError, ErrorCode, Issue, MethodRequest, RowsWindow, ValidationReport,
};
use stat_data::method::{Method, ValidateCx};
use stat_data::{Dataset, DatasetView};

use crate::engine::Engine;
use crate::error::{self, BridgeError};
use crate::job::Job;
use crate::validate;

/// The datasets of one user of the engine.
pub struct Session {
    engine: Result<Arc<Engine>, EngineError>,
    datasets: Mutex<BTreeMap<String, Arc<Dataset>>>,
}

/// A request that can be run when its report is ok.
struct Prepared {
    method: Arc<dyn Method>,
    data: Arc<Dataset>,
    request: MethodRequest,
    report: ValidationReport,
}

impl Session {
    pub(crate) fn new(engine: Result<Arc<Engine>, EngineError>) -> Self {
        Self {
            engine,
            datasets: Mutex::default(),
        }
    }

    /// Opens a file; tasks C-004 and C-005 add the formats.
    pub fn dataset_open(
        &self,
        path: &str,
        format: &str,
        _options_json: &str,
    ) -> Result<String, BridgeError> {
        error::guard(|| {
            let known = [
                "csv", "tsv", "xlsx", "parquet", "sav", "zsav", "dta", "nalar",
            ];
            Err(unsupported(format, &known).with_detail("path", path))
        })
    }

    /// Task C-007 adds the sample datasets.
    pub fn load_sample_dataset(&self, sample_id: &str) -> Result<String, BridgeError> {
        error::guard(|| {
            let error = EngineError::new(
                ErrorCode::DatasetNotFound,
                "Dataset contoh belum tersedia pada versi ini.",
                "Sample datasets are not available in this version yet.",
            );
            Err(error.with_detail("sample_id", sample_id))
        })
    }

    /// The rows `offset..offset + limit` of the columns `cols`, all columns when `cols` is empty.
    pub fn dataset_rows(
        &self,
        dataset_id: &str,
        offset: u64,
        limit: u32,
        cols: &[u32],
    ) -> Result<String, BridgeError> {
        error::guard(|| {
            let data = self.dataset(dataset_id)?;
            let (row_count, columns) = data.window(offset, limit, cols)?;
            error::to_json(&RowsWindow {
                dataset_id: dataset_id.to_string(),
                revision: 0,
                offset,
                row_count,
                columns,
            })
        })
    }

    /// Task C-006 adds the column profiles.
    pub fn dataset_column_profile(
        &self,
        dataset_id: &str,
        col: u32,
    ) -> Result<String, BridgeError> {
        error::guard(|| {
            self.dataset(dataset_id)?;
            Err(later().with_detail("column", col))
        })
    }

    /// Task C-006 adds the data operations.
    pub fn dataset_apply(&self, dataset_id: &str, _op_json: &str) -> Result<String, BridgeError> {
        error::guard(|| {
            self.dataset(dataset_id)?;
            Err(later())
        })
    }

    /// Without data operations (task C-006) there is nothing to undo.
    pub fn dataset_undo(&self, dataset_id: &str) -> Result<String, BridgeError> {
        error::guard(|| {
            self.dataset(dataset_id)?;
            Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Tidak ada yang dapat diurungkan.",
                "There is nothing to undo.",
            ))
        })
    }

    /// Without data operations (task C-006) there is nothing to redo.
    pub fn dataset_redo(&self, dataset_id: &str) -> Result<String, BridgeError> {
        error::guard(|| {
            self.dataset(dataset_id)?;
            Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Tidak ada yang dapat diulangi.",
                "There is nothing to redo.",
            ))
        })
    }

    /// Tasks C-004 and C-005 add the formats.
    pub fn dataset_save(
        &self,
        dataset_id: &str,
        path: &str,
        format: &str,
    ) -> Result<String, BridgeError> {
        error::guard(|| {
            self.dataset(dataset_id)?;
            let known = ["csv", "tsv", "parquet", "sav", "zsav", "dta", "xlsx"];
            Err(unsupported(format, &known).with_detail("path", path))
        })
    }

    /// The `ValidationReport` of a request (A.7.5).
    pub fn validate_request(&self, request_json: &str) -> Result<String, BridgeError> {
        error::guard(|| error::to_json(&self.prepare(request_json)?.report))
    }

    /// Starts a method; a request with an error in its report is refused with that error.
    pub fn run_method(&self, request_json: &str) -> Result<Arc<Job>, BridgeError> {
        error::guard(|| {
            let prepared = self.prepare(request_json)?;
            if let Some(issue) = prepared.report.first_error() {
                return Err(refused(issue));
            }
            Job::start(prepared.method, prepared.data, prepared.request)
        })
    }

    /// The script languages are methods of the `script` tier, which are planned.
    pub fn run_script(
        &self,
        language: &str,
        _source: &str,
        dataset_id_or_empty: &str,
    ) -> Result<Arc<Job>, BridgeError> {
        error::guard(|| {
            if !["stata", "spss", "eviews"].contains(&language) {
                let error = EngineError::new(
                    ErrorCode::InvalidRequest,
                    "Bahasa skrip tidak dikenal.",
                    "Unknown script language.",
                );
                return Err(error.with_detail("language", language));
            }
            if !dataset_id_or_empty.is_empty() {
                self.dataset(dataset_id_or_empty)?;
            }
            Err(EngineError::new(
                ErrorCode::MethodNotImplemented,
                "Skrip belum didukung pada versi ini.",
                "Scripts are not supported in this version yet.",
            ))
        })
    }

    /// Task C-033 adds model import.
    pub fn model_import(&self, path: &str, format: &str) -> Result<String, BridgeError> {
        error::guard(|| Err(unsupported(format, &["splsm", "wf1"]).with_detail("path", path)))
    }

    /// Task C-033 adds project files.
    pub fn project_save(&self, path: &str, _project_json: &str) -> Result<String, BridgeError> {
        error::guard(|| Err(unsupported("nalar", &["nalar"]).with_detail("path", path)))
    }

    /// Task C-033 adds project files.
    pub fn project_open(&self, path: &str) -> Result<String, BridgeError> {
        error::guard(|| Err(unsupported("nalar", &["nalar"]).with_detail("path", path)))
    }

    /// Task C-007 adds table export.
    pub fn export_table(&self, _table_json: &str, format: &str) -> Result<String, BridgeError> {
        error::guard(|| Err(unsupported(format, &["latex_booktabs", "csv", "html"])))
    }

    fn prepare(&self, request_json: &str) -> Result<Prepared, EngineError> {
        let request: MethodRequest = serde_json::from_str(request_json).map_err(|error| {
            EngineError::new(
                ErrorCode::InvalidRequest,
                "Permintaan tidak dapat dibaca.",
                "The request cannot be read.",
            )
            .with_technical(error.to_string())
        })?;
        if request.contract != CONTRACT_VERSION {
            let error = EngineError::new(
                ErrorCode::InvalidRequest,
                "Versi kontrak permintaan tidak didukung.",
                "The contract version of the request is not supported.",
            );
            return Err(error.with_detail("contract", request.contract));
        }
        let engine = self.engine.as_ref().map_err(Clone::clone)?;
        let (method, descriptor) = engine.method(&request.method_id)?;
        let data = self.dataset(&request.dataset_id)?;
        let (report, request) = {
            let view = DatasetView::new(&data);
            let (mut report, request) = validate::check(descriptor, &view, &request);
            if report.ok {
                report.merge(method.validate(&ValidateCx::new(view), &request));
            }
            (report, request)
        };
        Ok(Prepared {
            method,
            data,
            request,
            report,
        })
    }

    fn dataset(&self, id: &str) -> Result<Arc<Dataset>, EngineError> {
        let data = self.datasets().get(id).cloned();
        data.ok_or_else(|| {
            EngineError::new(
                ErrorCode::DatasetNotFound,
                "Dataset tidak ditemukan.",
                "The dataset was not found.",
            )
            .with_detail("dataset_id", id)
        })
    }

    fn datasets(&self) -> MutexGuard<'_, BTreeMap<String, Arc<Dataset>>> {
        self.datasets.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds a dataset for a test and returns its ID; opening files comes with task C-004.
    #[cfg(test)]
    pub(crate) fn add_dataset(&self, data: Dataset) -> String {
        let mut datasets = self.datasets();
        let id = format!("ds-{}", datasets.len() + 1);
        datasets.insert(id.clone(), Arc::new(data));
        id
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

/// The error of a run that validation refused.
fn refused(issue: &Issue) -> EngineError {
    let code = ErrorCode::parse(&issue.code).unwrap_or(ErrorCode::InvalidRequest);
    let message_id = issue.message_id.as_str();
    let mut error = EngineError::new(code, message_id, issue.message_en.as_str());
    error.suggested_actions.extend(issue.fix.clone());
    if let Some(slot) = &issue.slot {
        error = error.with_detail("slot", slot.as_str());
    }
    if let Some(column) = &issue.column {
        error = error.with_detail("column", column.as_str());
    }
    error
}

/// The answer for a format that is unknown, or known and not supported yet.
fn unsupported(format: &str, known: &[&str]) -> EngineError {
    let (message_id, message_en) = if known.contains(&format) {
        (
            "Format berkas ini belum didukung pada versi ini.",
            "This file format is not supported in this version yet.",
        )
    } else {
        ("Format berkas tidak dikenal.", "Unknown file format.")
    };
    let error = EngineError::new(ErrorCode::FileFormatUnsupported, message_id, message_en);
    error.with_detail("format", format)
}

/// The answer of an operation that a later task adds.
fn later() -> EngineError {
    EngineError::new(
        ErrorCode::InvalidRequest,
        "Fitur ini belum tersedia pada versi ini.",
        "This feature is not available in this version yet.",
    )
}
