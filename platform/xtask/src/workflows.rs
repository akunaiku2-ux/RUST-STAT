//! Rules for YAML under `.github/` (master prompt A.14.2, D.3 and A.16).

use std::path::{Path, PathBuf};

use yaml_rust2::{Yaml, YamlLoader};

use crate::report::{Finding, Level};

/// Parses every YAML file under `.github/` and applies the workflow rules to workflows.
pub fn lint(root: &Path) -> Vec<Finding> {
    let mut files = Vec::new();
    collect_yaml(&root.join(".github"), &mut files);
    files.sort();
    let mut findings = Vec::new();
    for path in files {
        let name = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string()
            .replace('\\', "/");
        match std::fs::read_to_string(&path) {
            Ok(text) => lint_file(&name, &text, &mut findings),
            Err(error) => findings.push(finding(&name, format!("cannot read: {error}"))),
        }
    }
    findings
}

fn collect_yaml(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_yaml(&path, files);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("yml" | "yaml")
        ) {
            files.push(path);
        }
    }
}

fn finding(file: &str, message: String) -> Finding {
    Finding {
        level: Level::Error,
        tool: "workflows",
        code: None,
        message,
        file: Some(file.to_string()),
        line: None,
    }
}

fn lint_file(name: &str, text: &str, findings: &mut Vec<Finding>) {
    let docs = match YamlLoader::load_from_str(text) {
        Ok(docs) => docs,
        Err(error) => {
            findings.push(finding(name, format!("invalid YAML: {error}")));
            return;
        }
    };
    if !name.starts_with(".github/workflows/") {
        return;
    }
    let [doc] = docs.as_slice() else {
        findings.push(finding(name, "expected exactly one document".to_string()));
        return;
    };
    lint_workflow(doc, &mut |message| findings.push(finding(name, message)));
}

fn lint_workflow(doc: &Yaml, report: &mut dyn FnMut(String)) {
    if doc["name"].as_str().is_none() {
        report("missing `name`".to_string());
    }
    lint_triggers(&doc["on"], report);
    if doc["concurrency"]["group"].as_str().is_none() {
        report("missing `concurrency.group`".to_string());
    }
    let permissions = &doc["permissions"];
    if permissions.is_badvalue() {
        report("missing top-level `permissions`".to_string());
    } else if permissions.as_str() == Some("write-all") {
        report("`permissions: write-all` is forbidden".to_string());
    }
    let Some(jobs) = doc["jobs"].as_hash() else {
        report("missing `jobs`".to_string());
        return;
    };
    for (id, job) in jobs.iter() {
        lint_job(id.as_str().unwrap_or("?"), job, report);
    }
}

fn lint_triggers(on: &Yaml, report: &mut dyn FnMut(String)) {
    let Some(events) = on.as_hash() else {
        report("`on` must be a mapping of events".to_string());
        return;
    };
    let has = |event: &str| events.iter().any(|(key, _)| key.as_str() == Some(event));
    if has("pull_request_target") {
        report("`pull_request_target` is forbidden".to_string());
    }
    if has("pull_request") {
        if !only_main(&on["pull_request"]["branches"]) {
            report("`pull_request.branches` must be [main]".to_string());
        }
        if !has("workflow_dispatch") {
            report("pull request workflows need `workflow_dispatch`".to_string());
        }
    }
    if has("push") {
        let push = &on["push"];
        let tags_only = !push["tags"].is_badvalue() && push["branches"].is_badvalue();
        if !tags_only && !only_main(&push["branches"]) {
            report("`push.branches` must be [main]".to_string());
        }
    }
}

fn only_main(branches: &Yaml) -> bool {
    branches
        .as_vec()
        .is_some_and(|list| list.len() == 1 && list[0].as_str() == Some("main"))
}

fn lint_job(id: &str, job: &Yaml, report: &mut dyn FnMut(String)) {
    if job["runs-on"].is_badvalue() {
        report(format!("job `{id}`: missing `runs-on`"));
    }
    let timeout = job["timeout-minutes"].as_i64();
    if !timeout.is_some_and(|minutes| (1..=360).contains(&minutes)) {
        report(format!("job `{id}`: `timeout-minutes` must be 1 to 360"));
    }
    let Some(steps) = job["steps"].as_vec() else {
        report(format!("job `{id}`: missing `steps`"));
        return;
    };
    for (index, step) in steps.iter().enumerate() {
        let context = format!("job `{id}` step {}", index + 1);
        match (step["run"].as_str(), step["uses"].as_str()) {
            (Some(run), None) => {
                if !is_xtask_call(run) {
                    report(format!(
                        "{context}: `run` must be a single `cargo xtask` call"
                    ));
                }
            }
            (None, Some(uses)) => {
                if let Some(problem) = unpinned(uses) {
                    report(format!("{context}: {problem}"));
                }
            }
            _ => report(format!("{context}: needs exactly one of `run` or `uses`")),
        }
    }
}

/// A `run` step must be one `cargo xtask` command without shell operators or expressions.
pub fn is_xtask_call(run: &str) -> bool {
    let run = run.trim_end_matches('\n');
    run.starts_with("cargo xtask ")
        && !run.contains(['\n', ';', '|', '&', '<', '>', '`'])
        && !run.contains("$(")
        && !run.contains("${{")
}

/// GitHub-owned actions may use a major tag; every other action needs a commit SHA.
fn unpinned(uses: &str) -> Option<String> {
    if uses.starts_with("./") {
        return None;
    }
    let Some((action, reference)) = uses.split_once('@') else {
        return Some(format!("`{uses}` is not pinned"));
    };
    let is_sha = reference.len() == 40 && reference.chars().all(|c| c.is_ascii_hexdigit());
    let owner = action.split('/').next().unwrap_or_default();
    let is_major_tag = matches!(owner, "actions" | "github")
        && reference
            .strip_prefix('v')
            .is_some_and(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()));
    if is_sha || is_major_tag {
        None
    } else {
        Some(format!("`{uses}` must be pinned to a commit SHA"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(text: &str) -> Vec<String> {
        let mut findings = Vec::new();
        lint_file(".github/workflows/x.yml", text, &mut findings);
        findings.into_iter().map(|f| f.message).collect()
    }

    const GOOD: &str = r#"
name: ci
on:
  push:
    branches: [main]
    paths: &paths ["a/**"]
  pull_request:
    branches: [main]
    paths: *paths
  workflow_dispatch:
concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-latest
    timeout-minutes: 10
    steps:
      - uses: actions/checkout@v7
      - uses: owner/tool@3f76200202540b8520e0c156f4476e06c333d410
      - run: cargo xtask ci fast
"#;

    #[test]
    fn accepts_a_conforming_workflow() {
        assert_eq!(problems(GOOD), Vec::<String>::new());
    }

    #[test]
    fn rejects_shell_logic_unpinned_actions_and_missing_limits() {
        let bad = r#"
name: bad
on:
  push:
    branches: [main, dev]
  pull_request:
    branches: [main]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: owner/tool@v1
      - run: cargo build && echo done
"#;
        let found = problems(bad);
        for expected in [
            "`push.branches`",
            "`workflow_dispatch`",
            "`concurrency.group`",
            "`permissions`",
            "`timeout-minutes`",
            "pinned to a commit SHA",
            "single `cargo xtask` call",
        ] {
            assert!(
                found.iter().any(|m| m.contains(expected)),
                "missing {expected} in {found:?}"
            );
        }
    }

    #[test]
    fn reports_invalid_yaml() {
        assert!(problems("a: [1, 2")[0].starts_with("invalid YAML"));
    }
}
