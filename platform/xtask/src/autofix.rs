//! `cargo xtask autofix`: formats the code, commits the synchronised `Cargo.lock`, applies
//! compiler suggestions and regenerates the derived documents on a branch, then pushes and runs CI
//! again (master prompt A.3.3 points 7 and 8).

use std::path::Path;
use std::process::{Command, ExitCode};

use crate::git::Repo;
use crate::ownership::{Ownership, Workstream};
use crate::{derived, github, guard};

const BOT_NAME: &str = "github-actions[bot]";
const BOT_EMAIL: &str = "41898282+github-actions[bot]@users.noreply.github.com";
/// Run on the new commit: a push with `GITHUB_TOKEN` starts no workflow by itself.
const WORKFLOWS: [&str; 2] = ["ci.yml", "ci-guard.yml"];

pub fn run(root: &Path) -> Result<ExitCode, String> {
    let repo = Repo { root };
    let head = repo.run(&["rev-parse", "--abbrev-ref", "HEAD"])?;
    let branch = head.trim();
    if branch == "main" || branch == "HEAD" {
        return Err("autofix runs on a branch, never on `main`".to_string());
    }
    let ownership = guard::ownership(root)?;
    let workstream = guard::branch_workstream(&repo, &ownership, branch)?;

    cargo(root, &["fmt", "--all"])?;
    // Running xtask already locked new dependencies; this aligns the workspace members.
    cargo(root, &["update", "--workspace"])?;
    let fix = [
        "clippy",
        "--fix",
        "--allow-dirty",
        "--allow-staged",
        "--workspace",
        "--all-targets",
    ];
    if let Err(error) = cargo(root, &fix) {
        println!("no compiler suggestions applied: {error}");
    }
    cargo(root, &["fmt", "--all"])?;
    derived::write(root)?;

    restore_foreign(&repo, &ownership, workstream)?;
    if repo.run(&["status", "--porcelain"])?.trim().is_empty() {
        println!("nothing to fix");
        return Ok(ExitCode::SUCCESS);
    }
    commit(&repo, workstream)?;
    repo.run(&["push", "origin", &format!("HEAD:refs/heads/{branch}")])?;
    for workflow in WORKFLOWS {
        github::gh(&["workflow", "run", workflow, "--ref", branch])?;
    }
    let changed = repo.run(&["show", "--stat", "--format=%h %s", "HEAD"])?;
    println!("{changed}");
    github::append_summary(&format!("## autofix\n\n```text\n{changed}\n```\n"));
    Ok(ExitCode::SUCCESS)
}

fn cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let command = format!("cargo {}", args.join(" "));
    println!("::group::{command}");
    let status = Command::new(cargo)
        .args(args)
        .current_dir(root)
        // Remaining warnings must not discard the fixes; `ci` rejects them afterwards.
        .env("CARGO_BUILD_WARNINGS", "warn")
        .status();
    println!("::endgroup::");
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{command}: {status}")),
        Err(error) => Err(format!("cannot run {command}: {error}")),
    }
}

/// Undoes changes to files of other workstreams, which the guard would reject.
fn restore_foreign(
    repo: &Repo,
    ownership: &Ownership,
    workstream: &Workstream,
) -> Result<(), String> {
    let status = repo.run(&["status", "--porcelain", "-z", "--untracked-files=all"])?;
    // Each entry is two status letters, a space and the path.
    for entry in status.split('\0').filter(|entry| entry.len() > 3) {
        let path = &entry[3..];
        let existed = repo.exists("HEAD", path);
        if ownership.refusal(workstream, path, existed).is_none() {
            continue;
        }
        if existed {
            repo.run(&["checkout", "-q", "HEAD", "--", path])?;
        } else {
            std::fs::remove_file(repo.root.join(path))
                .map_err(|error| format!("cannot remove {path}: {error}"))?;
        }
        println!("left `{path}` unchanged: it belongs to another workstream");
    }
    Ok(())
}

fn commit(repo: &Repo, workstream: &Workstream) -> Result<(), String> {
    repo.run(&["add", "--all"])?;
    let subject = format!("chore({}): autofix [skip-autofix]", workstream.name);
    let trailers = format!(
        "Workstream: {}\nAgent: {}",
        workstream.name, workstream.agent
    );
    let name = format!("user.name={BOT_NAME}");
    let email = format!("user.email={BOT_EMAIL}");
    let args = [
        "-c", &name, "-c", &email, "commit", "-q", "-m", &subject, "-m", &trailers,
    ];
    repo.run(&args).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_changes_of_the_own_workstream_only() {
        let root = std::env::temp_dir().join(format!("xtask-autofix-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["app", "platform"] {
            std::fs::create_dir_all(root.join(dir)).expect("dirs");
        }
        let write = |path: &str, content: &str| std::fs::write(root.join(path), content);
        let repo = Repo { root: &root };
        let git = |args: &[&str]| repo.run(args).expect("git");
        git(&["init", "-q"]);
        git(&["config", "core.autocrlf", "false"]);
        git(&["config", "commit.gpgsign", "false"]);
        git(&["config", "user.name", "Test"]);
        git(&["config", "user.email", "test@example.com"]);
        write("app/a.rs", "a").expect("write");
        write("platform/b.rs", "b").expect("write");
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "base"]);
        write("app/a.rs", "changed").expect("write");
        write("app/new.rs", "new").expect("write");
        write("platform/b.rs", "changed").expect("write");

        let ownership =
            Ownership::parse(include_str!("../../../.github/ownership.toml")).expect("valid file");
        let platform = ownership.workstream("platform").expect("platform");
        restore_foreign(&repo, &ownership, platform).expect("restore");

        let read = |path: &str| std::fs::read_to_string(root.join(path)).expect("read");
        assert_eq!(read("app/a.rs"), "a");
        assert!(!root.join("app/new.rs").exists());
        assert_eq!(read("platform/b.rs"), "changed");
        let _ = std::fs::remove_dir_all(&root);
    }
}
