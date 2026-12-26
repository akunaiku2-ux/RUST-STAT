//! The method catalog of A.7.4: what each method is, which variables it takes and its options.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{DType, Measure, Profile};

/// The first part of a method ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Tier {
    General,
    Econ,
    Causal,
    Sem,
    Script,
}

impl Tier {
    /// The tier named by the first part of a method ID.
    pub fn of(id: &str) -> Option<Self> {
        match id.split('.').next()? {
            "general" => Some(Self::General),
            "econ" => Some(Self::Econ),
            "causal" => Some(Self::Causal),
            "sem" => Some(Self::Sem),
            "script" => Some(Self::Script),
            _ => None,
        }
    }
}

/// The release phase of a method (master prompt A.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub enum Priority {
    P1,
    P2,
    P3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MethodStatus {
    Implemented,
    Planned,
}

/// What a variable slot accepts; an empty list accepts every value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Accepts {
    #[serde(default)]
    pub measures: Vec<Measure>,
    #[serde(default)]
    pub dtypes: Vec<DType>,
}

/// A role that variables take in a method, for example the dependent variable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Slot {
    pub key: String,
    pub label_id: String,
    pub label_en: String,
    pub accepts: Accepts,
    /// The smallest number of columns, when the slot is used.
    pub min: u32,
    /// The largest number of columns; `null` means no limit.
    pub max: Option<u32>,
    pub required: bool,
}

impl Slot {
    /// A required slot for exactly one column of any type.
    pub fn new(key: &str, label_id: &str, label_en: &str) -> Self {
        Self {
            key: key.to_string(),
            label_id: label_id.to_string(),
            label_en: label_en.to_string(),
            accepts: Accepts::default(),
            min: 1,
            max: Some(1),
            required: true,
        }
    }

    #[must_use]
    pub fn with_count(mut self, min: u32, max: Option<u32>) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    #[must_use]
    pub fn optional(mut self) -> Self {
        self.required = false;
        self
    }

    #[must_use]
    pub fn with_measures(mut self, measures: &[Measure]) -> Self {
        self.accepts.measures = measures.to_vec();
        self
    }

    #[must_use]
    pub fn with_dtypes(mut self, dtypes: &[DType]) -> Self {
        self.accepts.dtypes = dtypes.to_vec();
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum OptionType {
    Bool,
    Int,
    Float,
    Enum,
    String,
}

/// A setting of a method. The engine checks the value of a request against it and fills in the
/// default.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct OptionSpec {
    pub key: String,
    #[serde(rename = "type")]
    pub kind: OptionType,
    pub default: Value,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub default_by_profile: BTreeMap<Profile, Value>,
    pub advanced: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    pub label_id: String,
    pub label_en: String,
}

impl OptionSpec {
    fn new(key: &str, kind: OptionType, default: Value, label_id: &str, label_en: &str) -> Self {
        Self {
            key: key.to_string(),
            kind,
            default,
            default_by_profile: BTreeMap::new(),
            advanced: false,
            choices: Vec::new(),
            min: None,
            max: None,
            label_id: label_id.to_string(),
            label_en: label_en.to_string(),
        }
    }

    pub fn boolean(key: &str, label_id: &str, label_en: &str, default: bool) -> Self {
        Self::new(key, OptionType::Bool, default.into(), label_id, label_en)
    }

    pub fn integer(key: &str, label_id: &str, label_en: &str, default: i64) -> Self {
        Self::new(key, OptionType::Int, default.into(), label_id, label_en)
    }

    pub fn float(key: &str, label_id: &str, label_en: &str, default: f64) -> Self {
        Self::new(key, OptionType::Float, default.into(), label_id, label_en)
    }

    pub fn choice(
        key: &str,
        label_id: &str,
        label_en: &str,
        choices: &[&str],
        default: &str,
    ) -> Self {
        let mut option = Self::new(key, OptionType::Enum, default.into(), label_id, label_en);
        option.choices = choices.iter().map(|choice| choice.to_string()).collect();
        option
    }

    pub fn text(key: &str, label_id: &str, label_en: &str, default: &str) -> Self {
        Self::new(key, OptionType::String, default.into(), label_id, label_en)
    }

    #[must_use]
    pub fn advanced(mut self) -> Self {
        self.advanced = true;
        self
    }

    /// Bounds of a number, inclusive.
    #[must_use]
    pub fn with_range(mut self, min: Option<f64>, max: Option<f64>) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// A different default under one profile.
    #[must_use]
    pub fn with_default_for(mut self, profile: Profile, value: impl Into<Value>) -> Self {
        self.default_by_profile.insert(profile, value.into());
        self
    }

    /// The value used when a request with this profile does not set the option.
    pub fn default_for(&self, profile: Profile) -> &Value {
        self.default_by_profile
            .get(&profile)
            .unwrap_or(&self.default)
    }
}

/// A source of a method. `verified` means the citation was checked against the source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Reference {
    pub id: String,
    pub citation_text: String,
    pub doi: Option<String>,
    pub url: Option<String>,
    pub why_id: String,
    pub why_en: String,
    pub verified: bool,
}

impl Reference {
    /// An unverified citation without DOI or URL.
    pub fn new(id: &str, citation_text: &str, why_id: &str, why_en: &str) -> Self {
        Self {
            id: id.to_string(),
            citation_text: citation_text.to_string(),
            doi: None,
            url: None,
            why_id: why_id.to_string(),
            why_en: why_en.to_string(),
            verified: false,
        }
    }

    #[must_use]
    pub fn with_doi(mut self, doi: &str) -> Self {
        self.doi = Some(doi.to_string());
        self
    }

    #[must_use]
    pub fn with_url(mut self, url: &str) -> Self {
        self.url = Some(url.to_string());
        self
    }

    #[must_use]
    pub fn verified(mut self) -> Self {
        self.verified = true;
        self
    }
}

/// The strongest kind of evidence behind a method (master prompt D.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum VerificationLevel {
    Certified,
    Published,
    ReferenceImpl,
    PropertyOnly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Verification {
    pub level: VerificationLevel,
    pub sources: Vec<String>,
}

/// One entry of the catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct MethodDescriptor {
    pub id: String,
    pub tier: Tier,
    pub family: String,
    pub priority: Priority,
    pub title_id: String,
    pub title_en: String,
    pub description_id: String,
    pub description_en: String,
    pub status: MethodStatus,
    pub profiles_supported: Vec<Profile>,
    pub slots: Vec<Slot>,
    pub options: Vec<OptionSpec>,
    pub references: Vec<Reference>,
    pub supports_canvas: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<Verification>,
}

impl MethodDescriptor {
    /// An implemented method with the neutral profile and no slots yet. The engine takes `tier`,
    /// `family` and `priority` of the catalog from the method registry.
    pub fn new(id: &str, title_id: &str, title_en: &str) -> Self {
        Self {
            id: id.to_string(),
            tier: Tier::of(id).unwrap_or(Tier::General),
            family: id.split('.').nth(1).unwrap_or_default().to_string(),
            priority: Priority::P3,
            title_id: title_id.to_string(),
            title_en: title_en.to_string(),
            description_id: String::new(),
            description_en: String::new(),
            status: MethodStatus::Implemented,
            profiles_supported: vec![Profile::Neutral],
            slots: Vec::new(),
            options: Vec::new(),
            references: Vec::new(),
            supports_canvas: false,
            verification: None,
        }
    }

    #[must_use]
    pub fn with_description(mut self, description_id: &str, description_en: &str) -> Self {
        self.description_id = description_id.to_string();
        self.description_en = description_en.to_string();
        self
    }

    #[must_use]
    pub fn with_profiles(mut self, profiles: &[Profile]) -> Self {
        self.profiles_supported = profiles.to_vec();
        self
    }

    #[must_use]
    pub fn with_slot(mut self, slot: Slot) -> Self {
        self.slots.push(slot);
        self
    }

    #[must_use]
    pub fn with_option(mut self, option: OptionSpec) -> Self {
        self.options.push(option);
        self
    }

    #[must_use]
    pub fn with_reference(mut self, reference: Reference) -> Self {
        self.references.push(reference);
        self
    }

    #[must_use]
    pub fn with_verification(mut self, level: VerificationLevel, sources: &[&str]) -> Self {
        let sources = sources.iter().map(|source| source.to_string()).collect();
        self.verification = Some(Verification { level, sources });
        self
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_descriptor_has_the_shape_of_the_catalog() {
        let descriptor = MethodDescriptor::new("general.ttest.welch", "Uji t Welch", "Welch test")
            .with_slot(Slot::new("y", "Variabel", "Variable").with_measures(&[Measure::Scale]))
            .with_option(
                OptionSpec::float("level", "Taraf", "Level", 0.95)
                    .with_default_for(Profile::Eviews, 0.9),
            );
        let value = serde_json::to_value(&descriptor).expect("serialises");
        assert_eq!(value["tier"], "general");
        assert_eq!(value["family"], "ttest");
        assert_eq!(value["status"], "implemented");
        assert_eq!(
            value["slots"][0],
            json!({
                "key": "y", "label_id": "Variabel", "label_en": "Variable",
                "accepts": {"measures": ["scale"], "dtypes": []},
                "min": 1, "max": 1, "required": true
            })
        );
        assert_eq!(value["options"][0]["type"], "float");
        assert_eq!(
            value["options"][0]["default_by_profile"],
            json!({"eviews": 0.9})
        );
        assert!(value.get("verification").is_none());
        assert_eq!(
            descriptor.options[0].default_for(Profile::Eviews),
            &json!(0.9)
        );
        assert_eq!(
            descriptor.options[0].default_for(Profile::Spss),
            &json!(0.95)
        );
    }
}
