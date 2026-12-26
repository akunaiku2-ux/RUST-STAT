//! Derived schemas must retain the serde contract in both API directions (P-008).

use schemars::{JsonSchema, SchemaSettings};
use serde_json::Value;
use stat_contract::{
    Catalog, DatasetInfo, EngineError, Issue, MethodRequest, MethodResult, Reference, RowsWindow,
    SemModel, ValidationReport,
};

fn schema<T: JsonSchema>(serialize: bool) -> Value {
    let settings = SchemaSettings::draft2020_12();
    let settings = if serialize {
        settings.for_serialize()
    } else {
        settings.for_deserialize()
    };
    serde_json::to_value(
        settings
            .into_generator()
            .into_root_schema_for::<T>(),
    )
    .expect("schema serialises")
}

fn required(schema: &Value) -> Vec<&str> {
    schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

#[test]
fn contract_roots_generate_draft_2020_12() {
    let roots = [
        ("DatasetInfo", schema::<DatasetInfo>(true)),
        ("RowsWindow", schema::<RowsWindow>(true)),
        ("MethodRequest", schema::<MethodRequest>(false)),
        ("SemModel", schema::<SemModel>(false)),
        ("MethodResult", schema::<MethodResult>(true)),
        ("Catalog", schema::<Catalog>(true)),
        ("ValidationReport", schema::<ValidationReport>(true)),
        ("EngineError", schema::<EngineError>(true)),
    ];
    for (name, schema) in roots {
        assert!(schema.is_object(), "{name}");
        assert_eq!(
            schema["$schema"].as_str(),
            Some("https://json-schema.org/draft/2020-12/schema"),
            "{name}"
        );
    }
}

#[test]
fn request_required_fields_follow_serde_contract() {
    let input = schema::<MethodRequest>(false);
    let input_required = required(&input);
    for key in ["contract", "method_id", "dataset_id"] {
        assert!(input_required.contains(&key), "input requires {key}");
    }
    for key in ["profile", "roles", "options", "seed", "model", "spatial"] {
        assert!(!input_required.contains(&key), "input omit {key}");
    }

    let output = schema::<MethodRequest>(true);
    let output_required = required(&output);
    for key in [
        "contract",
        "method_id",
        "dataset_id",
        "profile",
        "roles",
        "options",
        "seed",
    ] {
        assert!(output_required.contains(&key), "output requires {key}");
    }
    for key in ["model", "spatial"] {
        assert!(!output_required.contains(&key), "output may omit {key}");
    }
}

#[test]
fn output_schema_preserves_explicit_null_and_defaulted_fields() {
    for (input, output, keys) in [
        (
            schema::<DatasetInfo>(false),
            schema::<DatasetInfo>(true),
            &["weight_col"][..],
        ),
        (
            schema::<Issue>(false),
            schema::<Issue>(true),
            &["slot", "column", "fix"][..],
        ),
        (
            schema::<Reference>(false),
            schema::<Reference>(true),
            &["doi", "url"][..],
        ),
        (
            schema::<EngineError>(false),
            schema::<EngineError>(true),
            &["suggested_actions", "details", "technical"][..],
        ),
    ] {
        let input_required = required(&input);
        let output_required = required(&output);
        for key in keys {
            assert!(!input_required.contains(key), "input may omit {key}");
            assert!(output_required.contains(key), "output requires {key}");
        }
    }
}

#[test]
fn serde_renames_and_shared_definitions_are_retained() {
    let catalog = serde_json::to_string(&schema::<Catalog>(true)).expect("catalog schema");
    for spelling in [
        "\"general\"",
        "\"reference_impl\"",
        "\"property_only\"",
        "\"P1\"",
    ] {
        assert!(catalog.contains(spelling), "catalog contains {spelling}");
    }

    let result = serde_json::to_string(&schema::<MethodResult>(true)).expect("result schema");
    for spelling in [
        "\"table\"",
        "\"chart\"",
        "\"model_result\"",
        "\"event_study\"",
    ] {
        assert!(result.contains(spelling), "result contains {spelling}");
    }
    assert!(result.contains("#/$defs/"));

    let request = serde_json::to_string(&schema::<MethodRequest>(false)).expect("request schema");
    for spelling in [
        "\"smartpls\"",
        "\"repeated_indicators\"",
        "\"two_stage\"",
        "\"contiguity\"",
    ] {
        assert!(request.contains(spelling), "request contains {spelling}");
    }
}
