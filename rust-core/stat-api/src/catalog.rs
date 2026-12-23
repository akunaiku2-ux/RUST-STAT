//! The method registry, and the catalog made of it and the registered methods.

use std::collections::BTreeSet;

use serde::Deserialize;
use stat_contract::{
    CONTRACT_VERSION, Catalog, EngineError, MethodDescriptor, MethodStatus, Priority, Tier,
};
use stat_data::method::MethodRegistry;

/// `contracts/v1/method-registry.json` and the additions to it, embedded by `build.rs`.
const REGISTRY: &str = include_str!(concat!(env!("OUT_DIR"), "/registry.json"));
const ADDITIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/additions.json"));

#[derive(Deserialize)]
struct RegistryFile {
    methods: Vec<Entry>,
}

/// One ID of the method registry.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Entry {
    pub(crate) id: String,
    pub(crate) priority: Priority,
}

/// The IDs of the registry in its order, then those of the additions.
pub(crate) fn registry() -> Result<Vec<Entry>, EngineError> {
    let mut entries = Vec::new();
    let mut seen = BTreeSet::new();
    for text in [REGISTRY, ADDITIONS] {
        let file: RegistryFile = serde_json::from_str(text)
            .map_err(|error| EngineError::internal(format!("method registry: {error}")))?;
        for entry in file.methods {
            if seen.insert(entry.id.clone()) {
                entries.push(entry);
            }
        }
    }
    Ok(entries)
}

/// The catalog of `registry`: its IDs that have a method are implemented, the others planned.
pub(crate) fn build(registry: &[Entry], methods: &MethodRegistry) -> Catalog {
    let methods = registry
        .iter()
        .map(|entry| {
            let mut descriptor = match methods.get(&entry.id) {
                Some(method) => {
                    let mut descriptor = method.descriptor();
                    descriptor.status = MethodStatus::Implemented;
                    descriptor
                }
                None => planned(&entry.id),
            };
            descriptor.tier = Tier::of(&entry.id).unwrap_or(descriptor.tier);
            descriptor.family = entry.id.split('.').nth(1).unwrap_or_default().to_string();
            descriptor.priority = entry.priority;
            descriptor
        })
        .collect();
    Catalog {
        contract: CONTRACT_VERSION.to_string(),
        methods,
    }
}

/// The entry of an ID without a method yet. Its title comes from the ID.
fn planned(id: &str) -> MethodDescriptor {
    let title = title(id);
    let mut descriptor = MethodDescriptor::new(id, &title, &title);
    descriptor.status = MethodStatus::Planned;
    descriptor.profiles_supported = Vec::new();
    descriptor
}

/// `general.reg.ridge_path` becomes `Ridge path`.
fn title(id: &str) -> String {
    let name = id.rsplit('.').next().unwrap_or(id).replace('_', " ");
    let mut chars = name.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}
