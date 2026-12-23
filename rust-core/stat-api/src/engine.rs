//! The methods of this process and what the engine says about itself.

use std::sync::{Arc, OnceLock};

use stat_contract::{
    CONTRACT_VERSION, Catalog, EngineError, EngineInfo, ErrorCode, MethodDescriptor, MethodStatus,
};
use stat_data::method::{Method, MethodRegistry};

use crate::catalog::{self, Entry};
use crate::error;

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The commit of the build: `NALAR_GIT_SHA`, or `GITHUB_SHA` in GitHub Actions.
const GIT_SHA: &str = match (option_env!("NALAR_GIT_SHA"), option_env!("GITHUB_SHA")) {
    (Some(sha), _) | (None, Some(sha)) => sha,
    (None, None) => "unknown",
};

pub(crate) struct Engine {
    methods: MethodRegistry,
    catalog: Catalog,
}

impl Engine {
    pub(crate) fn new(registry: &[Entry], methods: MethodRegistry) -> Self {
        let catalog = catalog::build(registry, &methods);
        Self { methods, catalog }
    }

    pub(crate) fn info(&self) -> EngineInfo {
        let ids = |status: MethodStatus| -> Vec<String> {
            let entries = self.catalog.methods.iter();
            let matching = entries.filter(|entry| entry.status == status);
            matching.map(|entry| entry.id.clone()).collect()
        };
        EngineInfo {
            engine_version: VERSION.to_string(),
            contract_version: CONTRACT_VERSION.to_string(),
            git_sha: GIT_SHA.to_string(),
            methods_implemented: ids(MethodStatus::Implemented),
            methods_planned: ids(MethodStatus::Planned),
        }
    }

    pub(crate) fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The method of an ID and its catalog entry, or why it cannot run.
    pub(crate) fn method(
        &self,
        id: &str,
    ) -> Result<(Arc<dyn Method>, &MethodDescriptor), EngineError> {
        let Some(descriptor) = self.catalog.methods.iter().find(|entry| entry.id == id) else {
            let error = EngineError::new(
                ErrorCode::UnknownMethod,
                "Metode tidak dikenal.",
                "Unknown method.",
            );
            return Err(error.with_detail("method_id", id));
        };
        match self.methods.get(id) {
            Some(method) => Ok((method, descriptor)),
            None => {
                let error = EngineError::new(
                    ErrorCode::MethodNotImplemented,
                    "Metode ini belum tersedia pada versi ini.",
                    "This method is not available in this version yet.",
                );
                Err(error.with_detail("method_id", id))
            }
        }
    }
}

/// The engine with every method of `stat_methods::register_all`. A panic while registering or
/// describing the methods is kept as the error of every call.
pub(crate) fn global() -> Result<Arc<Engine>, EngineError> {
    static ENGINE: OnceLock<Result<Arc<Engine>, EngineError>> = OnceLock::new();
    let load = || -> Result<Arc<Engine>, EngineError> {
        let registry = catalog::registry()?;
        let mut methods = MethodRegistry::new();
        stat_methods::register_all(&mut methods);
        Ok(Arc::new(Engine::new(&registry, methods)))
    };
    ENGINE.get_or_init(|| error::caught(load)).clone()
}
