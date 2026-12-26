//! Derived JSON Schemas and fixtures for the A.7.3–A.7.6 contract (P-008).
//!
//! `cargo xtask schemas` regenerates every artifact from `stat-contract`.
//! `cargo xtask schemas-check` always compares the committed bytes with a fresh
//! derivation, validates each schema against its metaschema, and checks both
//! JSON Schema and serde acceptance/rejection of the fixtures.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Instant;

use boon::{CompileError, Compiler, Draft, SchemaIndex, Schemas, UrlLoader};
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use stat_contract::{
    Axis, CONTRACT_VERSION, Catalog, Chart, ChartKind, ColumnInfo, Construct, ConstructMode, DType,
    DatasetInfo, EngineError, ErrorCode, HigherOrder, HigherOrderApproach, Issue, Measure,
    MethodDescriptor, MethodRequest, MethodResult, MissingRule, ModelResult, Moderation,
    ModerationApproach, OptionSpec, Point, Priority, Profile, Reference, RowsWindow, Scalar,
    SemModel, Series, SeriesKind, Slot, SpatialWeights, StructuralPath, SuggestedAction, Table,
    TableColumn, Text, ValidationReport, VerificationLevel, WeightsKind, WindowColumn,
};

use crate::derived;
use crate::report::{Finding, Level, Step};

const ROOT: &str = "contracts/v1";
const FUTURE_FIELD: &str = "future_field";
const DRAFT_2020_12: &str = "https://json-schema.org/draft/2020-12/schema";

/// Refuses every resource that is not registered in memory or built into boon.
struct OfflineLoader;

impl UrlLoader for OfflineLoader {
    fn load(&self, url: &str) -> Result<Value, Box<dyn Error>> {
        Err(Box::new(std::io::Error::new(
            ErrorKind::NotFound,
            format!("external references are disabled: {url}"),
        )))
    }
}

/// One root, its direction-specific schema, and a matching pair of fixtures.
struct Contract {
    name: &'static str,
    schema: Value,
    valid: Value,
    invalid: Value,
    accept: fn(&Value) -> Result<(), String>,
    reject: fn(&Value) -> Result<(), String>,
}

#[derive(Debug)]
struct Problem {
    path: String,
    message: String,
}

struct Report {
    problems: Vec<Problem>,
    roots: usize,
    artifacts: usize,
}

#[derive(Debug)]
enum CompileFailure {
    Metaschema(String),
    Offline(String),
    Other(String),
}

impl std::fmt::Display for CompileFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Metaschema(message) | Self::Offline(message) | Self::Other(message) => {
                formatter.write_str(message)
            }
        }
    }
}

/// Writes all schemas and fixtures after validating the fresh derivation.
pub fn write(root: &Path) -> Result<(), String> {
    let contracts = contracts()?;
    let problems = validate_generated(&contracts);
    if !problems.is_empty() {
        return Err(problems
            .iter()
            .map(|problem| format!("{}: {}", problem.path, problem.message))
            .collect::<Vec<_>>()
            .join("; "));
    }
    for (path, text) in render(&contracts)? {
        derived::save(root, &path, &text)?;
    }
    Ok(())
}

/// The always-on CI step: freshness, metaschema, instance and serde checks.
pub fn step(root: &Path) -> Step {
    let start = Instant::now();
    let mut notes = Vec::new();
    let problems = match check(root) {
        Ok(report) => {
            notes.push(format!(
                "contract-schemas: {} roots and {} files; fresh bytes, Draft 2020-12 metaschema, instances and serde checked",
                report.roots, report.artifacts
            ));
            report.problems
        }
        Err(error) => vec![Problem {
            path: ROOT.to_string(),
            message: error,
        }],
    };
    let findings = problems
        .into_iter()
        .map(|problem| Finding {
            level: Level::Error,
            tool: "contract-schemas",
            code: None,
            message: problem.message,
            file: Some(problem.path),
            line: None,
        })
        .collect::<Vec<_>>();
    Step {
        name: "contract-schemas",
        command: "cargo xtask schemas-check".to_string(),
        success: findings.is_empty(),
        duration: start.elapsed(),
        findings,
        notes,
        tail: Vec::new(),
    }
}

fn schema_path(name: &str) -> String {
    format!("{ROOT}/{name}.schema.json")
}

fn valid_path(name: &str) -> String {
    format!("{ROOT}/fixtures/{name}.valid.json")
}

fn invalid_path(name: &str) -> String {
    format!("{ROOT}/fixtures/{name}.invalid.json")
}

/// Builds every root from the same serde types used by the engine.
fn contracts() -> Result<Vec<Contract>, String> {
    Ok(vec![
        contract::<DatasetInfo>("dataset-info", true, dataset_info(), |value| {
            value["n_rows"] = json!(-1);
        })?,
        contract::<RowsWindow>("rows-window", true, rows_window(), |value| {
            value["row_count"] = json!(-1);
        })?,
        contract::<MethodRequest>("method-request", false, method_request(), |value| {
            value["seed"] = json!(-1);
        })?,
        contract::<SemModel>("sem-model", false, sem_model(), |value| {
            value["layout"]["c1"]["x"] = json!("1.5");
        })?,
        contract::<MethodResult>("method-result", true, method_result(), |value| {
            value["blocks"][0]["columns"][0]["decimals"] = json!(-1);
        })?,
        contract::<ModelResult>("model-result", true, model_result(), |value| {
            value["node_stats"]["c1"]["r2"] = json!("high");
        })?,
        contract::<Catalog>("method-catalog", true, method_catalog(), |value| {
            value["methods"][0]["priority"] = json!("P4");
        })?,
        contract::<ValidationReport>("validation-report", true, validation_report(), |value| {
            value["issues"][0]["severity"] = json!("fatal");
        })?,
        contract::<Issue>("validation-issue", true, validation_issue(), |value| {
            value["severity"] = json!("fatal");
        })?,
        contract::<EngineError>("engine-error", true, engine_error(), |value| {
            value["code"] = json!("E_NOT_A_CODE");
        })?,
    ])
}

/// Derives one root and serializes a real value before applying a known-bad mutation.
fn contract<T>(
    name: &'static str,
    serialize: bool,
    value: T,
    invalidate: fn(&mut Value),
) -> Result<Contract, String>
where
    T: JsonSchema + Serialize + DeserializeOwned,
{
    let settings = schemars::generate::SchemaSettings::draft2020_12();
    let settings = if serialize {
        settings.for_serialize()
    } else {
        settings.for_deserialize()
    };
    let schema = serde_json::to_value(settings.into_generator().into_root_schema_for::<T>())
        .map_err(|error| format!("cannot serialize {name} schema: {error}"))?;
    let mut valid = serde_json::to_value(value)
        .map_err(|error| format!("cannot serialize {name} valid fixture: {error}"))?;
    // Every valid fixture probes the additive contract: unknown fields remain accepted.
    valid
        .as_object_mut()
        .ok_or_else(|| format!("{name} root is not an object"))?
        .insert(FUTURE_FIELD.to_string(), json!({"ignored": true}));
    let mut invalid = valid.clone();
    invalidate(&mut invalid);
    if invalid == valid {
        return Err(format!("{name} invalid fixture was not mutated"));
    }
    Ok(Contract {
        name,
        schema,
        valid,
        invalid,
        accept: accept::<T>,
        reject: reject::<T>,
    })
}

fn accept<T>(value: &Value) -> Result<(), String>
where
    T: Serialize + DeserializeOwned,
{
    let decoded: T = serde_json::from_value(value.clone())
        .map_err(|error| format!("serde rejected the valid fixture: {error}"))?;
    serde_json::to_value(decoded)
        .map_err(|error| format!("serde could not serialize the valid fixture: {error}"))?;
    Ok(())
}

fn reject<T>(value: &Value) -> Result<(), String>
where
    T: DeserializeOwned,
{
    if serde_json::from_value::<T>(value.clone()).is_ok() {
        Err("serde accepted the invalid fixture".to_string())
    } else {
        Ok(())
    }
}

fn render(contracts: &[Contract]) -> Result<BTreeMap<String, String>, String> {
    let mut files = BTreeMap::new();
    for contract in contracts {
        insert_json(&mut files, schema_path(contract.name), &contract.schema)?;
        insert_json(&mut files, valid_path(contract.name), &contract.valid)?;
        insert_json(&mut files, invalid_path(contract.name), &contract.invalid)?;
    }
    Ok(files)
}

fn insert_json(
    files: &mut BTreeMap<String, String>,
    path: String,
    value: &Value,
) -> Result<(), String> {
    let mut text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("cannot serialize {path}: {error}"))?;
    text.push('\n');
    if files.insert(path.clone(), text).is_some() {
        return Err(format!("duplicate generated artifact {path}"));
    }
    Ok(())
}

fn validate_generated(contracts: &[Contract]) -> Vec<Problem> {
    let mut problems = Vec::new();
    if let Err(error) = validator_probes() {
        problems.push(Problem {
            path: ROOT.to_string(),
            message: error,
        });
    }
    for contract in contracts {
        problems.extend(validate_pair(
            contract,
            &contract.schema,
            &contract.valid,
            &contract.invalid,
            "generated ",
        ));
    }
    problems
}

/// Validates one schema and both instances with independent Schema and serde implementations.
fn validate_pair(
    contract: &Contract,
    schema: &Value,
    valid: &Value,
    invalid: &Value,
    origin: &str,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    let schema_path = schema_path(contract.name);
    let valid_path = valid_path(contract.name);
    let invalid_path = invalid_path(contract.name);
    let problem = |path: String, message: String| Problem {
        path,
        message: format!("{origin}{message}"),
    };
    match compile_schema(contract.name, schema) {
        Ok((schemas, index)) => {
            if let Err(error) = schemas.validate(valid, index) {
                problems.push(problem(
                    valid_path.clone(),
                    format!("schema rejected the valid fixture: {error}"),
                ));
            }
            if schemas.validate(invalid, index).is_ok() {
                problems.push(problem(
                    invalid_path.clone(),
                    "schema accepted the invalid fixture".to_string(),
                ));
            }
        }
        Err(error) => problems.push(problem(
            schema_path,
            format!("Draft 2020-12 metaschema/compilation rejected the schema: {error}"),
        )),
    }
    if valid.get(FUTURE_FIELD).is_none() {
        problems.push(problem(
            valid_path.clone(),
            format!("additive probe `{FUTURE_FIELD}` is missing"),
        ));
    }
    if let Err(error) = (contract.accept)(valid) {
        problems.push(problem(valid_path, error));
    }
    if let Err(error) = (contract.reject)(invalid) {
        problems.push(problem(invalid_path, error));
    }
    problems
}

/// Compiles in memory; boon validates the document against the draft metaschema on this path.
fn compile_schema(name: &str, schema: &Value) -> Result<(Schemas, SchemaIndex), CompileFailure> {
    let url = format!("https://contracts.nalar.invalid/v1/{name}.schema.json");
    let mut compiler = Compiler::new();
    compiler.set_default_draft(Draft::V2020_12);
    compiler.use_loader(Box::new(OfflineLoader));
    compiler
        .add_resource(&url, schema.clone())
        .map_err(|error| CompileFailure::Other(error.to_string()))?;
    let mut schemas = Schemas::new();
    let index = compiler.compile(&url, &mut schemas).map_err(|error| {
        let message = error.to_string();
        match error {
            CompileError::ValidationError { .. } => CompileFailure::Metaschema(message),
            CompileError::LoadUrlError { src, .. }
                if src.to_string().contains("external references are disabled") =>
            {
                CompileFailure::Offline(message)
            }
            _ => CompileFailure::Other(message),
        }
    })?;
    Ok((schemas, index))
}

/// Proves that metaschema rejection and the offline loader are active, not vacuous checks.
fn validator_probes() -> Result<(), String> {
    let invalid_schema = json!({"$schema": DRAFT_2020_12, "type": 12});
    match compile_schema("metaschema-probe", &invalid_schema) {
        Err(CompileFailure::Metaschema(_)) => {}
        Err(error) => {
            return Err(format!(
                "metaschema probe failed for another reason: {error}"
            ));
        }
        Ok(_) => return Err("metaschema probe accepted `type: 12`".to_string()),
    }
    let external_ref = json!({
        "$schema": DRAFT_2020_12,
        "$ref": "https://example.invalid/external.schema.json"
    });
    match compile_schema("offline-probe", &external_ref) {
        Err(CompileFailure::Offline(_)) => {}
        Err(error) => return Err(format!("offline probe failed for another reason: {error}")),
        Ok(_) => return Err("offline probe loaded an external reference".to_string()),
    }
    Ok(())
}

/// Reads committed bytes and validates the committed values, not only fresh in-memory values.
fn check(root: &Path) -> Result<Report, String> {
    let contracts = contracts()?;
    let expected = render(&contracts)?;
    let mut problems = validate_generated(&contracts);
    let mut committed = BTreeMap::new();
    for (path, fresh) in &expected {
        match std::fs::read(root.join(path)) {
            Ok(bytes) => {
                if bytes.as_slice() != fresh.as_bytes() {
                    problems.push(Problem {
                        path: path.clone(),
                        message:
                            "differs from `cargo xtask schemas`; run autofix on the owning branch"
                                .to_string(),
                    });
                }
                match String::from_utf8(bytes) {
                    Ok(text) => {
                        committed.insert(path.clone(), text);
                    }
                    Err(error) => problems.push(Problem {
                        path: path.clone(),
                        message: format!("is not UTF-8: {error}"),
                    }),
                }
            }
            Err(error) => problems.push(Problem {
                path: path.clone(),
                message: format!("cannot read committed artifact: {error}"),
            }),
        }
    }
    let mut values = BTreeMap::new();
    for (path, text) in committed {
        match serde_json::from_str(&text) {
            Ok(value) => {
                values.insert(path, value);
            }
            Err(error) => problems.push(Problem {
                path,
                message: format!("invalid JSON: {error}"),
            }),
        }
    }
    for contract in &contracts {
        let schema_path = schema_path(contract.name);
        let valid_path = valid_path(contract.name);
        let invalid_path = invalid_path(contract.name);
        if let (Some(schema), Some(valid), Some(invalid)) = (
            values.get(&schema_path),
            values.get(&valid_path),
            values.get(&invalid_path),
        ) {
            problems.extend(validate_pair(
                contract,
                schema,
                valid,
                invalid,
                "committed ",
            ));
        }
    }
    let expected_paths = expected.keys().cloned().collect::<BTreeSet<_>>();
    for path in artifact_files(root)?.difference(&expected_paths) {
        problems.push(Problem {
            path: path.clone(),
            message: "orphan schema/fixture: add its root to the generator or remove the file"
                .to_string(),
        });
    }
    Ok(Report {
        problems,
        roots: contracts.len(),
        artifacts: expected.len(),
    })
}

/// Finds direct schema artifacts and direct fixtures so renamed roots cannot leave orphans.
fn artifact_files(root: &Path) -> Result<BTreeSet<String>, String> {
    let mut files = BTreeSet::new();
    collect_artifacts(root, &root.join(ROOT), ".schema.json", &mut files)?;
    collect_artifacts(
        root,
        &root.join(format!("{ROOT}/fixtures")),
        ".json",
        &mut files,
    )?;
    Ok(files)
}

fn collect_artifacts(
    root: &Path,
    directory: &Path,
    suffix: &str,
    files: &mut BTreeSet<String>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!("cannot list {}: {error}", directory.display()));
        }
    };
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
        let path = entry.path();
        if !path.is_file()
            || !path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().ends_with(suffix))
        {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|error| format!("cannot relativize {}: {error}", path.display()))?;
        files.insert(relative.to_string_lossy().replace('\\', "/"));
    }
    Ok(())
}

fn dataset_info() -> DatasetInfo {
    DatasetInfo {
        dataset_id: "ds-1".to_string(),
        name: "Survei kepuasan".to_string(),
        n_rows: 3,
        n_cols: 2,
        revision: 7,
        can_undo: true,
        can_redo: false,
        filter_active: false,
        weight_col: Some("weight".to_string()),
        split_cols: vec!["group".to_string()],
        columns: vec![
            ColumnInfo {
                index: 0,
                name: "score".to_string(),
                label: Some("Skor".to_string()),
                dtype: DType::F64,
                measure: Measure::Scale,
                value_labels: BTreeMap::from([("1".to_string(), "Rendah".to_string())]),
                user_missing: vec![
                    MissingRule::Value(Scalar::Number(-9.0)),
                    MissingRule::Range { lo: -8.0, hi: -1.0 },
                ],
                n_missing: 1,
            },
            ColumnInfo {
                index: 1,
                name: "group".to_string(),
                label: None,
                dtype: DType::Str,
                measure: Measure::Nominal,
                value_labels: BTreeMap::new(),
                user_missing: vec![MissingRule::Value(Scalar::Text("NA".to_string()))],
                n_missing: 1,
            },
        ],
    }
}

fn rows_window() -> RowsWindow {
    RowsWindow {
        dataset_id: "ds-1".to_string(),
        revision: 7,
        offset: 0,
        row_count: 3,
        columns: vec![
            WindowColumn {
                index: 0,
                name: "score".to_string(),
                values: vec![json!(1.5), Value::Null, json!(3.25)],
                user_missing_flags: vec![false, true, false],
            },
            WindowColumn {
                index: 1,
                name: "group".to_string(),
                values: vec![json!("A"), json!("B"), Value::Null],
                user_missing_flags: vec![false, false, true],
            },
        ],
    }
}

fn sem_model() -> SemModel {
    let mut model = SemModel::default();
    model.constructs.push(
        Construct::new("c1", "Trust", ConstructMode::Reflective).with_indicators(&["t1", "t2"]),
    );
    model.constructs.push(
        Construct::new("c2", "Loyalty", ConstructMode::Composite)
            .with_indicators(&["l1", "l2"])
            .with_higher_order(HigherOrder::new(&["c1"], HigherOrderApproach::TwoStage)),
    );
    model.constructs.push(
        Construct::new("c3", "Satisfaction", ConstructMode::Formative)
            .with_indicators(&["s1", "s2"]),
    );
    model.paths.push(StructuralPath::new("c1", "c2"));
    model.paths.push(StructuralPath::new("c2", "c3"));
    model.moderations.push(Moderation::new(
        "c3",
        "c1",
        "c2",
        ModerationApproach::Product,
    ));
    model
        .layout
        .insert("c1".to_string(), Point { x: 1.5, y: 2.0 });
    model
        .layout
        .insert("c2".to_string(), Point { x: 4.0, y: 2.0 });
    model
        .layout
        .insert("c3".to_string(), Point { x: 7.0, y: 2.0 });
    model
}

fn method_request() -> MethodRequest {
    MethodRequest::new("sem.pls.path", "ds-1")
        .with_profile(Profile::Smartpls)
        .with_role("indicators", &["t1", "t2"])
        .with_option("level", 0.95)
        .with_option("max_iterations", 500)
        .with_seed(42)
        .with_model(sem_model())
        .with_spatial(SpatialWeights::new(WeightsKind::Knn).with_parameter("k", 5))
}

fn model_result() -> ModelResult {
    let mut model = ModelResult::new("model-1");
    model.node_stats.insert(
        "c1".to_string(),
        BTreeMap::from([("r2".to_string(), Some(0.75)), ("q2".to_string(), None)]),
    );
    model.edge_stats.insert(
        "c1->c2".to_string(),
        BTreeMap::from([
            ("beta".to_string(), Some(0.4)),
            ("se".to_string(), Some(0.1)),
            ("p".to_string(), Some(0.001)),
        ]),
    );
    model
        .flags
        .insert("notes".to_string(), json!(["Interpret with care."]));
    model.text_id.insert(
        "/flags/notes/0".to_string(),
        "Interpretasi dengan hati-hati.".to_string(),
    );
    model
}

fn reference() -> Reference {
    Reference::new(
        "ref-1",
        "Example verified methodological reference.",
        "Alasan metodologis.",
        "Methodological reason.",
    )
    .with_doi("10.1000/example")
    .with_url("https://doi.org/10.1000/example")
    .verified()
}

fn method_result() -> MethodResult {
    let mut result = MethodResult::new();
    result.contract = CONTRACT_VERSION.to_string();
    result.method_id = "sem.pls.path".to_string();
    result.profile = Profile::Smartpls;
    result.seed = 42;
    result.engine_version = "0.1.0".to_string();
    result
        .options_effective
        .insert("level".to_string(), json!(0.95));
    result.warn("W_SMALL_SAMPLE", "Sampel kecil.", "Small sample.");

    let mut table = Table::new("table-1", "Summary")
        .with_column(TableColumn::text("group", "Group"))
        .with_column(TableColumn::num("mean", "Mean", 3).with_bounded(true));
    table.rows = vec![vec![json!("A"), json!(0.75)], vec![json!("B"), Value::Null]];
    table.notes = vec!["Null denotes a non-finite value.".to_string()];
    table
        .text_id
        .insert("/title".to_string(), "Ringkasan".to_string());
    result.push(table);

    let mut chart = Chart::new("chart-1", ChartKind::Forecast, "Forecast");
    chart.x_axis = Axis::new("Period");
    chart.y_axis = Axis::new("Value");
    let mut series = Series::new("Actual", SeriesKind::Line);
    series.x = vec![json!("2026-01"), json!("2026-02")];
    series.y = vec![Some(1.0), None];
    series.lo = vec![Some(0.5), None];
    series.hi = vec![Some(1.5), None];
    chart.series.push(series);
    chart
        .annotations
        .push(json!({"type": "note", "text": "Forecast"}));
    chart
        .text_id
        .insert("/title".to_string(), "Peramalan".to_string());
    result.push(chart);

    let mut text = Text::new("text-1", "The model converged.");
    text.text_id.insert(
        "/markdown".to_string(),
        "Model mencapai konvergensi.".to_string(),
    );
    result.push(text);
    result.push(model_result());
    result.references.push(reference());
    result
}

fn method_catalog() -> Catalog {
    let slot = Slot::new("y", "Variabel dependen", "Dependent variable")
        .with_count(1, Some(2))
        .with_measures(&[Measure::Scale])
        .with_dtypes(&[DType::F64, DType::I64]);
    let mut descriptor = MethodDescriptor::new("general.ttest.welch", "Uji t Welch", "Welch test")
        .with_description("Membandingkan dua rata-rata.", "Compares two means.")
        .with_profiles(&[Profile::Neutral, Profile::Spss, Profile::Eviews])
        .with_slot(slot)
        .with_option(
            OptionSpec::float("level", "Taraf", "Level", 0.95)
                .with_range(Some(0.5), Some(0.999))
                .with_default_for(Profile::Eviews, 0.9)
                .advanced(),
        )
        .with_option(OptionSpec::choice(
            "alternative",
            "Alternatif",
            "Alternative",
            &["two_sided", "greater", "less"],
            "two_sided",
        ))
        .with_reference(reference())
        .with_verification(VerificationLevel::Published, &["10.1000/example"]);
    descriptor.priority = Priority::P1;
    descriptor.supports_canvas = true;
    Catalog {
        contract: CONTRACT_VERSION.to_string(),
        methods: vec![descriptor],
    }
}

fn validation_issue() -> Issue {
    Issue::warning(
        "W_TIES",
        "Ada nilai yang sama.".to_string(),
        "There are tied values.".to_string(),
    )
    .with_slot("y")
    .with_column("score")
    .with_fix(
        SuggestedAction::new("drop_ties", "Hapus nilai sama", "Drop tied values")
            .with_payload(json!({"column": "score"})),
    )
}

fn validation_report() -> ValidationReport {
    let mut report = ValidationReport::new();
    report.push(validation_issue());
    report.push(Issue::info(
        "I_SAMPLE",
        "Periksa ukuran sampel.".to_string(),
        "Check the sample size.".to_string(),
    ));
    report
}

fn engine_error() -> EngineError {
    EngineError::new(
        ErrorCode::InvalidRequest,
        "Permintaan tidak valid: seed harus berupa bilangan bulat tak negatif.",
        "Invalid request: seed must be a non-negative integer.",
    )
    .with_action(
        SuggestedAction::new("fix_seed", "Perbaiki seed", "Fix the seed")
            .with_payload(json!({"field": "seed", "value": 0})),
    )
    .with_detail("field", "seed")
    .with_technical("serde rejected a negative u64 seed")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_contracts_are_deterministic_and_valid() {
        let first = contracts().expect("contracts");
        let second = contracts().expect("contracts");
        assert_eq!(first.len(), 10);
        assert_eq!(
            render(&first).expect("first render"),
            render(&second).expect("second render")
        );
        let problems = validate_generated(&first);
        assert!(problems.is_empty(), "{problems:?}");
        let result = first
            .iter()
            .find(|contract| contract.name == "method-result")
            .expect("method result");
        assert!(
            result.valid["blocks"]
                .as_array()
                .expect("blocks")
                .iter()
                .any(|block| block["type"] == "model_result")
        );
        let error = first
            .iter()
            .find(|contract| contract.name == "engine-error")
            .expect("engine error");
        assert_ne!(error.valid["message_id"], error.valid["message_en"]);
        assert!(
            !error.valid["message_id"]
                .as_str()
                .unwrap_or_default()
                .is_empty()
        );
        assert!(
            !error.valid["message_en"]
                .as_str()
                .unwrap_or_default()
                .is_empty()
        );
    }

    #[test]
    fn check_detects_changed_missing_and_orphan_artifacts() {
        let root = std::env::temp_dir().join(format!("xtask-schema-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write(&root).expect("write fixtures");
        let report = check(&root).expect("initial check");
        assert!(report.problems.is_empty(), "{:?}", report.problems);

        let fixture = root.join(valid_path("dataset-info"));
        let mut value: Value =
            serde_json::from_str(&std::fs::read_to_string(&fixture).expect("read valid fixture"))
                .expect("parse valid fixture");
        value["n_rows"] = json!(99);
        std::fs::write(
            &fixture,
            serde_json::to_string_pretty(&value).expect("JSON") + "\n",
        )
        .expect("mutate fixture");
        let report = check(&root).expect("drift check");
        assert!(report.problems.iter().any(|problem| {
            problem.path == valid_path("dataset-info") && problem.message.contains("differs")
        }));

        write(&root).expect("restore fixtures");
        std::fs::remove_file(root.join(schema_path("rows-window"))).expect("remove schema");
        let report = check(&root).expect("missing check");
        assert!(
            report
                .problems
                .iter()
                .any(|problem| problem.path == schema_path("rows-window"))
        );

        write(&root).expect("restore schema");
        let orphan = root.join(format!("{ROOT}/orphan.schema.json"));
        std::fs::write(&orphan, "{}\n").expect("write orphan");
        let report = check(&root).expect("orphan check");
        assert!(
            report
                .problems
                .iter()
                .any(|problem| problem.message.contains("orphan"))
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
