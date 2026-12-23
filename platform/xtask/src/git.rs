//! The `git` queries behind the workstream guard.

use std::path::Path;
use std::process::Command;

pub struct Repo<'a> {
    pub root: &'a Path,
}

#[derive(Debug)]
pub struct Change {
    /// `A`, `M`, `D` or `T`; a rename is reported as a deletion and an addition.
    pub status: char,
    pub path: String,
}

#[derive(Debug)]
pub struct Commit {
    pub sha: String,
    pub subject: String,
    pub workstreams: Vec<String>,
    pub agents: Vec<String>,
    pub reverts: Vec<String>,
}

impl Commit {
    pub fn short(&self) -> &str {
        self.sha.get(..7).unwrap_or(&self.sha)
    }
}

impl Repo<'_> {
    /// Standard output of a `git` command that must succeed.
    pub fn run(&self, args: &[&str]) -> Result<String, String> {
        let output = self
            .command(args)
            .output()
            .map_err(|error| format!("cannot run git: {error}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("git {}: {}", args.join(" "), stderr.trim()));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    pub fn succeeds(&self, args: &[&str]) -> bool {
        self.command(args)
            .output()
            .is_ok_and(|output| output.status.success())
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command.args(args).current_dir(self.root);
        command
    }

    fn lines(&self, args: &[&str]) -> Result<Vec<String>, String> {
        Ok(self.run(args)?.lines().map(String::from).collect())
    }

    fn tree(&self, rev: &str) -> Result<String, String> {
        let tree = self.run(&["rev-parse", &format!("{rev}^{{tree}}")])?;
        Ok(tree.trim().to_string())
    }

    pub fn exists(&self, rev: &str, path: &str) -> bool {
        self.succeeds(&["cat-file", "-e", &format!("{rev}:{path}")])
    }

    pub fn merge_base(&self, a: &str, b: &str) -> Result<String, String> {
        Ok(self.run(&["merge-base", a, b])?.trim().to_string())
    }

    /// Files that differ between two commits.
    pub fn changes(&self, from: &str, to: &str) -> Result<Vec<Change>, String> {
        let output = self.run(&[
            "diff",
            "--no-renames",
            "--name-status",
            "-z",
            from,
            to,
            "--",
        ])?;
        let mut fields = output.split('\0').filter(|field| !field.is_empty());
        let mut changes = Vec::new();
        while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
            changes.push(Change {
                status: status.chars().next().unwrap_or('M'),
                path: path.to_string(),
            });
        }
        Ok(changes)
    }

    /// Commits of `head` that are neither in `base` nor already squashed into it.
    ///
    /// A session branch is squash-merged and then updated with `git merge origin/main`, so its
    /// history keeps the original commits. Such a sync merge has the same tree as its parent from
    /// `base`: everything reachable from it is already in `base`.
    pub fn new_commits(&self, base: &str, head: &str) -> Result<Vec<String>, String> {
        let not_base = format!("^{base}");
        let synced = self.last_sync(base, head)?.map(|sha| format!("^{sha}"));
        let mut args = vec!["rev-list", "--no-merges", head, &not_base];
        args.extend(synced.as_deref());
        self.lines(&args)
    }

    fn last_sync(&self, base: &str, head: &str) -> Result<Option<String>, String> {
        let not_base = format!("^{base}");
        let merges = self.lines(&["rev-list", "--first-parent", "--merges", head, &not_base])?;
        for merge in merges {
            let tree = self.tree(&merge)?;
            let parents = self.run(&["rev-list", "--parents", "-n", "1", &merge])?;
            // The line is `<merge> <first parent> <merged parent>...`.
            for parent in parents.split_whitespace().skip(2) {
                if self.succeeds(&["merge-base", "--is-ancestor", parent, base])
                    && self.tree(parent)? == tree
                {
                    return Ok(Some(merge));
                }
            }
        }
        Ok(None)
    }

    pub fn commit(&self, sha: &str) -> Result<Commit, String> {
        let output = self.run(&["log", "-1", "--format=%s%x00%b", sha, "--"])?;
        let (subject, body) = output.split_once('\0').unwrap_or((output.trim_end(), ""));
        let trailers = trailers(body);
        let values = |key: &str| -> Vec<String> {
            let matching = trailers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(key));
            matching.map(|(_, value)| value.to_string()).collect()
        };
        Ok(Commit {
            sha: sha.to_string(),
            subject: subject.to_string(),
            workstreams: values("Workstream"),
            agents: values("Agent"),
            reverts: values("Reverts"),
        })
    }

    /// True when `commit` is exactly what `git revert <reverted>` yields on its parent.
    pub fn is_pure_revert(&self, commit: &str, reverted: &str) -> bool {
        if reverted.len() < 7 || !reverted.chars().all(|c| c.is_ascii_hexdigit()) {
            return false;
        }
        let merge_base = format!("--merge-base={reverted}");
        let ours = format!("{commit}^");
        let theirs = format!("{reverted}^");
        // A revert is a three-way merge from the reverted commit back to its parent.
        self.run(&["merge-tree", "--write-tree", &merge_base, &ours, &theirs])
            .is_ok_and(|merged| self.tree(commit).is_ok_and(|tree| merged.trim() == tree))
    }
}

/// The `Key: value` lines of the final paragraphs of a commit body that hold only such lines.
/// Git reads trailers from the last paragraph only, but tools append `Co-authored-by` as a
/// paragraph of its own, which would hide the trailers written before it.
fn trailers(body: &str) -> Vec<(&str, &str)> {
    let lines: Vec<&str> = body.lines().map(str::trim_end).collect();
    let mut found = Vec::new();
    for paragraph in lines.split(|line| line.is_empty()).rev() {
        if paragraph.is_empty() {
            continue;
        }
        let Some(parsed) = paragraph
            .iter()
            .copied()
            .map(trailer)
            .collect::<Option<Vec<_>>>()
        else {
            break;
        };
        found.extend(parsed);
    }
    found
}

fn trailer(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(": ")?;
    let is_key = !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    is_key.then(|| (key, value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_trailers_across_appended_paragraphs() {
        let body = "Why: a reason in prose.\n\nThe change.\n\nWorkstream: platform\nAgent: 1\n\n\
                    Co-authored-by: bot <bot@example.com>\n\n";
        assert_eq!(
            trailers(body),
            [
                ("Co-authored-by", "bot <bot@example.com>"),
                ("Workstream", "platform"),
                ("Agent", "1"),
            ]
        );
        assert!(trailers("Workstream: app\n\nprose after it").is_empty());
    }
}
