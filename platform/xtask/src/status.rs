//! `cargo xtask status`: the derived documents and the consistency of the ledgers of both agents.

use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use crate::derived;
use crate::ledger::{self, Ledger};
use crate::report::{self, Finding, Level, Step};

const LEDGERS: [(&str, &str); 2] = [
    ("AGEN-1", "docs/progress/LEDGER.md"),
    ("AGEN-2", "docs/progress/LEDGER-METHODS.md"),
];

pub fn run(root: &Path) -> Result<ExitCode, String> {
    derived::write(root)?;
    Ok(report::publish("status", &[step(root)?]))
}

/// Summarises the ledgers; any inconsistent row fails the step.
pub fn step(root: &Path) -> Result<Step, String> {
    let start = Instant::now();
    let mut notes = Vec::new();
    let mut findings = Vec::new();
    for (agent, path) in LEDGERS {
        let text = match std::fs::read_to_string(root.join(path)) {
            Ok(text) => text,
            // AGEN-2 creates its ledger when it starts (protocol A.0-M).
            Err(error) if error.kind() == ErrorKind::NotFound && agent == "AGEN-2" => {
                notes.push(format!("{agent}: {path} does not exist yet"));
                continue;
            }
            Err(error) => return Err(format!("cannot read {path}: {error}")),
        };
        let ledger = ledger::parse(&text);
        notes.extend(summary(agent, &ledger));
        findings.extend(ledger.problems.into_iter().map(|(line, message)| Finding {
            level: Level::Error,
            tool: "ledger",
            code: None,
            message,
            file: Some(path.to_string()),
            line: Some(line),
        }));
    }
    Ok(Step {
        name: "ledger",
        command: "cargo xtask status".to_string(),
        success: findings.is_empty(),
        duration: start.elapsed(),
        findings,
        notes,
        tail: Vec::new(),
    })
}

/// Counts per status, then the active task of one ledger.
fn summary(agent: &str, ledger: &Ledger) -> Vec<String> {
    let counts: Vec<String> = ledger::STATUSES
        .iter()
        .map(|status| format!("{status} {}", ledger.count(status)))
        .collect();
    let mut lines = vec![format!("{agent}: {}", counts.join(", "))];
    lines.extend(
        ledger
            .tasks
            .iter()
            .filter(|task| task.status == "IN_PROGRESS")
            .map(|task| format!("{agent} active: {} {}", task.id, task.title)),
    );
    lines
}
