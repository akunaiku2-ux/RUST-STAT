//! Statistics of a path model for the canvas.

use serde_json::Value;
use stat_contract::{ModelResult, Statistics};

use crate::Words;
use crate::table::not_finite;

/// Collects the statistics of constructs and paths.
///
/// The block has no notes of its own, so the reasons for missing values go into `flags.notes`.
#[derive(Debug, Clone)]
#[must_use]
pub struct ModelBuilder {
    model: ModelResult,
    notes: Vec<Words>,
}

impl ModelBuilder {
    pub fn new(id: &str) -> Self {
        Self {
            model: ModelResult::new(id),
            notes: Vec::new(),
        }
    }

    /// A statistic of a construct, for example `r2`.
    pub fn node(&mut self, construct: &str, statistic: &str, value: f64) {
        let note = insert(&mut self.model.node_stats, construct, statistic, value);
        self.notes.extend(note);
    }

    /// A statistic of a path, for example `beta`.
    pub fn edge(&mut self, from: &str, to: &str, statistic: &str, value: f64) {
        let path = format!("{from}->{to}");
        let note = insert(&mut self.model.edge_stats, &path, statistic, value);
        self.notes.extend(note);
    }

    /// A property of the whole model, for example whether the algorithm converged. `notes` is taken
    /// by the reasons for missing values.
    pub fn flag(&mut self, key: &str, value: impl Into<Value>) {
        self.model.flags.insert(key.to_string(), value.into());
    }

    pub fn build(mut self) -> ModelResult {
        if !self.notes.is_empty() {
            let text_id = &mut self.model.text_id;
            let notes = self.notes.iter().enumerate();
            let notes: Vec<Value> = notes
                .map(|(index, note)| note.place(format!("/flags/notes/{index}"), text_id).into())
                .collect();
            self.model.flags.insert("notes".to_string(), notes.into());
        }
        self.model
    }
}

/// Stores the value, and returns a note when it is not finite.
fn insert(statistics: &mut Statistics, place: &str, statistic: &str, value: f64) -> Option<Words> {
    let number = value.is_finite().then_some(value + 0.0);
    let values = statistics.entry(place.to_string()).or_default();
    values.insert(statistic.to_string(), number);
    let reason = not_finite(value)?;
    let note = |reason: &str| format!("{statistic} ({place}): {reason}.");
    Some(Words::new(note(&reason.id), note(&reason.en)))
}
