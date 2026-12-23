//! `cargo xtask quality`: repository checks beyond compilation and purity (master prompt A.12,
//! D.3 and D.9).
//!
//! A finding fails the run when the pull request or push changes its file; elsewhere it is a
//! warning, so that the backlog of one agent never blocks the other. Secrets, files that do not
//! parse and changed copies of the verbatim documents fail wherever they are.

mod files;
mod secrets;
mod tools;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

pub use files::is_emoji;

use crate::derived;
use crate::git::Repo;
use crate::guard::{self, Delta};
use crate::report::{Finding, Level, Step};

/// Documents stored byte for byte, with their git blob ids (`prompt-check`). Their SHA-256
/// values are recorded in `docs/progress/JOURNAL.md`.
const VERBATIM: [(&str, &str); 2] = [
    (
        "docs/agent/MASTER_PROMPT.md",
        "fc735e7861933de8088ace8296d08315a574957e",
    ),
    (
        "docs/agent/DUAL_AGENT_PROTOCOL.md",
        "be57c39eed35ee367ea8e871828948e1a3110de5",
    ),
];

/// Findings of one check before the scope of the change is applied.
#[derive(Default)]
struct Checked {
    /// Keep their level wherever they are.
    strict: Vec<Finding>,
    /// Fail only in files that the change touches.
    scoped: Vec<Finding>,
}

fn problem(code: &str, file: Option<&str>, line: Option<u64>, message: String) -> Finding {
    Finding {
        level: Level::Error,
        tool: "quality",
        code: Some(code.to_string()),
        message,
        file: file.map(String::from),
        line,
    }
}

/// The files that the pull request or push changes.
struct Scope {
    changed: BTreeSet<String>,
    /// A removed file can break links in files that did not change.
    removed: bool,
}

impl Scope {
    fn new(delta: &Delta) -> Self {
        Self {
            changed: delta.changes.iter().map(|c| c.path.clone()).collect(),
            removed: delta.changes.iter().any(|c| c.status == 'D'),
        }
    }

    fn covers(&self, finding: &Finding) -> bool {
        let link = matches!(finding.code.as_deref(), Some("MD051" | "MD057"));
        let changed = |file: &String| self.changed.contains(file);
        (link && self.removed) || finding.file.as_ref().is_none_or(changed)
    }

    /// Findings outside the change become one warning per file and rule.
    fn apply(&self, findings: Vec<Finding>) -> Vec<Finding> {
        let (mut inside, outside): (Vec<_>, Vec<_>) =
            findings.into_iter().partition(|f| self.covers(f));
        let mut rest = BTreeMap::new();
        for finding in outside {
            let key = (finding.file.clone(), finding.code.clone());
            rest.entry(key).or_insert((finding, 0)).1 += 1;
        }
        inside.extend(rest.into_values().map(|(mut finding, count)| {
            finding.level = Level::Warning;
            finding.message = format!("{} ({count} outside this change)", finding.message);
            finding
        }));
        inside
    }
}

/// The quality steps of the guard lane.
pub fn steps(root: &Path) -> Vec<Step> {
    match prepare(root) {
        Ok((delta, tracked, frozen)) => checks(root, &delta, &tracked, &frozen),
        Err(error) => {
            let scope = Scope {
                changed: BTreeSet::new(),
                removed: false,
            };
            vec![step("quality", "cargo xtask quality", &scope, || {
                Err(error)
            })]
        }
    }
}

type Inputs = (Delta, Vec<String>, BTreeSet<String>);

/// The change of this run, the tracked files and the frozen ones among them.
fn prepare(root: &Path) -> Result<Inputs, String> {
    let delta = guard::delta(root)?;
    let listing = Repo { root }.run(&["ls-files", "-z"])?;
    let tracked: Vec<String> = listing
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(String::from)
        .collect();
    let ownership = guard::ownership(root)?;
    let frozen = tracked
        .iter()
        .filter(|path| ownership.is_frozen(path))
        .cloned()
        .collect();
    Ok((delta, tracked, frozen))
}

fn checks(root: &Path, delta: &Delta, tracked: &[String], frozen: &BTreeSet<String>) -> Vec<Step> {
    let scope = Scope::new(delta);
    let tracked: Vec<&str> = tracked.iter().map(String::as_str).collect();
    let code: Vec<&str> = tracked
        .iter()
        .copied()
        .filter(|path| {
            let extension = path.rsplit_once('.').map(|(_, extension)| extension);
            matches!(extension, Some("rs" | "toml" | "yml" | "yaml" | "json"))
        })
        .collect();
    let commits = &delta.commits;
    vec![
        step(
            "prompt-check",
            "git rev-parse HEAD:<document>",
            &scope,
            || prompt_check(root),
        ),
        step("files", "cargo xtask quality", &scope, || {
            files::check(root, &tracked, frozen, commits)
        }),
        step("secrets", "cargo xtask quality", &scope, || {
            secrets::check(root, &tracked, commits)
        }),
        step("typos", "typos --format json", &scope, || {
            tools::typos(root, &code)
        }),
        step("markdown", "rumdl check .", &scope, || tools::rumdl(root)),
        step("actionlint", "actionlint", &scope, || {
            tools::actionlint(root)
        }),
    ]
}

/// Runs one check; a check that cannot run fails wherever the change is.
fn step(
    name: &'static str,
    command: &str,
    scope: &Scope,
    check: impl FnOnce() -> Result<Checked, String>,
) -> Step {
    let start = Instant::now();
    let checked = check().unwrap_or_else(|error| Checked {
        strict: vec![problem(name, None, None, error)],
        scoped: Vec::new(),
    });
    let mut findings = checked.strict;
    findings.extend(scope.apply(checked.scoped));
    Step {
        name,
        command: command.to_string(),
        success: findings.iter().all(|f| f.level != Level::Error),
        duration: start.elapsed(),
        findings,
        notes: Vec::new(),
        tail: Vec::new(),
    }
}

/// The verbatim documents still match their recorded copies (an `owner-update` changes both),
/// and the charter is still part A of the prompt.
fn prompt_check(root: &Path) -> Result<Checked, String> {
    let repo = Repo { root };
    let mut checked = Checked::default();
    for (path, blob) in VERBATIM {
        let found = repo.run(&["rev-parse", &format!("HEAD:{path}")])?;
        if found.trim() != blob {
            let message = format!("differs from the recorded copy (blob {blob})");
            checked
                .strict
                .push(problem("prompt-check", Some(path), None, message));
        }
    }
    let read = |path| std::fs::read_to_string(root.join(path));
    let prompt = read(derived::PROMPT)
        .map_err(|error| format!("cannot read {}: {error}", derived::PROMPT))?;
    let charter = read(derived::CHARTER).ok();
    if charter.as_deref() != Some(derived::charter(&prompt)?) {
        let message = "differs from part A of the prompt; run `cargo xtask status`".to_string();
        let file = Some(derived::CHARTER);
        checked
            .strict
            .push(problem("prompt-check", file, None, message));
    }
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(changed: &[&str], removed: bool) -> Scope {
        Scope {
            changed: changed.iter().map(|path| path.to_string()).collect(),
            removed,
        }
    }

    fn finding(code: &str, file: &str, line: u64) -> Finding {
        problem(code, Some(file), Some(line), "boom".to_string())
    }

    #[test]
    fn fails_only_in_changed_files() {
        let findings = vec![
            finding("MD040", "a.md", 1),
            finding("MD040", "b.md", 2),
            finding("MD040", "b.md", 3),
        ];
        let applied = scope(&["a.md"], false).apply(findings);
        let levels: Vec<Level> = applied.iter().map(|f| f.level).collect();
        assert_eq!(levels, [Level::Error, Level::Warning]);
        assert_eq!(applied[1].message, "boom (2 outside this change)");
        assert_eq!(applied[1].line, Some(2));
    }

    #[test]
    fn broken_links_fail_when_a_file_was_removed() {
        let link = vec![finding("MD057", "b.md", 1)];
        assert_eq!(
            scope(&["a.md"], true).apply(link.clone())[0].level,
            Level::Error
        );
        assert_eq!(scope(&["a.md"], false).apply(link)[0].level, Level::Warning);
    }
}
