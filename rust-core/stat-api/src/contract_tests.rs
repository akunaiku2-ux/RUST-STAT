//! Contract tests of the surface. A test-only method stands in for the methods of AGEN-2.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use stat_contract::{
    Block, Catalog, EngineError, EngineInfo, ErrorCode, Issue, JobState, JobStatus, Measure,
    MethodDescriptor, MethodRequest, MethodResult, MethodStatus, OptionSpec, Priority, Profile,
    Slot, Table, TableColumn, Tier, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_data::testing::DatasetBuilder;

use crate::catalog::{self, Entry};
use crate::engine::{self, Engine};
use crate::{BridgeError, Job, Session, validate};

const ECHO: &str = "general.test.echo";

/// Not a statistical method: it counts the values of the chosen variables, or waits, fails or
/// panics when asked to.
struct Echo;

impl Method for Echo {
    fn descriptor(&self) -> MethodDescriptor {
        let values = Slot::new("values", "Nilai", "Values")
            .with_count(1, Some(2))
            .with_measures(&[Measure::Scale]);
        let choices = ["count", "wait", "fail", "panic"];
        let action = OptionSpec::choice("action", "Aksi", "Action", &choices, "count");
        let digits = OptionSpec::integer("digits", "Desimal", "Digits", 2)
            .with_range(Some(0.0), Some(6.0))
            .with_default_for(Profile::Spss, 3);
        MethodDescriptor::new(ECHO, "Gema", "Echo")
            .with_description("Hanya untuk tes.", "For tests only.")
            .with_slot(values)
            .with_option(action)
            .with_option(digits)
            .with_profiles(&[Profile::Neutral, Profile::Spss])
            .with_verification(VerificationLevel::PropertyOnly, &[])
    }

    fn validate(&self, cx: &ValidateCx<'_>, _request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        if cx.data.n_rows() < 4 {
            report.push(Issue::warning("W_FEW_ROWS", "Baris sedikit.", "Few rows."));
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        match request.option_str("action") {
            Some("panic") => panic!("echo was asked to panic"),
            Some("fail") => Err(EngineError::new(
                ErrorCode::NoConvergence,
                "Tidak konvergen.",
                "Did not converge.",
            )),
            Some("wait") => loop {
                cx.progress(10, "waiting");
                cx.check_cancelled()?;
                thread::sleep(Duration::from_millis(10));
            },
            _ => {
                let mut table = Table::new("counts", "Counts")
                    .with_column(TableColumn::text("name", "Name"))
                    .with_column(TableColumn::int("n", "N"))
                    .with_column(TableColumn::int("seed", "Seed"));
                for name in request.role("values") {
                    let column = cx
                        .data
                        .column(name)
                        .ok_or_else(|| EngineError::internal("no column"))?;
                    let n = column.len() - column.n_missing();
                    table
                        .rows
                        .push(vec![json!(name), json!(n), json!(cx.rng_seed)]);
                }
                let mut result = MethodResult::new();
                result.push(table);
                Ok(result)
            }
        }
    }
}

/// An engine with the registry and `Echo`, independent of the methods of `stat-methods`.
fn engine() -> Arc<Engine> {
    let mut registry = catalog::registry().expect("the embedded registry");
    registry.push(Entry {
        id: ECHO.to_string(),
        priority: Priority::P1,
    });
    let mut methods = MethodRegistry::new();
    methods.register(Echo);
    Arc::new(Engine::new(&registry, methods))
}

/// A session of that engine with a dataset of three rows.
fn session() -> (Session, String) {
    let session = Session::new(Ok(engine()));
    let data = DatasetBuilder::new()
        .numeric("x", &[1.0, 2.0, f64::NAN])
        .numeric("y", &[4.0, 5.0, 6.0])
        .text("g", &[Some("a"), Some("b"), Some("a")])
        .build()
        .expect("consistent");
    let id = session.add_dataset(data);
    (session, id)
}

fn echo(dataset_id: &str) -> MethodRequest {
    MethodRequest::new(ECHO, dataset_id).with_role("values", &["x"])
}

fn text(request: &MethodRequest) -> String {
    serde_json::to_string(request).expect("serialises")
}

fn parse(json: &str) -> Value {
    serde_json::from_str(json).expect("JSON")
}

fn code(error: BridgeError) -> String {
    let code = parse(&error.error_json)["code"].clone();
    code.as_str().expect("a code").to_string()
}

fn report(session: &Session, request: &MethodRequest) -> ValidationReport {
    let answer = session.validate_request(&text(request)).expect("a report");
    serde_json::from_str(&answer).expect("a report")
}

/// Polls until the job ends.
fn finish(job: &Job) -> JobStatus {
    let start = Instant::now();
    loop {
        let status: JobStatus = serde_json::from_str(&job.poll()).expect("a status");
        if !matches!(status.state, JobState::Queued | JobState::Running) {
            return status;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "the job runs on");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_engine_lists_every_registered_id_with_its_priority() {
    let info: EngineInfo = serde_json::from_str(&crate::engine_info()).expect("engine info");
    assert_eq!(info.contract_version, "1.0");
    let listed: Catalog = serde_json::from_str(&crate::list_methods()).expect("a catalog");
    let registry = catalog::registry().expect("the embedded registry");
    assert!(registry.len() >= 882);
    let listed_ids: Vec<(&str, Priority)> = listed
        .methods
        .iter()
        .map(|method| (method.id.as_str(), method.priority))
        .collect();
    let registered: Vec<(&str, Priority)> = registry
        .iter()
        .map(|entry| (entry.id.as_str(), entry.priority))
        .collect();
    assert_eq!(listed_ids, registered);
    let split = info.methods_implemented.len() + info.methods_planned.len();
    assert_eq!(listed.methods.len(), split);
    assert_eq!(crate::list_sample_datasets(), "[]");
}

#[test]
fn a_planned_method_shows_its_priority_and_cannot_run() {
    let engine = engine();
    let id = "general.ttest.independent";
    let entry = engine.catalog().methods.iter().find(|m| m.id == id);
    let entry = entry.expect("registered");
    assert_eq!(entry.status, MethodStatus::Planned);
    assert_eq!(
        (entry.tier, entry.family.as_str()),
        (Tier::General, "ttest")
    );
    assert_eq!(entry.title_en, "Independent");
    assert!(entry.profiles_supported.is_empty());
    let (session, dataset) = session();
    let request = MethodRequest::new(id, &dataset);
    let error = session.run_method(&text(&request)).expect_err("planned");
    assert_eq!(code(error), "E_METHOD_NOT_IMPLEMENTED");
}

#[test]
fn bad_requests_are_refused_with_their_codes() {
    let (session, id) = session();
    let refusal = |json: &str| code(session.validate_request(json).expect_err("refused"));
    assert_eq!(refusal("{"), "E_INVALID_REQUEST");
    let mut other_contract = echo(&id);
    other_contract.contract = "2.0".to_string();
    assert_eq!(refusal(&text(&other_contract)), "E_INVALID_REQUEST");
    let unknown = MethodRequest::new("general.test.none", &id);
    assert_eq!(refusal(&text(&unknown)), "E_UNKNOWN_METHOD");
    assert_eq!(refusal(&text(&echo("ds-9"))), "E_DATASET_NOT_FOUND");
}

#[test]
fn the_guard_reports_every_problem_of_a_request() {
    let (session, id) = session();
    let request = MethodRequest::new(ECHO, &id)
        .with_role("values", &["g", "z"])
        .with_role("other", &["x"])
        .with_option("digits", 9)
        .with_option("extra", true)
        .with_profile(Profile::Stata);
    let found = report(&session, &request);
    assert!(!found.ok);
    assert_eq!(found.issues.len(), 6, "{:?}", found.issues);
    let mismatch = found.issues.iter().find(|i| i.code == "E_TYPE_MISMATCH");
    let mismatch = mismatch.expect("g is text");
    let place = (mismatch.slot.as_deref(), mismatch.column.as_deref());
    assert_eq!(place, (Some("values"), Some("g")));
    let error = session.run_method(&text(&request)).expect_err("refused");
    assert_eq!(code(error), "E_INVALID_REQUEST");
}

#[test]
fn a_valid_request_reaches_the_checks_of_the_method() {
    let (session, id) = session();
    let checked = report(&session, &echo(&id));
    assert!(checked.ok);
    assert_eq!(checked.issues[0].code, "W_FEW_ROWS");
    let empty = report(&session, &MethodRequest::new(ECHO, &id));
    assert_eq!(empty.issues.len(), 1);
    assert_eq!(empty.issues[0].slot.as_deref(), Some("values"));
}

#[test]
fn a_run_returns_a_stamped_result_with_defaults_filled_in() {
    let (session, id) = session();
    let request = echo(&id).with_profile(Profile::Spss).with_seed(7);
    let status = finish(&session.run_method(&text(&request)).expect("starts"));
    assert_eq!((status.state, status.progress), (JobState::Succeeded, 100));
    let result = status.result.expect("a result");
    assert_eq!(result.method_id, ECHO);
    assert_eq!(result.engine_version, engine::VERSION);
    assert_eq!((result.profile, result.seed), (Profile::Spss, 7));
    let options = Value::Object(result.options_effective.clone());
    assert_eq!(options, json!({"action": "count", "digits": 3}));
    let Block::Table(table) = &result.blocks[0] else {
        panic!("a table");
    };
    assert_eq!(table.rows, [vec![json!("x"), json!(2), json!(7)]]);
    let again = finish(&session.run_method(&text(&request)).expect("starts"));
    assert_eq!(again.result, Some(result));
}

#[test]
fn cancelling_stops_a_running_job_within_a_second() {
    let (session, id) = session();
    let request = echo(&id).with_option("action", "wait");
    let job = session.run_method(&text(&request)).expect("starts");
    thread::sleep(Duration::from_millis(50));
    assert_eq!(parse(&job.poll())["state"], "running");
    let cancelled = Instant::now();
    job.cancel();
    let status = finish(&job);
    assert!(cancelled.elapsed() < Duration::from_secs(1));
    assert_eq!(status.state, JobState::Cancelled);
    assert_eq!(status.error.expect("an error").code, ErrorCode::Cancelled);
}

#[test]
fn failures_and_panics_of_a_method_end_the_job() {
    let (session, id) = session();
    let end = |action: &str| {
        let request = echo(&id).with_option("action", action);
        finish(&session.run_method(&text(&request)).expect("starts"))
    };
    let failed = end("fail");
    assert_eq!(failed.state, JobState::Failed);
    let failure = failed.error.expect("an error");
    assert_eq!(failure.code, ErrorCode::NoConvergence);
    let panicked = end("panic");
    assert_eq!(panicked.state, JobState::Failed);
    let error = panicked.error.expect("an error");
    assert_eq!(error.code, ErrorCode::Internal);
    assert!(error.technical.contains("echo was asked to panic"));
    assert!(!BridgeError::from(error).to_string().contains("echo"));
}

#[test]
fn rows_come_as_a_window() {
    let (session, id) = session();
    let window = session.dataset_rows(&id, 1, 5, &[2, 0]).expect("rows");
    let expected = json!({
        "dataset_id": id, "revision": 0, "offset": 1, "row_count": 2,
        "columns": [
            {"index": 2, "name": "g", "values": ["b", "a"], "user_missing_flags": [false, false]},
            {"index": 0, "name": "x", "values": [2.0, null], "user_missing_flags": [false, false]}
        ]
    });
    assert_eq!(parse(&window), expected);
}

#[test]
fn operations_of_later_tasks_say_so() {
    let (session, id) = session();
    let codes = [
        session.dataset_open("a.csv", "csv", "{}"),
        session.dataset_open("a.xyz", "xyz", "{}"),
        session.load_sample_dataset("sample.clinical_experiment"),
        session.dataset_column_profile(&id, 0),
        session.dataset_apply(&id, "{}"),
        session.dataset_undo(&id),
        session.dataset_redo(&id),
        session.dataset_save(&id, "a.csv", "csv"),
        session.model_import("a.splsm", "splsm"),
        session.project_save("a.nalar", "{}"),
        session.project_open("a.nalar"),
        session.export_table("{}", "html"),
    ]
    .map(|answer| code(answer.expect_err("not yet")));
    let format = "E_FILE_FORMAT_UNSUPPORTED";
    let request = "E_INVALID_REQUEST";
    assert_eq!(
        codes,
        [
            format,
            format,
            "E_DATASET_NOT_FOUND",
            request,
            request,
            request,
            request,
            format,
            format,
            format,
            format,
            format,
        ]
    );
    let script = session.run_script("stata", "summarize", &id);
    assert_eq!(
        code(script.expect_err("not yet")),
        "E_METHOD_NOT_IMPLEMENTED"
    );
    let missing = session.dataset_apply("ds-9", "{}").expect_err("no dataset");
    assert_eq!(code(missing), "E_DATASET_NOT_FOUND");
}

/// The rules of `docs/agent/INTERFACE_METHODS.md` for descriptors.
fn assert_consistent(descriptor: &MethodDescriptor, ids: &BTreeSet<String>) {
    let id = &descriptor.id;
    assert!(ids.contains(id), "{id} is not in the method registry");
    let texts = [
        &descriptor.title_id,
        &descriptor.title_en,
        &descriptor.description_id,
        &descriptor.description_en,
    ];
    let described = texts.iter().all(|text| !text.is_empty());
    assert!(described, "{id}: titles and descriptions");
    assert!(descriptor.verification.is_some(), "{id}: verification");
    assert!(!descriptor.profiles_supported.is_empty(), "{id}: profiles");
    let slots: BTreeSet<&str> = descriptor.slots.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(slots.len(), descriptor.slots.len(), "{id}: slot keys");
    for slot in &descriptor.slots {
        let bounded = slot.max.is_none_or(|max| slot.min <= max);
        assert!(bounded, "{id}: {}", slot.key);
    }
    let options = descriptor.options.iter().map(|o| o.key.as_str());
    let options: BTreeSet<&str> = options.collect();
    assert_eq!(options.len(), descriptor.options.len(), "{id}: option keys");
    for option in &descriptor.options {
        for &profile in &descriptor.profiles_supported {
            let fits = validate::fits(option, option.default_for(profile));
            assert!(fits, "{id}: default of {}", option.key);
        }
    }
}

#[test]
fn registered_methods_are_consistent() {
    let mut methods = MethodRegistry::new();
    stat_methods::register_all(&mut methods);
    assert_eq!(methods.problems(), &[] as &[String]);
    let registry = catalog::registry().expect("the embedded registry");
    let mut ids: BTreeSet<String> = registry.into_iter().map(|entry| entry.id).collect();
    for method in methods.methods() {
        assert_consistent(&method.descriptor(), &ids);
    }
    ids.insert(ECHO.to_string());
    assert_consistent(&Echo.descriptor(), &ids);
}
