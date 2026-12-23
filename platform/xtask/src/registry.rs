//! `contracts/v1/method-registry.json`, derived from section A.8 of the master prompt, and the
//! `registry-check` step that keeps both in agreement (task P-042).
//!
//! `cargo xtask status` (workflow `autofix`) writes the file. Every count that A.8 states (summary
//! table, tier headings, family comments) must match the listed IDs. AGEN-2 lists added IDs in
//! `method-registry-additions.json`, in the same format.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Instant;

use serde_json::Value;

use crate::derived;
use crate::report::{Finding, Level, Step};

const REGISTRY: &str = "contracts/v1/method-registry.json";
const ADDITIONS: &str = "contracts/v1/method-registry-additions.json";
const PRIORITIES: [&str; 3] = ["P1", "P2", "P3"];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    id: String,
    /// Index into `PRIORITIES`.
    priority: usize,
}

/// Writes the registry file from the master prompt.
pub fn write(root: &Path) -> Result<(), String> {
    let prompt = derived::read(root, derived::PROMPT)?;
    let entries = parse(&prompt).map_err(|problems| problems.join("; "))?;
    derived::save(root, REGISTRY, &render(&entries))
}

/// The `registry-check` step of the fast lane.
pub fn step(root: &Path) -> Step {
    let start = Instant::now();
    let mut notes = Vec::new();
    let findings = check(root, &mut notes)
        .into_iter()
        .map(|(file, message)| Finding {
            level: Level::Error,
            tool: "registry-check",
            code: None,
            message,
            file: Some(file.to_string()),
            line: None,
        })
        .collect::<Vec<_>>();
    Step {
        name: "registry-check",
        command: "cargo xtask registry-check".to_string(),
        success: findings.is_empty(),
        duration: start.elapsed(),
        findings,
        notes,
        tail: Vec::new(),
    }
}

/// Problems as `(file, message)`.
fn check(root: &Path, notes: &mut Vec<String>) -> Vec<(&'static str, String)> {
    let prompt = match derived::read(root, derived::PROMPT) {
        Ok(prompt) => prompt,
        Err(error) => return vec![(derived::PROMPT, error)],
    };
    let entries = match parse(&prompt) {
        Ok(entries) => entries,
        Err(problems) => {
            return problems
                .into_iter()
                .map(|problem| (derived::PROMPT, problem))
                .collect();
        }
    };
    notes.push(summary("registry", &entries));
    let mut problems = Vec::new();
    match derived::read(root, REGISTRY) {
        // Line endings may differ in a Windows checkout.
        Ok(committed) if committed.replace("\r\n", "\n") == render(&entries) => {}
        Ok(_) => problems.push((
            REGISTRY,
            "differs from master prompt A.8: run `gh workflow run autofix.yml --ref <branch>`"
                .to_string(),
        )),
        Err(error) => problems.push((REGISTRY, error)),
    }
    match std::fs::read_to_string(root.join(ADDITIONS)) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            notes.push("additions: none".to_string());
        }
        Err(error) => problems.push((ADDITIONS, error.to_string())),
        Ok(text) => match additions(&text, &entries) {
            Ok(added) => notes.push(summary("additions", &added)),
            Err(found) => problems.extend(found.into_iter().map(|problem| (ADDITIONS, problem))),
        },
    }
    problems
}

fn summary(name: &str, entries: &[Entry]) -> String {
    let [p1, p2, p3] = tally(entries, "");
    format!("{name}: {} IDs (P1 {p1}, P2 {p2}, P3 {p3})", entries.len())
}

/// The IDs of A.8 in document order.
fn parse(prompt: &str) -> Result<Vec<Entry>, Vec<String>> {
    let Some(section) = section(prompt) else {
        return Err(vec![
            "there is no section A.8 before section A.9".to_string(),
        ]);
    };
    let mut entries = Vec::new();
    // Counts stated by the document, per ID prefix; the empty prefix is the whole registry.
    let mut stated: Vec<(String, [usize; 3])> = Vec::new();
    let mut problems = Vec::new();
    let mut in_block = false;
    for line in section.lines().map(str::trim_end) {
        if line.starts_with("```") {
            in_block = !in_block;
        } else if in_block {
            if let Some(comment) = line.strip_prefix("# ") {
                match comment.split_once(' ').zip(counts(comment)) {
                    Some(((family, _), counts)) => stated.push((format!("{family}."), counts)),
                    None => problems.push(format!("unreadable family comment `{line}`")),
                }
            } else if !line.is_empty() {
                match entry(line) {
                    Some(entry) => entries.push(entry),
                    None => problems.push(format!("unreadable ID line `{line}`")),
                }
            }
        } else if let Some(heading) = line.strip_prefix("### Tier `") {
            match heading.split_once('`').zip(counts(heading)) {
                Some(((tier, _), counts)) => stated.push((format!("{tier}."), counts)),
                None => problems.push(format!("unreadable tier heading `{line}`")),
            }
        } else if let Some((prefix, counts)) = table_row(line) {
            stated.push((prefix, counts));
        }
    }
    let mut ids = HashSet::new();
    for entry in &entries {
        if !ids.insert(entry.id.as_str()) {
            problems.push(format!("duplicate ID `{}`", entry.id));
        }
    }
    for (prefix, counts) in &stated {
        let found = tally(&entries, prefix);
        if found != *counts {
            let scope = if prefix.is_empty() {
                "the total"
            } else {
                prefix
            };
            problems.push(format!(
                "A.8 states P1/P2/P3 {counts:?} for {scope}, but lists {found:?}"
            ));
        }
    }
    let families: BTreeMap<&str, &str> = entries
        .iter()
        .filter_map(|entry| {
            entry
                .id
                .rsplit_once('.')
                .map(|(family, _)| (family, &*entry.id))
        })
        .collect();
    for (family, id) in families {
        if !stated
            .iter()
            .any(|(prefix, _)| prefix.strip_suffix('.') == Some(family))
        {
            problems.push(format!(
                "`{id}`: its family `{family}` has no count comment"
            ));
        }
    }
    if !stated.iter().any(|(prefix, _)| prefix.is_empty()) {
        problems.push("A.8 has no total row in its summary table".to_string());
    }
    if problems.is_empty() {
        Ok(entries)
    } else {
        Err(problems)
    }
}

/// The text from the heading of A.8 up to the heading of A.9.
fn section(prompt: &str) -> Option<&str> {
    let start = prompt.find("\n## A.8 ")?;
    let end = start + prompt[start..].find("\n## A.9 ")?;
    Some(&prompt[start..end])
}

/// `general.descriptives.summary [P1]`.
fn entry(line: &str) -> Option<Entry> {
    let (id, rest) = line.split_once(" [")?;
    let priority = rest.strip_suffix(']')?;
    let priority = PRIORITIES.iter().position(|known| *known == priority)?;
    is_id(id).then(|| Entry {
        id: id.to_string(),
        priority,
    })
}

/// `<tier>.<family>.<method>` in lower-case snake case.
fn is_id(id: &str) -> bool {
    let part = |part: &str| {
        part.starts_with(|c: char| c.is_ascii_lowercase())
            && part
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
    };
    id.split('.').count() == 3 && id.split('.').all(part)
}

/// The numbers after `P1`, `P2` and `P3` in a heading or comment.
fn counts(text: &str) -> Option<[usize; 3]> {
    let words: Vec<&str> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let mut found = [None; 3];
    for pair in words.windows(2) {
        if let Some(index) = PRIORITIES.iter().position(|known| *known == pair[0]) {
            found[index] = pair[1].parse().ok();
        }
    }
    Some([found[0]?, found[1]?, found[2]?])
}

/// A row of the summary table: `` | `general` | 50 | 145 | 209 | 404 | `` or the total row.
fn table_row(line: &str) -> Option<(String, [usize; 3])> {
    let cells: Vec<&str> = line
        .strip_prefix('|')?
        .strip_suffix('|')?
        .split('|')
        .map(|cell| cell.trim().trim_matches(['`', '*']))
        .collect();
    let [scope, p1, p2, p3, total] = cells.as_slice() else {
        return None;
    };
    let counts = [p1.parse().ok()?, p2.parse().ok()?, p3.parse().ok()?];
    let total: usize = total.parse().ok()?;
    if counts.iter().sum::<usize>() != total {
        return None;
    }
    let prefix = if *scope == "Total" {
        String::new()
    } else {
        format!("{scope}.")
    };
    Some((prefix, counts))
}

/// Number of IDs per priority whose ID starts with `prefix`.
fn tally(entries: &[Entry], prefix: &str) -> [usize; 3] {
    let mut counts = [0; 3];
    for entry in entries.iter().filter(|entry| entry.id.starts_with(prefix)) {
        counts[entry.priority] += 1;
    }
    counts
}

fn render(entries: &[Entry]) -> String {
    let mut out = String::from(
        "{\n  \"contract\": \"1.0\",\n  \"source\": \"docs/agent/MASTER_PROMPT.md, section A.8\",\n  \
         \"methods\": [\n",
    );
    for (entry, number) in entries.iter().zip(1..) {
        let comma = if number < entries.len() { "," } else { "" };
        // IDs hold only `[a-z0-9_.]`, so nothing needs escaping.
        let _ = writeln!(
            out,
            "    {{\"id\": \"{}\", \"priority\": \"{}\"}}{comma}",
            entry.id, PRIORITIES[entry.priority]
        );
    }
    out.push_str("  ]\n}\n");
    out
}

/// The entries of the additions file of AGEN-2; they must be new IDs.
fn additions(text: &str, registry: &[Entry]) -> Result<Vec<Entry>, Vec<String>> {
    let document: Value = serde_json::from_str(text).map_err(|error| vec![error.to_string()])?;
    let Some(methods) = document["methods"].as_array() else {
        return Err(vec!["`methods` must be a list".to_string()]);
    };
    let mut known: HashSet<&str> = registry.iter().map(|entry| entry.id.as_str()).collect();
    let mut added = Vec::new();
    let mut problems = Vec::new();
    for method in methods {
        let id = method["id"].as_str().filter(|id| is_id(id));
        let priority = method["priority"].as_str();
        let priority = priority.and_then(|p| PRIORITIES.iter().position(|known| *known == p));
        match (id, priority) {
            (Some(id), Some(priority)) => {
                if !known.insert(id) {
                    problems.push(format!("`{id}` is already listed"));
                }
                added.push(Entry {
                    id: id.to_string(),
                    priority,
                });
            }
            _ => problems.push(format!("needs a valid `id` and `priority`: {method}")),
        }
    }
    if problems.is_empty() {
        Ok(added)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROMPT: &str = "\
## A.8 REGISTRI
| Tier | P1 | P2 | P3 | Total |
|---|---|---|---|---|
| `general` | 1 | 1 | 0 | 2 |
| **Total** | **1** | **1** | **0** | **2** |

### Tier `general` (2 ID: P1 1, P2 1, P3 0)

```
# general.descriptives  (P1 1, P2 1, P3 0)
general.descriptives.summary [P1]
general.descriptives.explore [P2]
```

## A.9 Lain
";

    fn prompt(text: &str) -> String {
        format!("intro\n{text}")
    }

    #[test]
    fn reads_the_ids_and_priorities_of_section_a8() {
        let entries = parse(&prompt(PROMPT)).expect("consistent");
        assert_eq!(
            render(&entries),
            "{\n  \"contract\": \"1.0\",\n  \"source\": \"docs/agent/MASTER_PROMPT.md, section A.8\",\n  \
             \"methods\": [\n    {\"id\": \"general.descriptives.summary\", \"priority\": \"P1\"},\n    \
             {\"id\": \"general.descriptives.explore\", \"priority\": \"P2\"}\n  ]\n}\n"
        );
    }

    #[test]
    fn reports_counts_that_disagree_with_the_list() {
        let text = PROMPT.replace("explore [P2]", "explore [P3]");
        let problems = parse(&prompt(&text)).expect_err("counts differ");
        // Table row, total row, tier heading and family comment.
        assert_eq!(problems.len(), 4, "{problems:?}");
    }

    #[test]
    fn reports_duplicates_and_unreadable_lines() {
        let text = PROMPT
            .replace(
                "general.descriptives.explore [P2]",
                "general.descriptives.summary [P2]",
            )
            .replace("```\n# ", "```\nGeneral.x [P1]\n# ");
        let problems = parse(&prompt(&text)).expect_err("broken");
        assert!(
            problems.iter().any(|p| p.contains("duplicate")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("General.x")),
            "{problems:?}"
        );
    }

    #[test]
    fn accepts_new_ids_in_the_additions_file_only() {
        let registry = parse(&prompt(PROMPT)).expect("consistent");
        let new = r#"{"methods": [{"id": "general.descriptives.moments", "priority": "P2"}]}"#;
        assert_eq!(additions(new, &registry).expect("new").len(), 1);
        let known = r#"{"methods": [{"id": "general.descriptives.summary", "priority": "P1"}]}"#;
        assert!(additions(known, &registry).is_err());
        assert!(additions(r#"{"methods": [{"id": "x", "priority": "P1"}]}"#, &registry).is_err());
        assert!(additions("[]", &registry).is_err());
    }

    #[test]
    fn the_prompt_of_this_repository_is_consistent() {
        let root = crate::ci::workspace_root();
        let prompt = derived::read(&root, derived::PROMPT).expect("prompt");
        let entries = parse(&prompt).expect("consistent");
        assert_eq!(tally(&entries, ""), [143, 313, 426]);
    }
}
