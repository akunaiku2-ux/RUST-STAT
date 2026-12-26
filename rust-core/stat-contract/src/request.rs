//! The request to run or check a method (A.7.3).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{CONTRACT_VERSION, Profile};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct MethodRequest {
    pub contract: String,
    pub method_id: String,
    pub dataset_id: String,
    #[serde(default)]
    pub profile: Profile,
    /// Column names by slot key.
    #[serde(default)]
    pub roles: BTreeMap<String, Vec<String>>,
    /// By option key. When a method receives the request, the engine has checked every value and
    /// filled in every option of the descriptor.
    #[serde(default)]
    pub options: Map<String, Value>,
    /// The same seed gives the same result.
    #[serde(default)]
    pub seed: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<SemModel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial: Option<Spatial>,
}

impl MethodRequest {
    pub fn new(method_id: &str, dataset_id: &str) -> Self {
        Self {
            contract: CONTRACT_VERSION.to_string(),
            method_id: method_id.to_string(),
            dataset_id: dataset_id.to_string(),
            profile: Profile::Neutral,
            roles: BTreeMap::new(),
            options: Map::new(),
            seed: 0,
            model: None,
            spatial: None,
        }
    }

    #[must_use]
    pub fn with_role(mut self, slot: &str, columns: &[&str]) -> Self {
        let columns = columns.iter().map(|column| column.to_string()).collect();
        self.roles.insert(slot.to_string(), columns);
        self
    }

    #[must_use]
    pub fn with_option(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.options.insert(key.to_string(), value.into());
        self
    }

    #[must_use]
    pub fn with_profile(mut self, profile: Profile) -> Self {
        self.profile = profile;
        self
    }

    #[must_use]
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = seed;
        self
    }

    #[must_use]
    pub fn with_model(mut self, model: SemModel) -> Self {
        self.model = Some(model);
        self
    }

    #[must_use]
    pub fn with_spatial(mut self, weights: SpatialWeights) -> Self {
        self.spatial = Some(Spatial { weights });
        self
    }

    /// The columns of a slot; empty when the request gives none.
    pub fn role(&self, slot: &str) -> &[String] {
        self.roles.get(slot).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn option_bool(&self, key: &str) -> Option<bool> {
        self.options.get(key).and_then(Value::as_bool)
    }

    pub fn option_i64(&self, key: &str) -> Option<i64> {
        self.options.get(key).and_then(Value::as_i64)
    }

    pub fn option_f64(&self, key: &str) -> Option<f64> {
        self.options.get(key).and_then(Value::as_f64)
    }

    pub fn option_str(&self, key: &str) -> Option<&str> {
        self.options.get(key).and_then(Value::as_str)
    }
}

/// How the indicators of a construct relate to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ConstructMode {
    Reflective,
    Formative,
    Composite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum HigherOrderApproach {
    RepeatedIndicators,
    TwoStage,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct HigherOrder {
    /// The IDs of the lower-order constructs.
    pub lower: Vec<String>,
    pub approach: HigherOrderApproach,
}

impl HigherOrder {
    pub fn new(lower: &[&str], approach: HigherOrderApproach) -> Self {
        Self {
            lower: lower.iter().map(|id| id.to_string()).collect(),
            approach,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Construct {
    pub id: String,
    pub name: String,
    pub mode: ConstructMode,
    /// Column names.
    #[serde(default)]
    pub indicators: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub higher_order: Option<HigherOrder>,
}

impl Construct {
    pub fn new(id: &str, name: &str, mode: ConstructMode) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            mode,
            indicators: Vec::new(),
            higher_order: None,
        }
    }

    #[must_use]
    pub fn with_indicators(mut self, columns: &[&str]) -> Self {
        self.indicators = columns.iter().map(|column| column.to_string()).collect();
        self
    }

    #[must_use]
    pub fn with_higher_order(mut self, higher_order: HigherOrder) -> Self {
        self.higher_order = Some(higher_order);
        self
    }
}

/// A structural path between two construct IDs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct StructuralPath {
    pub from: String,
    pub to: String,
}

impl StructuralPath {
    pub fn new(from: &str, to: &str) -> Self {
        Self {
            from: from.to_string(),
            to: to.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ModerationApproach {
    TwoStage,
    Product,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Moderation {
    pub moderator: String,
    pub path_from: String,
    pub path_to: String,
    pub approach: ModerationApproach,
}

impl Moderation {
    pub fn new(
        moderator: &str,
        path_from: &str,
        path_to: &str,
        approach: ModerationApproach,
    ) -> Self {
        Self {
            moderator: moderator.to_string(),
            path_from: path_from.to_string(),
            path_to: path_to.to_string(),
            approach,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// The structural equation model drawn on the canvas.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct SemModel {
    #[serde(default)]
    pub constructs: Vec<Construct>,
    #[serde(default)]
    pub paths: Vec<StructuralPath>,
    #[serde(default)]
    pub moderations: Vec<Moderation>,
    /// Canvas positions by construct ID.
    #[serde(default)]
    pub layout: BTreeMap<String, Point>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum WeightsKind {
    Contiguity,
    Knn,
    Distance,
    Matrix,
}

/// Spatial weights; the parameters depend on the kind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct SpatialWeights {
    #[serde(rename = "type")]
    pub kind: WeightsKind,
    #[serde(flatten)]
    pub parameters: Map<String, Value>,
}

impl SpatialWeights {
    pub fn new(kind: WeightsKind) -> Self {
        Self {
            kind,
            parameters: Map::new(),
        }
    }

    #[must_use]
    pub fn with_parameter(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.parameters.insert(key.to_string(), value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Spatial {
    pub weights: SpatialWeights,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_request_needs_only_contract_method_and_dataset() {
        let text = r#"{"contract": "1.0", "method_id": "a.b.c", "dataset_id": "ds-1"}"#;
        let request: MethodRequest = serde_json::from_str(text).expect("parses");
        assert_eq!(request, MethodRequest::new("a.b.c", "ds-1"));
        assert_eq!(request.role("y"), &[] as &[String]);
    }

    #[test]
    fn builds_and_reads_back_a_model_with_spatial_weights() {
        let mut model = SemModel::default();
        model.constructs.push(
            Construct::new("c2", "Loyalty", ConstructMode::Composite)
                .with_higher_order(HigherOrder::new(&["c1"], HigherOrderApproach::TwoStage)),
        );
        model.paths.push(StructuralPath::new("c1", "c2"));
        let approach = ModerationApproach::Product;
        model
            .moderations
            .push(Moderation::new("c3", "c1", "c2", approach));
        let weights = SpatialWeights::new(WeightsKind::Knn).with_parameter("k", 5);
        let request = MethodRequest::new("sem.pls.path", "ds-1")
            .with_model(model)
            .with_spatial(weights);
        let value = serde_json::to_value(&request).expect("serialises");
        assert_eq!(value["spatial"]["weights"], json!({"type": "knn", "k": 5}));
        assert_eq!(value["model"]["constructs"][0]["mode"], "composite");
        assert_eq!(
            value["model"]["constructs"][0]["higher_order"]["approach"],
            "two_stage"
        );
        let read: MethodRequest = serde_json::from_value(value).expect("reads back");
        assert_eq!(read, request);
    }

    #[test]
    fn reads_a_structural_model() {
        let model: SemModel = serde_json::from_value(json!({
            "constructs": [{"id": "c1", "name": "Trust", "mode": "reflective", "indicators": ["t1"]}],
            "paths": [{"from": "c1", "to": "c2"}],
            "layout": {"c1": {"x": 1.5, "y": 2.0}},
            "unknown": true
        }))
        .expect("parses");
        assert_eq!(model.constructs[0].mode, ConstructMode::Reflective);
        assert_eq!(model.paths[0].to, "c2");
        assert_eq!(model.layout["c1"].x, 1.5);
    }
}
