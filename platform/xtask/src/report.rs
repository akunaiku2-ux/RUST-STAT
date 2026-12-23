//! Findings collected by CI steps and how they are published.
//!
//! Actions logs cannot be read through the API by the development agent, so results are packed
//! into a few annotations (at most 10 per level per step, 4096 characters each).

use std::collections::HashSet;
use std::process::ExitCode;
use std::time::Duration;

use serde_json::json;

use crate::{ci, github};

/// Characters per annotation, below the runner limit of 4096.
const CHUNK_LIMIT: usize = 3800;
/// Annotations used for one digest, below the runner limit of 10 per level.
const MAX_CHUNKS: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
}

impl Level {
    fn label(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub level: Level,
    pub tool: &'static str,
    pub code: Option<String>,
    pub message: String,
    pub file: Option<String>,
    pub line: Option<u64>,
}

impl Finding {
    /// One compact entry, e.g. `error[E0425] src/a.rs:3 cannot find value`.
    pub fn compact(&self) -> String {
        let code = self.code.as_deref().unwrap_or(self.tool);
        let location = match (&self.file, self.line) {
            (Some(file), Some(line)) => format!(" {file}:{line}"),
            (Some(file), None) => format!(" {file}"),
            _ => String::new(),
        };
        format!("{}[{code}]{location} {}", self.level.label(), self.message)
    }
}

/// Result of one command of a lane.
#[derive(Debug)]
pub struct Step {
    pub name: &'static str,
    pub command: String,
    pub success: bool,
    pub duration: Duration,
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    /// Last output lines of a failed step that produced no parsed findings.
    pub tail: Vec<String>,
}

/// Prints the digest, publishes it to GitHub and returns the exit code of the lane.
pub fn publish(lane: &str, steps: &[Step]) -> ExitCode {
    let failed = steps.iter().any(|s| !s.success);
    let lines = digest_lines(lane, steps);
    println!("\n{}", lines.join("\n"));
    if github::in_actions() {
        let level = if failed { "error" } else { "notice" };
        let chunks = pack(&lines, CHUNK_LIMIT);
        let total = chunks.len().min(MAX_CHUNKS);
        for (index, chunk) in chunks.iter().take(total).enumerate() {
            let title = format!("{lane} digest {}/{total}", index + 1);
            println!("{}", github::annotation(level, &title, chunk));
        }
        let body = lines.join("\n");
        github::append_summary(&format!("## {lane}\n\n```text\n{body}\n```\n"));
    }
    write_json(lane, &lines, steps);
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Summary header followed by deduplicated findings, notes and failure tails.
pub fn digest_lines(lane: &str, steps: &[Step]) -> Vec<String> {
    let failed = steps.iter().any(|s| !s.success);
    let verdict = if failed { "FAILED" } else { "passed" };
    let mut lines = vec![format!("{lane}: {verdict}")];
    for step in steps {
        let status = if step.success { " ok " } else { "FAIL" };
        lines.push(format!(
            "[{status}] {} ({:.1}s) {} finding(s): {}",
            step.name,
            step.duration.as_secs_f64(),
            step.findings.len(),
            step.command
        ));
        lines.extend(step.notes.iter().cloned());
    }
    let mut seen = HashSet::new();
    for finding in steps.iter().flat_map(|s| &s.findings) {
        let entry = finding.compact();
        if seen.insert(entry.clone()) {
            lines.push(entry);
        }
    }
    for step in steps.iter().filter(|s| !s.tail.is_empty()) {
        lines.push(format!("-- last lines of {} --", step.name));
        lines.extend(step.tail.iter().cloned());
    }
    lines
}

/// Packs lines into chunks of at most `limit` characters; an oversized line is cut.
pub fn pack(lines: &[String], limit: usize) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();
    for line in lines {
        let line: String = line.chars().take(limit).collect();
        let needed = current.chars().count() + line.chars().count() + 1;
        if !current.is_empty() && needed > limit {
            chunks.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(&line);
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

fn write_json(lane: &str, lines: &[String], steps: &[Step]) {
    let steps: Vec<_> = steps
        .iter()
        .map(|step| {
            let findings: Vec<_> = step
                .findings
                .iter()
                .map(|f| {
                    json!({
                        "level": f.level.label(), "tool": f.tool, "code": f.code,
                        "message": f.message, "file": f.file, "line": f.line,
                    })
                })
                .collect();
            json!({
                "name": step.name, "command": step.command, "success": step.success,
                "seconds": step.duration.as_secs_f64(), "findings": findings,
                "notes": step.notes, "tail": step.tail,
            })
        })
        .collect();
    let value = json!({ "lane": lane, "lines": lines, "steps": steps });
    let dir = ci::workspace_root().join("target/digest");
    let written = std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join(format!("{lane}.json")), value.to_string()));
    if let Err(error) = written {
        eprintln!("warning: could not write the digest file: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(message: &str) -> Finding {
        Finding {
            level: Level::Error,
            tool: "rustc",
            code: None,
            message: message.to_string(),
            file: Some("a.rs".to_string()),
            line: Some(1),
        }
    }

    #[test]
    fn digest_reports_failure_once_per_finding() {
        let step = |name| Step {
            name,
            command: "cargo".to_string(),
            success: false,
            duration: Duration::ZERO,
            findings: vec![finding("boom")],
            notes: Vec::new(),
            tail: Vec::new(),
        };
        let lines = digest_lines("lane", &[step("clippy"), step("test")]);
        assert_eq!(lines[0], "lane: FAILED");
        let repeated = lines.iter().filter(|l| l.ends_with("boom")).count();
        assert_eq!(repeated, 1);
        assert!(lines.contains(&"error[rustc] a.rs:1 boom".to_string()));
    }

    #[test]
    fn pack_respects_the_limit() {
        let lines: Vec<String> = ["aaaa", "bbbb", "cccc"].map(String::from).to_vec();
        assert_eq!(pack(&lines, 9), ["aaaa\nbbbb", "cccc"]);
        assert_eq!(pack(&["abcdef".to_string()], 4), ["abcd"]);
    }
}
