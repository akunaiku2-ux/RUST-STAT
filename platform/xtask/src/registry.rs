//! `contracts/v1/method-registry.json`, derived from section A.8 of the master prompt, and the
//! `registry-check` step that keeps the file, the additions and the engine catalog in agreement.
//!
//! `cargo xtask status` (workflow `autofix`) writes the file. Every count that A.8 states (summary
//! table, tier headings, family comments) must match the listed IDs. AGEN-2 lists added IDs in
//! `method-registry-additions.json`, in the same format. The status documents use the same
//! registration facts, while `registry-check` independently compares them with `list_methods`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Instant;

use serde_json::Value;
use stat_contract::{Catalog, CONTRACT_VERSION, MethodStatus, Priority, Tier};
use stat_data::method::MethodRegistry;

use crate::derived;
use crate::report::{Finding, Level, Step};

const REGISTRY: &str = "contracts/v1/method-registry.json";
const ADDITIONS: &str = "contracts/v1/method-registry-additions.json";
const PRIORITIES: [&str; 3] = ["P1", "P2", "P3"];
const TIERS: [&str; 5] = ["general", "econ", "causal", "sem", "script"];
const EXPECTED_TIERS: [(&str, [usize; 3]); 5] = [
    ("general", [50, 145, 209]),
    ("econ", [50, 99, 140]),
    ("causal", [15, 46, 62]),
    ("sem", [25, 20, 15]),
    ("script", [3, 3, 0]),
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    id: String,
    /// Index into `PRIORITIES`.
    priority: usize,
}

/// One row of the derived method-status documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StatusEntry {
    pub(crate) id: String,
    pub(crate) tier: String,
    pub(crate) family: String,
    pub(crate) priority: &'static str,
    pub(crate) status: &'static str,
    pub(crate) addition: bool,
}

/// Registration facts shared by the derived documents and the engine-catalog check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CatalogFacts {
    pub(crate) registry: usize,
    pub(crate) additions: usize,
    pub(crate) methods: Vec<StatusEntry>,
}

impl CatalogFacts {
    pub(crate) fn implemented(&self) -> usize {
        self.methods
            .iter()
            .filter(|method| method.status == "implemented")
            .count()
    }

    pub(crate) fn planned(&self) -> usize {
        self.methods
            .iter()
            .filter(|method| method.status == "planned")
            .count()
    }
}

/// Writes the registry file from the master prompt.
pub fn write(root: &Path) -> Result<(), String> {
    let prompt = derived::read(root, derived::PROMPT)?;
    let entries = parse(&prompt).map_err(|problems| problems.join("; "))?;
    baseline(&entries).map_err(|problems| problems.join("; "))?;
    derived::save(root, REGISTRY, &render(&entries))
}

/// Facts used to render STATUS and METHODS-STATUS. IDs come from the working-tree prompt and
/// additions; registration is called independently rather than read through `stat-api`'s embedded
/// registry, so generating documents does not mistake that embedded copy for the expected catalog.
pub(crate) fn facts(root: &Path) -> Result<CatalogFacts, String> {
    let (entries, added) = expected(root).map_err(|problems| {
        problems
            .into_iter()
            .map(|(file, problem)| format!("{file}: {problem}"))
            .collect::<Vec<_>>()
            .join("; ")
    })?;
    facts_for(&entries, &added).map_err(|problems| problems.join("; "))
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
    let (entries, added) = match expected(root) {
        Ok(expected) => expected,
        Err(problems) => return problems,
    };
    notes.push(summary("registry", &entries));
    notes.push(summary("additions", &added));
    for tier in TIERS {
        let prefix = format!("{tier}.");
        let [p1, p2, p3] = tally(&entries, &prefix);
        let total = p1 + p2 + p3;
        notes.push(format!("tier {tier}: {total} IDs (P1 {p1}, P2 {p2}, P3 {p3})"));
    }
    let families: HashSet<&str> = entries
        .iter()
        .filter_map(|entry| entry.id.rsplit_once('.').map(|(family, _)| family))
        .collect();
    notes.push(format!("families: {}", families.len()));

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

    let facts = match facts_for(&entries, &added) {
        Ok(facts) => facts,
        Err(found) => {
            problems.extend(found.into_iter().map(|problem| (REGISTRY, problem)));
            return problems;
        }
    };
    notes.push(format!(
        "catalog: {} IDs (registry {}; implemented {}, planned {}; additions {})",
        facts.methods.len(),
        facts.registry,
        facts.implemented(),
        facts.planned(),
        facts.additions
    ));
    // This also proves freshness of stat-api's compile-time copy: the committed registry was
    // checked against A.8 above, and the public catalog must now agree with those same independent
    // facts. A semantically stale build-script copy cannot pass merely by being embedded
    // successfully.
    match machine_catalog() {
        Ok(catalog) => {
            problems.extend(
                compare_catalog(&facts, &catalog)
                    .into_iter()
                    .map(|problem| (REGISTRY, problem)),
            );
        }
        Err(error) => problems.push((REGISTRY, error)),
    }
    problems.extend(derived::method_document_problems(root, &facts));
    problems
}

/// Reads and validates the prompt registry and the optional additions, without requiring the
/// generated registry file to be fresh first.
fn expected(root: &Path) -> Result<(Vec<Entry>, Vec<Entry>), Vec<(&'static str, String)>> {
    let prompt = derived::read(root, derived::PROMPT)
        .map_err(|error| vec![(derived::PROMPT, error)])?;
    let entries = parse(&prompt)
        .map_err(|problems| {
            problems
                .into_iter()
                .map(|problem| (derived::PROMPT, problem))
                .collect::<Vec<_>>()
        })?;
    baseline(&entries).map_err(|problems| {
        problems
            .into_iter()
            .map(|problem| (derived::PROMPT, problem))
            .collect::<Vec<_>>()
    })?;
    let added = match std::fs::read_to_string(root.join(ADDITIONS)) {
        Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(vec![(ADDITIONS, error.to_string())]),
        Ok(text) => additions(&text, &entries).map_err(|problems| {
            problems
                .into_iter()
                .map(|problem| (ADDITIONS, problem))
                .collect::<Vec<_>>()
        })?,
    };
    Ok((entries, added))
}

/// The pinned A.8 baseline. Additions are deliberately counted separately and do not alter it.
fn baseline(entries: &[Entry]) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    let total = tally(entries, "");
    if entries.len() != 882 || total != [143, 313, 426] {
        problems.push(format!(
            "A.8 baseline is 882 IDs with P1/P2/P3 [143, 313, 426], found {} IDs with {total:?}",
            entries.len()
        ));
    }
    for (tier, expected) in EXPECTED_TIERS {
        let prefix = format!("{tier}.");
        let found = tally(entries, &prefix);
        if found != expected {
            problems.push(format!(
                "A.8 tier {tier} requires P1/P2/P3 {expected:?}, found {found:?}"
            ));
        }
    }
    let families: HashSet<&str> = entries
        .iter()
        .filter_map(|entry| entry.id.rsplit_once('.').map(|(family, _)| family))
        .collect();
    if families.len() != 56 {
        problems.push(format!(
            "A.8 requires 56 tier/family pairs, found {}",
            families.len()
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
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

/// `<tier>.<family>.<method>` in lower-case snake case, with a tier defined by A.8.
fn is_id(id: &str) -> bool {
    let part = |part: &str| {
        part.starts_with(|c: char| c.is_ascii_lowercase())
            && part
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
    };
    let mut parts = id.split('.');
    let tier = parts.next();
    let valid_tier = tier.is_some_and(|tier| TIERS.contains(&tier));
    valid_tier
        && id.split('.').count() == 3
        && id.split('.').all(part)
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

/// Independently registers AGEN-2's methods. Duplicate registration and unknown IDs are errors,
/// never silently deduplicated into an apparently complete catalog.
fn registration() -> Result<BTreeSet<String>, String> {
    let (ids, problems) = std::panic::catch_unwind(|| {
        let mut methods = MethodRegistry::new();
        stat_methods::register_all(&mut methods);
        let ids = methods.methods().map(|method| method.id()).collect();
        let problems = methods.problems().to_vec();
        (ids, problems)
    })
    .map_err(|_| "stat_methods::register_all panicked".to_string())?;
    if problems.is_empty() {
        Ok(ids)
    } else {
        Err(format!("method registration: {}", problems.join("; ")))
    }
}

fn facts_for(entries: &[Entry], added: &[Entry]) -> Result<CatalogFacts, Vec<String>> {
    let registered = registration().map_err(|error| vec![error])?;
    expected_facts(entries, added, &registered)
}

/// Builds the status that C-002 defines: implemented exactly when a method is registered.
fn expected_facts(
    registry: &[Entry],
    additions: &[Entry],
    registered: &BTreeSet<String>,
) -> Result<CatalogFacts, Vec<String>> {
    let mut problems = Vec::new();
    let mut seen = HashSet::new();
    for entry in registry.iter().chain(additions) {
        if !seen.insert(entry.id.as_str()) {
            problems.push(format!("duplicate expected ID `{}`", entry.id));
        }
    }
    for id in registered {
        if !seen.contains(id.as_str()) {
            problems.push(format!("registered ID `{id}` is absent from registry/additions"));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    let methods = registry
        .iter()
        .chain(additions)
        .enumerate()
        .map(|(index, entry)| {
            let mut parts = entry.id.split('.');
            let tier = parts.next().unwrap_or_default().to_string();
            let family = parts.next().unwrap_or_default().to_string();
            let status = if registered.contains(&entry.id) {
                "implemented"
            } else {
                "planned"
            };
            StatusEntry {
                id: entry.id.clone(),
                tier,
                family,
                priority: PRIORITIES[entry.priority],
                status,
                addition: index >= registry.len(),
            }
        })
        .collect();
    Ok(CatalogFacts {
        registry: registry.len(),
        additions: additions.len(),
        methods,
    })
}

/// Calls the actual public engine surface, rather than reconstructing its output in xtask.
fn machine_catalog() -> Result<Catalog, String> {
    let answer = stat_api::list_methods();
    let value: Value = serde_json::from_str(&answer)
        .map_err(|error| format!("list_methods returned invalid JSON: {error}"))?;
    if !value["methods"].is_array() {
        let code = value["code"].as_str().unwrap_or("invalid response");
        let message = value["message_en"]
            .as_str()
            .or_else(|| value["message_id"].as_str())
            .unwrap_or("no catalog methods list");
        return Err(format!("list_methods returned {code}: {message}"));
    }
    serde_json::from_value(value).map_err(|error| format!("invalid list_methods catalog: {error}"))
}

/// Compares the actual engine catalog with the independent registry/registration facts.
fn compare_catalog(facts: &CatalogFacts, catalog: &Catalog) -> Vec<String> {
    let mut problems = Vec::new();
    if catalog.contract != CONTRACT_VERSION {
        problems.push(format!(
            "catalog contract is `{}`, expected `{CONTRACT_VERSION}`",
            catalog.contract
        ));
    }
    let mut actual = BTreeMap::new();
    for method in &catalog.methods {
        if actual.contains_key(method.id.as_str()) {
            problems.push(format!("duplicate catalog ID `{}`", method.id));
        } else {
            actual.insert(method.id.as_str(), method);
        }
    }
    let expected: HashSet<&str> = facts
        .methods
        .iter()
        .map(|method| method.id.as_str())
        .collect();
    for wanted in &facts.methods {
        let Some(method) = actual.get(wanted.id.as_str()) else {
            problems.push(format!("catalog is missing `{}`", wanted.id));
            continue;
        };
        if priority_name(method.priority) != wanted.priority {
            problems.push(format!(
                "`{}` has priority {}, expected {}",
                wanted.id,
                priority_name(method.priority),
                wanted.priority
            ));
        }
        let status = status_name(method.status);
        if status != wanted.status {
            problems.push(format!(
                "`{}` has catalog status {status}, expected {} from registration",
                wanted.id, wanted.status
            ));
        }
        if tier_name(method.tier) != Some(wanted.tier.as_str()) {
            problems.push(format!("`{}` has the wrong tier", wanted.id));
        }
        if method.family != wanted.family {
            problems.push(format!(
                "`{}` has family `{}`, expected `{}`",
                wanted.id, method.family, wanted.family
            ));
        }
    }
    for id in actual.keys() {
        if !expected.contains(id) {
            problems.push(format!("catalog has unexpected ID `{id}`"));
        }
    }
    problems
}

fn priority_name(priority: Priority) -> &'static str {
    match priority {
        Priority::P1 => "P1",
        Priority::P2 => "P2",
        Priority::P3 => "P3",
    }
}

fn status_name(status: MethodStatus) -> &'static str {
    match status {
        MethodStatus::Implemented => "implemented",
        MethodStatus::Planned => "planned",
    }
}

fn tier_name(tier: Tier) -> Option<&'static str> {
    match tier {
        Tier::General => Some("general"),
        Tier::Econ => Some("econ"),
        Tier::Causal => Some("causal"),
        Tier::Sem => Some("sem"),
        Tier::Script => Some("script"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use stat_contract::MethodDescriptor;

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

    fn small_facts() -> CatalogFacts {
        let entries = parse(&prompt(PROMPT)).expect("consistent");
        let registered = BTreeSet::from(["general.descriptives.summary".to_string()]);
        expected_facts(&entries, &[], &registered).expect("registration facts")
    }

    fn descriptor(id: &str, priority: Priority, status: MethodStatus) -> MethodDescriptor {
        let mut descriptor = MethodDescriptor::new(id, "Metode", "Method");
        descriptor.priority = priority;
        descriptor.status = status;
        descriptor
    }

    fn small_catalog() -> Catalog {
        Catalog {
            contract: CONTRACT_VERSION.to_string(),
            methods: vec![
                descriptor(
                    "general.descriptives.summary",
                    Priority::P1,
                    MethodStatus::Implemented,
                ),
                descriptor(
                    "general.descriptives.explore",
                    Priority::P2,
                    MethodStatus::Planned,
                ),
            ],
        }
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
        assert!(!is_id("unknown.descriptives.summary"));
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
    fn status_follows_registration_and_additions_stay_separate() {
        let entries = parse(&prompt(PROMPT)).expect("consistent");
        let added = additions(
            r#"{"methods": [{"id": "general.descriptives.moments", "priority": "P3"}]}"#,
            &entries,
        )
        .expect("new ID");
        let registered = BTreeSet::from([
            "general.descriptives.summary".to_string(),
            "general.descriptives.moments".to_string(),
        ]);
        let facts = expected_facts(&entries, &added, &registered).expect("facts");
        assert_eq!((facts.registry, facts.additions), (2, 1));
        assert_eq!((facts.implemented(), facts.planned()), (2, 1));
        assert_eq!(facts.methods[0].status, "implemented");
        assert_eq!(facts.methods[1].status, "planned");
        assert!(facts.methods[2].addition);
        assert_eq!(facts.methods[2].status, "implemented");
    }

    #[test]
    fn registration_cannot_introduce_an_unregistered_catalog_id() {
        let entries = parse(&prompt(PROMPT)).expect("consistent");
        let registered = BTreeSet::from(["general.descriptives.unknown".to_string()]);
        let problems = expected_facts(&entries, &[], &registered).expect_err("unknown ID");
        assert!(problems[0].contains("absent from registry/additions"));
    }

    #[test]
    fn actual_catalog_must_match_ids_priorities_tiers_and_status() {
        let facts = small_facts();
        assert_eq!(compare_catalog(&facts, &small_catalog()), &[] as &[String]);

        let mut broken = small_catalog();
        broken.contract = "2.0".to_string();
        broken.methods[0].priority = Priority::P2;
        broken.methods[0].status = MethodStatus::Planned;
        broken.methods[1].status = MethodStatus::Implemented;
        broken.methods[1].family = "wrong".to_string();
        broken.methods.push(descriptor(
            "general.descriptives.extra",
            Priority::P3,
            MethodStatus::Planned,
        ));
        let duplicate = broken.methods[0].clone();
        broken.methods.push(duplicate);
        let problems = compare_catalog(&facts, &broken).join("\n");
        for expected in [
            "catalog contract",
            "duplicate catalog ID",
            "has priority P2, expected P1",
            "expected implemented from registration",
            "expected planned from registration",
            "has family `wrong`",
            "catalog has unexpected ID `general.descriptives.extra`",
        ] {
            assert!(problems.contains(expected), "{expected}\n{problems}");
        }

        let mut missing = small_catalog();
        missing.methods.pop();
        assert!(
            compare_catalog(&facts, &missing)[0]
                .contains("catalog is missing `general.descriptives.explore`")
        );
    }

    #[test]
    fn the_prompt_of_this_repository_is_consistent() {
        let root = crate::ci::workspace_root();
        let prompt = derived::read(&root, derived::PROMPT).expect("prompt");
        let entries = parse(&prompt).expect("consistent");
        assert_eq!(entries.len(), 882);
        assert_eq!(tally(&entries, ""), [143, 313, 426]);
        assert_eq!(baseline(&entries), Ok(()));
    }

    #[test]
    fn the_actual_engine_catalog_of_this_repository_is_consistent() {
        let root = crate::ci::workspace_root();
        let facts = facts(&root).expect("registration facts");
        let catalog = machine_catalog().expect("engine catalog");
        assert_eq!(compare_catalog(&facts, &catalog), &[] as &[String]);
        assert_eq!(facts.registry, 882);
        assert_eq!(facts.methods.len(), 882 + facts.additions);
        assert_eq!(facts.implemented() + facts.planned(), facts.methods.len());
    }
}
