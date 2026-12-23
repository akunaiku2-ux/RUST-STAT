//! Parser and consistency checks for the task tables in `docs/progress/LEDGER*.md`.

use std::collections::HashSet;

/// Status values a ledger row may carry.
pub const STATUSES: [&str; 5] = [
    "TODO",
    "IN_PROGRESS",
    "DONE",
    "BLOCKED_EXTERNAL",
    "DELEGATED:AGEN-2",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub topic: String,
    pub title: String,
    pub status: String,
    pub evidence: String,
}

#[derive(Debug, Default)]
pub struct Ledger {
    pub tasks: Vec<Task>,
    /// Line number and description of every inconsistency.
    pub problems: Vec<(u64, String)>,
}

impl Ledger {
    pub fn count(&self, status: &str) -> usize {
        self.tasks.iter().filter(|t| t.status == status).count()
    }
}

/// Reads the task rows of a ledger. Rows are `| ID | topic | task | notes | status | evidence |`;
/// lines whose first cell is not a task ID are ignored.
pub fn parse(text: &str) -> Ledger {
    let mut ledger = Ledger::default();
    let mut ids = HashSet::new();
    let mut active = 0;
    for (line, number) in text.lines().zip(1..) {
        let Some(cells) = split_row(line) else {
            continue;
        };
        if !cells.first().is_some_and(|id| is_task_id(id)) {
            continue;
        }
        let [id, topic, title, _, status, evidence] = cells.as_slice() else {
            let problem = format!("{}: expected 6 cells, found {}", cells[0], cells.len());
            ledger.problems.push((number, problem));
            continue;
        };
        if !ids.insert(id.clone()) {
            ledger
                .problems
                .push((number, format!("{id}: duplicate ID")));
        }
        if !STATUSES.contains(&status.as_str()) {
            let problem = format!("{id}: unknown status `{status}`");
            ledger.problems.push((number, problem));
        }
        if status == "IN_PROGRESS" {
            active += 1;
            if active > 1 {
                let problem = format!("{id}: only one task may be IN_PROGRESS");
                ledger.problems.push((number, problem));
            }
        }
        ledger.tasks.push(Task {
            id: id.clone(),
            topic: topic.clone(),
            title: title.replace("**", ""),
            status: status.clone(),
            evidence: evidence.clone(),
        });
    }
    ledger
}

/// Splits a Markdown table row on unescaped pipes and turns `\|` into `|`.
fn split_row(line: &str) -> Option<Vec<String>> {
    let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cell).trim().to_string()),
            _ => cell.push(c),
        }
    }
    cells.push(cell.trim().to_string());
    Some(cells)
}

/// `P-001`, `C-001M` or `A-001.1`.
fn is_task_id(cell: &str) -> bool {
    let Some((prefix, rest)) = cell.split_once('-') else {
        return false;
    };
    let mut parts = rest.split('.');
    let number = parts.next().unwrap_or_default();
    let number = number
        .strip_suffix(|c: char| c.is_ascii_uppercase())
        .unwrap_or(number);
    prefix.len() == 1
        && prefix.chars().all(|c| c.is_ascii_uppercase())
        && number.len() == 3
        && number.chars().all(|c| c.is_ascii_digit())
        && parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rows_with_escaped_pipes_and_skips_other_lines() {
        let ledger = parse(concat!(
            "| ID | Topi | Tugas | Catatan | Status | Bukti |\n",
            "|---|---|---|---|---|---|\n",
            "| P-030 | PLATFORM | **Purity** | `src\\|deps` | IN_PROGRESS | - |\n",
            "| C-001M | METHODS | Audit | - | DELEGATED:AGEN-2 | - |\n",
        ));
        assert!(ledger.problems.is_empty(), "{:?}", ledger.problems);
        let ids: Vec<&str> = ledger.tasks.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids, ["P-030", "C-001M"]);
        assert_eq!(ledger.tasks[0].title, "Purity");
        assert_eq!(ledger.count("IN_PROGRESS"), 1);
    }

    #[test]
    fn reports_inconsistent_rows() {
        let ledger = parse(concat!(
            "| P-001 | a | b | c | IN_PROGRESS | - |\n",
            "| P-001 | a | b | c | IN_PROGRESS | - |\n",
            "| A-001.1 | a | b | c | SKIPPED | - |\n",
            "| P-002 | a | b | TODO | - |\n",
        ));
        let lines: Vec<u64> = ledger.problems.iter().map(|(line, _)| *line).collect();
        assert_eq!(lines, [2, 2, 3, 4], "{:?}", ledger.problems);
    }

    #[test]
    fn repository_ledger_is_consistent() {
        let ledger = parse(include_str!("../../../docs/progress/LEDGER.md"));
        assert_eq!(ledger.problems, Vec::new());
        assert!(ledger.tasks.len() >= 287);
    }
}
