//! `cargo xtask digest <dir>`: merges the digests of the jobs of a run into `target/digest.json`
//! and one sticky pull request comment (master prompt A.3.3 point 6).

use std::path::Path;
use std::process::ExitCode;

use serde_json::{Value, json};

use crate::{ci, github};

/// First line of the comment, used to find it again.
const MARKER: &str = "<!-- xtask-ci-digest -->";
/// GitHub limits a comment to 65536 characters.
const COMMENT_LIMIT: usize = 60_000;

/// One job: its result and, when it failed, its findings.
#[derive(Debug)]
struct Job {
    name: String,
    result: String,
    lines: Vec<String>,
}

/// Where the run happens.
struct Context {
    repository: String,
    sha: String,
    pull_request: Option<u64>,
}

pub fn run(dir: &Path) -> Result<ExitCode, String> {
    let mut reports = Vec::new();
    collect(dir, &mut reports)?;
    // `${{ toJSON(needs) }}` lists every job, also one that failed before it wrote a digest.
    let needs = std::env::var("NEEDS").unwrap_or_default();
    let mut jobs = merge(&needs, &reports);
    // `ci-guard` reports its own status.
    if github::dispatched() {
        for (lane, state, description) in statuses(&jobs) {
            github::commit_status(&lane, state, &description)?;
        }
    }
    let context = Context::read();
    if let Some(guard) = context.as_ref().and_then(guard_job) {
        jobs.push(guard);
    }
    let sha = context.as_ref().map(|context| context.sha.as_str());
    let summary: Vec<Value> = jobs
        .iter()
        .map(|job| json!({"name": job.name, "result": job.result}))
        .collect();
    let file = ci::workspace_root().join("target/digest.json");
    write(
        &file,
        &json!({"sha": sha, "jobs": summary, "lanes": reports}),
    )?;
    let body = render(&jobs, sha);
    println!("{body}");
    github::append_summary(&format!("{body}\n"));
    if let Some(context) = &context
        && let Err(error) = comment(context, &body, jobs.iter().any(Job::failed))
    {
        // Pull requests from forks only get a read-only token.
        println!("cannot update the pull request comment: {error}");
    }
    Ok(ExitCode::SUCCESS)
}

fn write(file: &Path, value: &Value) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("cannot write {}: {error}", file.display());
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    std::fs::write(file, value.to_string()).map_err(failed)
}

/// Every lane digest below `dir`; a missing directory means that no job wrote one.
fn collect(dir: &Path, reports: &mut Vec<Value>) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot list {}: {error}", dir.display()))?;
        paths.push(entry.path());
    }
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect(&path, reports)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let report = serde_json::from_str(&text)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            reports.push(report);
        }
    }
    Ok(())
}

/// The jobs of the workflow with the findings of the lanes that have the same name.
fn merge(needs: &str, reports: &[Value]) -> Vec<Job> {
    let needs: Value = serde_json::from_str(needs).unwrap_or_default();
    let mut jobs: Vec<Job> = needs
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, job)| Job {
            name: name.clone(),
            result: job["result"].as_str().unwrap_or("unknown").to_string(),
            lines: Vec::new(),
        })
        .collect();
    for report in reports {
        let Some(name) = report["lane"].as_str() else {
            continue;
        };
        let passed = report["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|step| step["success"] == true);
        let lines = report["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|line| line.as_str().map(String::from))
            .collect();
        let result = if passed { "success" } else { "failure" };
        match jobs.iter_mut().find(|job| job.name == name) {
            Some(job) => job.lines = lines,
            None => jobs.push(Job {
                name: name.to_string(),
                result: result.to_string(),
                lines,
            }),
        }
    }
    jobs
}

/// Commit status (context, state, description) of every job of a dispatched run.
fn statuses(jobs: &[Job]) -> Vec<(String, &'static str, String)> {
    // A skipped Windows job counts as passed only when `ci-fast` passed; a failed one skips them.
    let fast_passed = jobs
        .iter()
        .any(|job| job.name == "ci-fast" && job.result == "success");
    jobs.iter()
        .map(|job| {
            let (state, description) = match job.result.as_str() {
                "success" => ("success", "passed"),
                "skipped" if fast_passed => ("success", "not needed: only documentation changed"),
                "skipped" => ("failure", "not run: ci-fast did not pass"),
                _ => ("failure", "failed: see the run"),
            };
            (job.name.clone(), state, description.to_string())
        })
        .collect()
}

impl Job {
    fn failed(&self) -> bool {
        self.result == "failure"
    }
}

fn render(jobs: &[Job], sha: Option<&str>) -> String {
    let verdict = if jobs.iter().any(Job::failed) {
        "FAILED"
    } else {
        "passed"
    };
    let commit = sha
        .and_then(|sha| sha.get(..7))
        .map(|sha| format!(" at `{sha}`"))
        .unwrap_or_default();
    let mut body = format!("{MARKER}\n### CI Digest: {verdict}{commit}\n\n");
    body.push_str("| Job | Result |\n|---|---|\n");
    for job in jobs {
        body.push_str(&format!("| `{}` | {} |\n", job.name, job.result));
    }
    for job in jobs.iter().filter(|job| job.failed()) {
        let lines = if job.lines.is_empty() {
            "no digest: the job stopped before xtask reported; see its annotations".to_string()
        } else {
            job.lines.join("\n")
        };
        // Tildes, because findings may quote Markdown code fences.
        body.push_str(&format!("\n**{}**\n\n~~~~text\n{lines}\n~~~~\n", job.name));
    }
    if body.chars().count() > COMMENT_LIMIT {
        body = body.chars().take(COMMENT_LIMIT).collect();
        body.push_str("\n~~~~\n\n(truncated)\n");
    }
    body
}

impl Context {
    fn read() -> Option<Self> {
        if !github::in_actions() {
            return None;
        }
        let repository = std::env::var("GITHUB_REPOSITORY").ok()?;
        let event: Value = std::env::var("GITHUB_EVENT_PATH")
            .ok()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let request = &event["pull_request"];
        let sha = request["head"]["sha"]
            .as_str()
            .map(String::from)
            .or_else(|| std::env::var("GITHUB_SHA").ok())?;
        let pull_request = request["number"].as_u64().or_else(|| {
            let request = github::open_pull_request().ok().flatten()?;
            request["number"].as_u64()
        });
        Some(Self {
            repository,
            sha,
            pull_request,
        })
    }
}

/// `ci-guard` runs in its own workflow; its latest result comes from the checks API.
fn guard_job(context: &Context) -> Option<Job> {
    let repository = &context.repository;
    let sha = &context.sha;
    let path = format!("repos/{repository}/commits/{sha}/check-runs?check_name=ci-guard");
    let response: Value = serde_json::from_str(&github::gh(&["api", &path]).ok()?).ok()?;
    let check = response["check_runs"]
        .as_array()?
        .iter()
        .filter(|check| check["conclusion"] != "cancelled")
        .max_by_key(|check| check["started_at"].as_str().unwrap_or_default().to_string())?;
    let result = check["conclusion"]
        .as_str()
        .unwrap_or("running")
        .to_string();
    let mut lines = Vec::new();
    if result == "failure" {
        let id = check["id"].as_u64()?;
        let path = format!("repos/{repository}/check-runs/{id}/annotations");
        let filter = ".[] | select((.title // \"\") | startswith(\"ci-guard digest\")) | .message";
        let messages = github::gh(&["api", &path, "--jq", filter]).unwrap_or_default();
        lines = messages.lines().map(String::from).collect();
    }
    Some(Job {
        name: "ci-guard".to_string(),
        result,
        lines,
    })
}

/// Creates or updates the one comment of the pull request; a passing run creates none.
fn comment(context: &Context, body: &str, failed: bool) -> Result<(), String> {
    let Some(number) = context.pull_request else {
        return Ok(());
    };
    let repository = &context.repository;
    let list = format!("repos/{repository}/issues/{number}/comments?per_page=100");
    let filter = format!(".[] | select(.body | startswith(\"{MARKER}\")) | .id");
    let existing = github::gh(&["api", "--paginate", &list, "--jq", &filter])?;
    let (method, path) = match existing.lines().next() {
        Some(id) => ("PATCH", format!("repos/{repository}/issues/comments/{id}")),
        None if failed => (
            "POST",
            format!("repos/{repository}/issues/{number}/comments"),
        ),
        None => return Ok(()),
    };
    let file = ci::workspace_root().join("target/digest-comment.json");
    write(&file, &json!({"body": body}))?;
    let file = file.display().to_string();
    github::gh(&["api", "--method", method, &path, "--input", &file]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(lane: &str, success: bool) -> Value {
        json!({
            "lane": lane,
            "lines": [format!("{lane}: details"), "error[E0425] a.rs:1 missing"],
            "steps": [{"success": true}, {"success": success}],
        })
    }

    #[test]
    fn reports_failures_with_their_findings() {
        let needs = r#"{
            "ci-fast": {"result": "success"},
            "ci-windows-arm64": {"result": "failure"},
            "ci-windows-x64": {"result": "failure"}
        }"#;
        let reports = [report("ci-fast", true), report("ci-windows-x64", false)];
        let jobs = merge(needs, &reports);
        let body = render(&jobs, Some("0123456789abcdef"));
        assert!(body.starts_with(MARKER), "{body}");
        for expected in [
            "### CI Digest: FAILED at `0123456`",
            "| `ci-fast` | success |",
            "**ci-windows-x64**",
            "error[E0425] a.rs:1 missing",
            "**ci-windows-arm64**",
            "no digest",
        ] {
            assert!(body.contains(expected), "{expected}: {body}");
        }
        assert!(!body.contains("ci-fast: details"), "{body}");
    }

    #[test]
    fn turns_the_jobs_of_dispatched_runs_into_commit_statuses() {
        let states = |fast: &str| {
            let  needs = format!(
                r#"{{"ci-fast": {{"result": "{fast}"}}, "ci-windows-x64": {{"result": "skipped"}}}}"#
            );
            statuses(&merge(&needs, &[]))
                .into_iter()
                .map(|(context, state, _)| format!("{context}={state}"))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            states("success"),
            ["ci-fast=success", "ci-windows-x64=success"]
        );
        assert_eq!(
            states("failure"),
            ["ci-fast=failure", "ci-windows-x64=failure"]
        );
    }

    #[test]
    fn passes_without_findings_and_stays_below_the_limit() {
        let jobs = merge("", &[report("ci-fast", true)]);
        let body = render(&jobs, None);
        assert!(body.contains("### CI Digest: passed\n"), "{body}");
        assert!(!body.contains("details"), "{body}");

        let long = Job {
            name: "ci-fast".to_string(),
            result: "failure".to_string(),
            lines: vec!["x".repeat(2 * COMMENT_LIMIT)],
        };
        let body = render(&[long], None);
        assert!(body.chars().count() < COMMENT_LIMIT + 30);
        assert!(body.ends_with("(truncated)\n"));
    }

    #[test]
    fn reads_lane_digests_from_artifact_directories() {
        let dir = std::env::temp_dir().join(format!("xtask-digest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write(
            &dir.join("digest-ci-fast/ci-fast.json"),
            &report("ci-fast", true),
        )
        .expect("write");
        write(&dir.join("notes.txt"), &json!("ignored")).expect("write");
        let mut reports = Vec::new();
        collect(&dir, &mut reports).expect("reports");
        collect(&dir.join("missing"), &mut reports).expect("missing");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(reports, [report("ci-fast", true)]);
    }
}
