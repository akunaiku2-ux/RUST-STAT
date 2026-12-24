//! The statistical methods of the engine. `stat-api` calls only [`register_all`] (protocol P.6).
//!
//! AGEN-1 created this stub in task C-002. From then on the crate belongs to AGEN-2, which
//! registers every method that meets the Definition of Implemented (master prompt B.8).
//! `docs/agent/INTERFACE_METHODS.md` describes the interface.

use stat_data::method::MethodRegistry;

/// Registers every implemented method.
pub fn register_all(registry: &mut MethodRegistry) {
    stat_methods_basics::register(registry);
}
