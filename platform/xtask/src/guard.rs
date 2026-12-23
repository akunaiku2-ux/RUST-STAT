//! `cargo xtask guard`: one pull request belongs to one workstream (master prompt A.4, A.5 and
//! D.5; dual-agent protocol P.3 and P.7).
//!
//! The workstream comes from the branch prefix (`core/`, `app/`, `platform/`, `methods/`) or,
//! on an agent session branch, from the `Workstream:` commit trailers. Pushes to `main` are
//! audited commit by commit.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use serde_json::Value;

use crate::git::{Change, Commit, Repo};
use crate::github;
use crate::ownership::{Ownership, Workstream};
use crate::quality;
use crate::report::{Finding, Level, Step};

const OWNERSHIP: &str = ".github/ownership.toml";
/// Conventional Commit types (A.5).
const TYPES: [&str; 10] = [
    "feat", "fix", "perf", "refactor", "test", "docs", "build", "ci", "chore", "revert",
];
/// Label that allows a change to a frozen document.
const OWNER_LABEL: &str = "owner-update";

/// What to check.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// A pull request, or the current branch against `origin/main`.
    Branch(Branch),
    /// Commits pushed to `main`.
    Push { before: String, after: String },
}

#[derive(Debug, PartialEq, Eq)]
struct Branch {
    base: String,
    head: String,
    name: String,
    title: Option<String>,
    labels: Vec<String>,
}

#[derive(Default)]
struct Outcome {
    findings: Vec<Finding>,
    notes: Vec<String>,
}

impl Outcome {
    fn problem(&mut self, path: Option<&str>, message: String) {
        self.findings.push(Finding {
            level: Level::Error,
            tool: "guard",
            code: None,
            message,
            file: path.map(String::from),
            line: None,
        });
    }

    fn note(&mut self, message: String) {
        self.notes.push(format!("guard: {message}"));
    }
}

pub fn step(root: &Path) -> Step {
    let start = Instant::now();
    let mut outcome = Outcome::default();
    if let Err(error) = check(root, &mut outcome) {
        outcome.problem(None, error);
    }
    Step {
        name: "guard",
        command: "cargo xtask guard".to_string(),
        success: outcome.findings.is_empty(),
        duration: start.elapsed(),
        findings: outcome.findings,
        notes: outcome.notes,
        tail: Vec::new(),
    }
}

/// The ownership rules of the repository at `root`.
pub fn ownership(root: &Path) -> Result<Ownership, String> {
    let text = std::fs::read_to_string(root.join(OWNERSHIP))
        .map_err(|error| format!("cannot read {OWNERSHIP}: {error}"))?;
    Ownership::parse(&text)
}

/// The workstream of a branch: its prefix, or the trailers of the commits that `main` lacks.
pub fn branch_workstream<'a>(
    repo: &Repo,
    ownership: &'a Ownership,
    branch: &str,
) -> Result<&'a Workstream, String> {
    let prefix = branch.split_once('/').map(|(prefix, _)| prefix);
    if let Some(workstream) = prefix.and_then(|prefix| ownership.workstream(prefix)) {
        return Ok(workstream);
    }
    let mut commits = Vec::new();
    for sha in repo.new_commits("origin/main", "HEAD")? {
        commits.push(repo.commit(&sha)?);
    }
    let mut outcome = Outcome::default();
    from_trailers(ownership, &commits, branch, &mut outcome).ok_or_else(|| {
        let reason = outcome.findings.pop().map(|finding| finding.message);
        reason.unwrap_or_else(|| format!("no `Workstream:` trailer on the commits of {branch}"))
    })
}

fn check(root: &Path, outcome: &mut Outcome) -> Result<(), String> {
    let ownership = ownership(root)?;
    let repo = Repo { root };
    let mut target = target(&repo)?;
    // A dispatched run has no event payload: the open pull request supplies the title and the
    // labels, so that the `ci-guard` status is as strict as a pull request run.
    if let Target::Branch(branch) = &mut target
        && github::dispatched()
        && let Some(request) = github::open_pull_request()?
    {
        describe(branch, &request).ok_or("unsupported pull request data")?;
    }
    match target {
        Target::Branch(branch) => check_branch(&repo, &ownership, &branch, outcome),
        Target::Push { before, after } => check_push(&repo, &ownership, &before, &after, outcome),
    }
}

/// The pull request or push of the current Actions event; otherwise (`workflow_dispatch`, local
/// run) the current branch against `origin/main`.
fn target(repo: &Repo) -> Result<Target, String> {
    let event = std::env::var("GITHUB_EVENT_NAME").unwrap_or_default();
    if event == "pull_request" || event == "push" {
        let path = std::env::var("GITHUB_EVENT_PATH")
            .map_err(|_| "GITHUB_EVENT_PATH is not set".to_string())?;
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        let payload: Value = serde_json::from_str(&text)
            .map_err(|error| format!("invalid event payload: {error}"))?;
        return from_event(&event, &payload)
            .ok_or_else(|| format!("unsupported `{event}` event payload"));
    }
    let name = repo.run(&["rev-parse", "--abbrev-ref", "HEAD"])?;
    Ok(Target::Branch(Branch {
        base: "origin/main".to_string(),
        head: "HEAD".to_string(),
        name: name.trim().to_string(),
        title: None,
        labels: Vec::new(),
    }))
}

/// Paths changed by the pull request or push of this run, or by the branch against `origin/main`.
pub fn changed_paths(root: &Path) -> Result<Vec<String>, String> {
    let repo = Repo { root };
    let (from, to) = match target(&repo)? {
        Target::Branch(branch) => (repo.merge_base(&branch.base, &branch.head)?, branch.head),
        Target::Push { before, after } => (before, after),
    };
    let changes = repo.changes(&from, &to)?;
    Ok(changes.into_iter().map(|change| change.path).collect())
}

/// What the pull request, push or current branch adds to its base.
pub struct Delta {
    pub changes: Vec<Change>,
    /// New commits, merges excluded.
    pub commits: Vec<String>,
}

pub fn delta(root: &Path) -> Result<Delta, String> {
    let repo = Repo { root };
    Ok(match target(&repo)? {
        Target::Branch(branch) => {
            let fork = repo.merge_base(&branch.base, &branch.head)?;
            Delta {
                changes: repo.changes(&fork, &branch.head)?,
                commits: repo.new_commits(&branch.base, &branch.head)?,
            }
        }
        Target::Push { before, after } => Delta {
            changes: repo.changes(&before, &after)?,
            commits: pushed_commits(&repo, &before, &after)?,
        },
    })
}

/// The commits that a push added, merges excluded.
fn pushed_commits(repo: &Repo, before: &str, after: &str) -> Result<Vec<String>, String> {
    // A push that created or rewrote the branch has no usable `before`.
    if !repo.succeeds(&["cat-file", "-e", &format!("{before}^{{commit}}")]) {
        return Ok(vec![after.to_string()]);
    }
    let range = format!("{before}..{after}");
    let list = repo.run(&["rev-list", "--no-merges", &range, "--"])?;
    Ok(list.lines().map(String::from).collect())
}

fn from_event(event: &str, payload: &Value) -> Option<Target> {
    let text = |value: &Value| value.as_str().map(String::from);
    match event {
        "pull_request" => {
            let request = &payload["pull_request"];
            let mut branch = Branch {
                base: String::new(),
                head: text(&request["head"]["sha"])?,
                name: text(&request["head"]["ref"])?,
                title: None,
                labels: Vec::new(),
            };
            describe(&mut branch, request)?;
            Some(Target::Branch(branch))
        }
        "push" if payload["ref"] == "refs/heads/main" => Some(Target::Push {
            before: text(&payload["before"])?,
            after: text(&payload["after"])?,
        }),
        _ => None,
    }
}

/// Base, title and labels of a pull request, as event payloads and the REST API give them.
fn describe(branch: &mut Branch, request: &Value) -> Option<()> {
    // The current tip of the base branch: `base.sha` may be stale.
    branch.base = format!("origin/{}", request["base"]["ref"].as_str()?);
    branch.title = request["title"].as_str().map(String::from);
    let labels = request["labels"].as_array().into_iter().flatten();
    branch.labels = labels
        .filter_map(|label| label["name"].as_str().map(String::from))
        .collect();
    Some(())
}

fn check_branch(
    repo: &Repo,
    ownership: &Ownership,
    branch: &Branch,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let mut commits = Vec::new();
    for sha in repo.new_commits(&branch.base, &branch.head)? {
        commits.push(repo.commit(&sha)?);
    }
    let name = &branch.name;
    if commits.is_empty() {
        outcome.note(format!("no new commits on {name}"));
        return Ok(());
    }
    let fork = repo.merge_base(&branch.base, &branch.head)?;
    let changes = repo.changes(&fork, &branch.head)?;
    let (count, files) = (commits.len(), changes.len());
    outcome.note(format!("branch {name}: {count} commit(s), {files} file(s)"));

    let prefix = name
        .split_once('/')
        .and_then(|(prefix, _)| ownership.workstream(prefix));
    if prefix.is_none() && commits.iter().all(|c| !c.reverts.is_empty()) {
        return check_reverts(repo, &commits, &changes, outcome);
    }
    if name.starts_with("revert/") {
        let rule = "a `revert/` branch holds only pure `git revert` commits with `Reverts: <sha>`";
        outcome.problem(None, rule.to_string());
        return Ok(());
    }
    let Some(workstream) = prefix.or_else(|| from_trailers(ownership, &commits, name, outcome))
    else {
        return Ok(());
    };
    let agent = workstream.agent;
    outcome.note(format!("workstream {} (AGEN-{agent})", workstream.name));
    for commit in &commits {
        check_commit(commit, workstream, outcome);
    }
    if let Some(title) = &branch.title {
        if let Some(problem) = subject_problem(title, &workstream.name) {
            outcome.problem(None, format!("pull request title: {problem}"));
        }
        if title.chars().any(quality::is_emoji) {
            outcome.problem(None, "pull request title has an emoji (A.12)".to_string());
        }
    }
    check_paths(repo, ownership, workstream, &fork, &changes, outcome);
    if !branch.labels.iter().any(|label| label == OWNER_LABEL) {
        for change in &changes {
            let path = &change.path;
            if change.status != 'A' && ownership.is_frozen(path) {
                let message = format!("`{path}` is frozen: it needs the `{OWNER_LABEL}` label");
                outcome.problem(Some(path), message);
            }
        }
    }
    Ok(())
}

/// The workstream named by the commit trailers of a branch without a workstream prefix.
fn from_trailers<'a>(
    ownership: &'a Ownership,
    commits: &[Commit],
    branch: &str,
    outcome: &mut Outcome,
) -> Option<&'a Workstream> {
    let names: BTreeSet<&str> = commits
        .iter()
        .flat_map(|commit| &commit.workstreams)
        .map(String::as_str)
        .collect();
    let mut sorted = names.iter();
    match (sorted.next(), sorted.next()) {
        (None, _) if ownership.is_session_branch(branch) => {
            let rule = "commits on an agent session branch need a `Workstream:` trailer";
            outcome.problem(None, rule.to_string());
        }
        (None, _) => outcome.note("no `Workstream:` trailer: not restricted".to_string()),
        (Some(name), None) => {
            let workstream = ownership.workstream(name);
            if workstream.is_none() {
                outcome.problem(None, format!("unknown workstream `{name}`"));
            }
            return workstream;
        }
        _ => {
            let found = names.iter().copied().collect::<Vec<_>>().join(", ");
            let rule = format!("one pull request is one workstream, found: {found}");
            outcome.problem(None, rule);
        }
    }
    None
}

fn check_commit(commit: &Commit, workstream: &Workstream, outcome: &mut Outcome) {
    let short = commit.short();
    let name = &workstream.name;
    if commit.workstreams != [name.as_str()] {
        let message = format!("commit {short} needs the trailer `Workstream: {name}`");
        outcome.problem(None, message);
    }
    let agent = workstream.agent.to_string();
    if commit.agents != [agent.as_str()] {
        let message = format!("commit {short} needs the trailer `Agent: {agent}`");
        outcome.problem(None, message);
    }
    if let Some(problem) = subject_problem(&commit.subject, name) {
        outcome.problem(None, format!("commit {short}: {problem}"));
    }
}

/// `type(scope): subject` with a lowercase subject and the workstream as scope, optionally with
/// a sub-scope such as `core/ols`.
fn subject_problem(subject: &str, workstream: &str) -> Option<String> {
    let valid = subject.split_once(": ").is_some_and(|(head, summary)| {
        let head = head.strip_suffix('!').unwrap_or(head);
        let Some((kind, scope)) = head.strip_suffix(')').and_then(|h| h.split_once('(')) else {
            return false;
        };
        let scoped = scope
            .strip_prefix(workstream)
            .is_some_and(|sub| sub.is_empty() || (sub.starts_with('/') && sub.len() > 1));
        let lowercase = summary
            .chars()
            .next()
            .is_some_and(|c| !c.is_uppercase() && !c.is_whitespace());
        TYPES.contains(&kind) && scoped && lowercase
    });
    (!valid).then(|| format!("`{subject}` is not `type({workstream}): subject` (A.5)"))
}

fn check_paths(
    repo: &Repo,
    ownership: &Ownership,
    workstream: &Workstream,
    before: &str,
    changes: &[Change],
    outcome: &mut Outcome,
) {
    let name = &workstream.name;
    for change in changes {
        let path = &change.path;
        let existed = repo.exists(before, path);
        if let Some(owner) = ownership.refusal(workstream, path, existed) {
            let message = format!(
                "`{path}` belongs to {owner}, not to {name}: move it to its own pull request"
            );
            outcome.problem(Some(path), message);
        }
    }
}

/// Pure reverts may undo any workstream (P.3): every commit must be an exact `git revert`.
fn check_reverts(
    repo: &Repo,
    commits: &[Commit],
    changes: &[Change],
    outcome: &mut Outcome,
) -> Result<(), String> {
    let mut reverted = BTreeSet::new();
    for commit in commits {
        match commit.reverts.as_slice() {
            [sha] if repo.is_pure_revert(&commit.sha, sha) => {
                let undone = repo.changes(&format!("{sha}^"), sha)?;
                reverted.extend(undone.into_iter().map(|change| change.path));
            }
            _ => {
                let short = commit.short();
                let message = format!("commit {short} is not a pure `git revert` of one commit");
                outcome.problem(None, message);
            }
        }
    }
    for change in changes {
        if !reverted.contains(&change.path) {
            let path = &change.path;
            let message = format!("`{path}` is not part of the reverted commits");
            outcome.problem(Some(path), message);
        }
    }
    outcome.note("revert: paths are not restricted".to_string());
    Ok(())
}

/// Audits each commit that a push added to `main`; commits without a `Workstream:` trailer are
/// from people or bots.
fn check_push(
    repo: &Repo,
    ownership: &Ownership,
    before: &str,
    after: &str,
    outcome: &mut Outcome,
) -> Result<(), String> {
    let commits = pushed_commits(repo, before, after)?;
    outcome.note(format!("push to main: {} commit(s)", commits.len()));
    for sha in commits {
        let commit = repo.commit(&sha)?;
        if commit.workstreams.is_empty() {
            continue;
        }
        if let [reverted] = commit.reverts.as_slice()
            && repo.is_pure_revert(&sha, reverted)
        {
            continue;
        }
        let single = std::slice::from_ref(&commit);
        let Some(workstream) = from_trailers(ownership, single, "main", outcome) else {
            continue;
        };
        check_commit(&commit, workstream, outcome);
        let parent = format!("{sha}^");
        let changes = repo.changes(&parent, &sha)?;
        check_paths(repo, ownership, workstream, &parent, &changes, outcome);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;

    #[test]
    fn checks_commit_subjects() {
        for (subject, workstream) in [
            ("feat(core/ols): add HC3 errors", "core"),
            ("ci(platform)!: rename lanes", "platform"),
            ("docs(platform): close P-004 (#9)", "platform"),
            ("feat(methods/general.ttest): add welch test", "methods"),
        ] {
            assert_eq!(subject_problem(subject, workstream), None, "{subject}");
        }
        for (subject, workstream) in [
            ("feat(app): add grid", "core"),
            ("feat(core/): add", "core"),
            ("feature(core): add", "core"),
            ("feat(core): Add grid", "core"),
            ("feat: add grid", "core"),
            ("feat(coreutils): add", "core"),
        ] {
            assert!(subject_problem(subject, workstream).is_some(), "{subject}");
        }
    }

    #[test]
    fn reads_events() {
        let payload = json!({"pull_request": {
            "base": {"ref": "main"},
            "head": {"ref": "arena/x", "sha": "abc"},
            "title": "feat(app): add grid",
            "labels": [{"name": "owner-update"}],
        }});
        let expected = Target::Branch(Branch {
            base: "origin/main".to_string(),
            head: "abc".to_string(),
            name: "arena/x".to_string(),
            title: Some("feat(app): add grid".to_string()),
            labels: vec!["owner-update".to_string()],
        });
        assert_eq!(from_event("pull_request", &payload), Some(expected));
        let push = json!({"ref": "refs/heads/main", "before": "a", "after": "b"});
        let expected = Target::Push {
            before: "a".to_string(),
            after: "b".to_string(),
        };
        assert_eq!(from_event("push", &push), Some(expected));
        assert_eq!(from_event("push", &json!({"ref": "refs/heads/x"})), None);
    }

    /// A scratch repository with a `main` branch and a session branch, removed when dropped.
    struct Scratch {
        root: PathBuf,
    }

    impl Scratch {
        fn new(name: &str) -> Self {
            let id = std::process::id();
            let root = std::env::temp_dir().join(format!("xtask-guard-{name}-{id}"));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).expect("temp dir");
            let scratch = Self { root };
            scratch.git(&["init", "-q", "-b", "main"]);
            scratch.git(&["config", "user.name", "Test"]);
            scratch.git(&["config", "user.email", "test@example.com"]);
            scratch.git(&["config", "commit.gpgsign", "false"]);
            scratch.git(&["config", "core.autocrlf", "false"]);
            let ownership = include_str!("../../../.github/ownership.toml");
            scratch.commit_file(OWNERSHIP, ownership, "chore(platform): base", "platform");
            scratch.git(&["checkout", "-q", "-b", "arena/session"]);
            scratch
        }

        fn repo(&self) -> Repo<'_> {
            Repo { root: &self.root }
        }

        fn git(&self, args: &[&str]) -> String {
            self.repo().run(args).expect("git")
        }

        fn commit_file(&self, path: &str, content: &str, subject: &str, workstream: &str) {
            let file = self.root.join(path);
            std::fs::create_dir_all(file.parent().expect("parent")).expect("dirs");
            std::fs::write(file, content).expect("write");
            self.git(&["add", "-A"]);
            let agent = if workstream == "methods" { "2" } else { "1" };
            let trailers = format!("Workstream: {workstream}\nAgent: {agent}");
            self.git(&["commit", "-q", "-m", subject, "-m", &trailers]);
        }

        /// Squash-merges the session branch into `main`, then syncs the branch with a merge.
        fn squash_merge(&self) {
            self.git(&["checkout", "-q", "main"]);
            self.git(&["merge", "-q", "--squash", "arena/session"]);
            self.git(&["commit", "-q", "-m", "feat(app): squashed"]);
            self.git(&["checkout", "-q", "arena/session"]);
            self.git(&["merge", "-q", "--no-ff", "-m", "chore: sync", "main"]);
        }

        fn findings(&self) -> Vec<String> {
            let ownership = Ownership::parse(include_str!("../../../.github/ownership.toml"))
                .expect("valid file");
            let branch = Branch {
                base: "main".to_string(),
                head: "HEAD".to_string(),
                name: "arena/session".to_string(),
                title: None,
                labels: Vec::new(),
            };
            let mut outcome = Outcome::default();
            check_branch(&self.repo(), &ownership, &branch, &mut outcome).expect("git");
            outcome.findings.into_iter().map(|f| f.message).collect()
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn ignores_commits_that_were_squashed_into_main() {
        let scratch = Scratch::new("squash");
        scratch.commit_file("app/a.rs", "a", "feat(app): add a", "app");
        scratch.squash_merge();
        scratch.commit_file("platform/b.rs", "b", "ci(platform): add b", "platform");
        let new = scratch.repo().new_commits("main", "HEAD").expect("git");
        assert_eq!(new.len(), 1);
        assert_eq!(scratch.findings(), Vec::<String>::new());
    }

    #[test]
    fn rejects_paths_of_another_workstream() {
        let scratch = Scratch::new("paths");
        scratch.commit_file("app/a.rs", "a", "ci(platform): add a", "platform");
        let findings = scratch.findings();
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("belongs to app"), "{findings:?}");
    }

    #[test]
    fn rejects_mixed_workstreams_and_missing_trailers() {
        let scratch = Scratch::new("trailers");
        scratch.commit_file("app/a.rs", "a", "feat(app): add a", "app");
        scratch.commit_file("platform/b.rs", "b", "ci(platform): add b", "platform");
        assert!(scratch.findings()[0].contains("one workstream"));

        let scratch = Scratch::new("untagged");
        std::fs::write(scratch.root.join("x.md"), "x").expect("write");
        scratch.git(&["add", "-A"]);
        scratch.git(&["commit", "-q", "-m", "docs(platform): add x"]);
        assert!(scratch.findings()[0].contains("need a `Workstream:` trailer"));
    }

    #[test]
    fn allows_only_pure_reverts_to_cross_workstreams() {
        let scratch = Scratch::new("revert");
        scratch.commit_file(
            "rust-core/stat-math/a.rs",
            "a",
            "feat(methods): a",
            "methods",
        );
        scratch.squash_merge();
        let target = scratch.git(&["rev-parse", "main"]);
        let target = target.trim();
        scratch.git(&["revert", "--no-commit", target]);
        let trailers = format!("Reverts: {target}\nWorkstream: platform\nAgent: 1");
        scratch.git(&["commit", "-q", "-m", "revert(platform): a", "-m", &trailers]);
        assert_eq!(scratch.findings(), Vec::<String>::new());

        // The same revert with an extra file is not pure.
        std::fs::write(scratch.root.join("extra.md"), "x").expect("write");
        scratch.git(&["add", "-A"]);
        scratch.git(&["commit", "-q", "--amend", "--no-edit"]);
        assert!(!scratch.findings().is_empty());
    }
}
