//! The files that `cargo xtask status` derives from the repository (master prompt D.9 and
//! protocol P.4): `docs/STATUS.md`, `docs/progress/METHODS-STATUS.md`, the status block of
//! `docs/agent/CONTEXT.md`, `docs/CHARTER.md`, `contracts/v1/method-registry.json`, and the
//! contract schemas/fixtures. Nobody edits them by hand.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::Path;

use serde_json::Value;

use crate::git::Repo;
use crate::ledger::{self, Ledger, STATUSES, Task};
use crate::{github, purity, quality, registry, schema};

pub const PROMPT: &str = "docs/agent/MASTER_PROMPT.md";
pub const CHARTER: &str = "docs/CHARTER.md";
const CONTEXT: &str = "docs/agent/CONTEXT.md";
const STATUS: &str = "docs/STATUS.md";
const METHODS_STATUS: &str = "docs/progress/METHODS-STATUS.md";
const BEGIN: &str = "<!-- status:begin -->";
const END: &str = "<!-- status:end -->";
const METHOD_BEGIN: &str = "<!-- method-catalog:begin -->";
const METHOD_END: &str = "<!-- method-catalog:end -->";
const METHOD_PRIORITIES: [&str; 3] = ["P1", "P2", "P3"];
const GENERATED: &str =
    "Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.";
/// Name, ledger and journal of each agent.
const AGENTS: [(&str, &str, &str); 2] = [
    (
        "AGEN-1",
        "docs/progress/LEDGER.md",
        "docs/progress/JOURNAL.md",
    ),
    (
        "AGEN-2",
        "docs/progress/LEDGER-METHODS.md",
        "docs/progress/JOURNAL-METHODS.md",
    ),
];
/// How many journal entries and upcoming tasks the summaries show.
const SHOWN: usize = 3;

/// Writes every derived document.
pub fn write(root: &Path) -> Result<(), String> {
    // Expected IDs come from the working-tree prompt/additions and status from an independent
    // `stat_methods::register_all` call, not from the registry embedded in `stat-api`. CI then
    // checks the actual `list_methods` surface on the resulting commit.
    let catalog = registry::facts(root)?;
    let mut agents = Vec::new();
    for (name, ledger, journal) in AGENTS {
        let agent = Agent::new(name, &optional(root, ledger)?, &optional(root, journal)?);
        agents.push(agent);
    }
    let facts = Facts {
        catalog,
        purity: [purity::src_step(root), purity::deps_step(root)]
            .map(|step| (step.name, step.success)),
        unsafe_code: unsafe_by_crate(root)?,
        issues: open_issues()
            .inspect_err(|error| println!("open issues unavailable: {error}"))
            .ok(),
    };
    save(root, STATUS, &status_document(&agents, &facts))?;
    save(
        root,
        METHODS_STATUS,
        &methods_document(&agents[1], &facts.catalog),
    )?;
    let context = with_block(&read(root, CONTEXT)?, &context_block(&agents))?;
    save(root, CONTEXT, &context)?;
    save(root, CHARTER, charter(&read(root, PROMPT)?)?)?;
    registry::write(root)?;
    schema::write(root)
}

/// Part A of the master prompt, from its heading up to the heading of part B.
pub fn charter(prompt: &str) -> Result<&str, String> {
    let heading = |part: &str| prompt.find(&format!("\n# BAGIAN {part}:")).map(|at| at + 1);
    match (heading("A"), heading("B")) {
        (Some(start), Some(end)) if start < end => Ok(&prompt[start..end]),
        _ => Err(format!("{PROMPT} has no part A before part B")),
    }
}

struct Agent {
    name: &'static str,
    ledger: Ledger,
    /// Journal headings, newest first.
    journal: Vec<String>,
}

impl Agent {
    fn new(name: &'static str, ledger: &str, journal: &str) -> Self {
        let mut journal: Vec<String> = journal
            .lines()
            .filter_map(|line| line.strip_prefix("## "))
            .filter(|title| title.starts_with(|c: char| c.is_ascii_digit()))
            .map(cell)
            .collect();
        journal.reverse();
        Self {
            name,
            ledger: ledger::parse(ledger),
            journal,
        }
    }

    fn with_status(&self, status: &'static str) -> impl Iterator<Item = &Task> {
        let tasks = self.ledger.tasks.iter();
        tasks.filter(move |task| task.status == status)
    }
}

/// What the ledgers do not say, read from the working tree and from GitHub.
struct Facts {
    catalog: registry::CatalogFacts,
    purity: [(&'static str, bool); 2],
    unsafe_code: BTreeMap<String, usize>,
    /// Open issues per label; `None` without access to GitHub.
    issues: Option<BTreeMap<String, usize>>,
}

/// Text that is safe inside a table cell or a list item.
fn cell(text: &str) -> String {
    let text: String = text.chars().filter(|&c| !quality::is_emoji(c)).collect();
    text.trim().replace('|', "\\|")
}

fn table(header: &[&str], rows: impl IntoIterator<Item = Vec<String>>) -> Vec<String> {
    let line = |cells: Vec<String>| format!("| {} |", cells.join(" | "));
    let header: Vec<String> = header.iter().map(|title| title.to_string()).collect();
    let rule = format!("|{}", "---|".repeat(header.len()));
    let mut lines = vec![line(header), rule];
    lines.extend(rows.into_iter().map(line));
    lines
}

fn section(out: &mut Vec<String>, title: &str, body: Vec<String>) {
    out.push(format!("## {title}"));
    out.push(String::new());
    if body.is_empty() {
        out.push("Tidak ada.".to_string());
    } else {
        out.extend(body);
    }
    out.push(String::new());
}

fn document(title: &str) -> Vec<String> {
    vec![
        format!("# {title}"),
        String::new(),
        GENERATED.to_string(),
        String::new(),
    ]
}

fn counts(agents: &[&Agent]) -> Vec<String> {
    let mut header = vec!["Ledger"];
    header.extend(STATUSES);
    let rows = agents.iter().map(|agent| {
        let mut row = vec![agent.name.to_string()];
        row.extend(STATUSES.iter().map(|s| agent.ledger.count(s).to_string()));
        row
    });
    table(&header, rows)
}

/// Done and open tasks per topic, in ledger order; delegated rows are not counted.
fn topics(agent: &Agent) -> Vec<String> {
    let mut topics: Vec<(&str, usize, usize)> = Vec::new();
    for task in &agent.ledger.tasks {
        if task.status.starts_with("DELEGATED") {
            continue;
        }
        let done = usize::from(task.status == "DONE");
        match topics.iter_mut().find(|(topic, ..)| *topic == task.topic) {
            Some((_, finished, open)) => {
                *finished += done;
                *open += 1 - done;
            }
            None => topics.push((task.topic.as_str(), done, 1 - done)),
        }
    }
    let rows = topics
        .iter()
        .map(|(topic, done, open)| vec![cell(topic), done.to_string(), open.to_string()]);
    table(&["Topi", "DONE", "Belum"], rows)
}

fn names<'a>(tasks: impl Iterator<Item = &'a Task>, separator: &str) -> Option<String> {
    let names: Vec<String> = tasks
        .map(|task| format!("{} {}", task.id, cell(&task.title)))
        .collect();
    (!names.is_empty()).then(|| names.join(separator))
}

fn binary_baseline_rows() -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for baseline in purity::exe::BINARY_BASELINES {
        rows.push(vec![
            format!(
                "Ukuran/hash biner {} ({})",
                baseline.target, baseline.profile
            ),
            format!("{} bytes; SHA-256 `{}`", baseline.bytes, baseline.sha256),
        ]);
        let startup = baseline.startup_us.map_or_else(
            || "belum diukur (P-010)".to_string(),
            |micros| {
                format!(
                    "{} ms; metric `WaitForInputIdle`; {}",
                    crate::startup::milliseconds(micros),
                    baseline.evidence
                )
            },
        );
        rows.push(vec![
            format!("Waktu mulai {} ({})", baseline.target, baseline.profile),
            startup,
        ]);
    }
    rows
}

fn status_document(agents: &[Agent], facts: &Facts) -> String {
    let mut out = document("STATUS proyek Nalar");
    let all: Vec<&Agent> = agents.iter().collect();
    section(&mut out, "Tugas per ledger", counts(&all));
    if let Some(agent) = agents.first() {
        section(&mut out, "Tugas AGEN-1 per topi", topics(agent));
    }
    let rows = agents.iter().map(|agent| {
        let active = names(agent.with_status("IN_PROGRESS"), "; ");
        let next = names(agent.with_status("TODO").take(SHOWN), "; ");
        vec![
            agent.name.to_string(),
            active.unwrap_or_else(|| "-".to_string()),
            next.unwrap_or_else(|| "-".to_string()),
        ]
    });
    section(
        &mut out,
        "Aktif dan berikutnya",
        table(&["Agen", "Aktif", "Berikutnya"], rows),
    );
    let journal = agents.iter().flat_map(|agent| {
        let entries = agent.journal.iter().take(SHOWN);
        entries.map(move |entry| format!("- {}: {entry}", agent.name))
    });
    section(&mut out, "Jurnal terakhir", journal.collect());

    let purity = facts.purity.iter().map(|(check, passed)| {
        let result = if *passed { "lulus" } else { "gagal" };
        vec![format!("`{check}`"), result.to_string()]
    });
    // Rows that wait for the task that produces their data.
    let pending = [("Verifikasi referensi", "belum ada (P-011, P-012)")];
    let pending = pending
        .iter()
        .map(|(name, value)| vec![name.to_string(), value.to_string()]);
    let baselines = binary_baseline_rows();
    section(
        &mut out,
        "Mutu",
        table(&["Ukuran", "Nilai"], purity.chain(pending).chain(baselines)),
    );
    section(
        &mut out,
        "Katalog metode",
        marked(&method_catalog(&facts.catalog)),
    );
    let unsafe_code = facts
        .unsafe_code
        .iter()
        .map(|(dir, found)| vec![format!("`{dir}`"), found.to_string()]);
    section(
        &mut out,
        "Kata kunci `unsafe` per crate",
        table(&["Crate", "Jumlah"], unsafe_code),
    );
    let issues = match &facts.issues {
        None => vec!["Tidak tersedia pada run ini.".to_string()],
        Some(issues) if issues.is_empty() => vec!["Tidak ada Issue terbuka berlabel.".to_string()],
        Some(issues) => {
            let rows = issues
                .iter()
                .map(|(label, open)| vec![format!("`{}`", cell(label)), open.to_string()]);
            table(&["Label", "Issue"], rows)
        }
    };
    section(&mut out, "Issue terbuka per label", issues);
    out.join("\n")
}

fn methods_document(agent: &Agent, catalog: &registry::CatalogFacts) -> String {
    let mut out = document("Status metode (AGEN-2)");
    out.push(
        "Data referensi independen tetap milik P-011/P-012 dan integrasi UI otomatis milik A-037. \
         Jumlah additions dilaporkan terpisah dan tidak mengubah baseline 882 ID A.8."
            .to_string(),
    );
    out.push(String::new());
    section(
        &mut out,
        "Katalog mesin per ID",
        marked(&method_catalog(catalog)),
    );
    section(&mut out, "Tugas", counts(&[agent]));
    let active: Vec<String> = agent
        .with_status("IN_PROGRESS")
        .map(|task| format!("- {} {}", task.id, cell(&task.title)))
        .collect();
    section(&mut out, "Aktif", active);
    let done = agent
        .with_status("DONE")
        .map(|task| vec![task.id.clone(), cell(&task.title), cell(&task.evidence)]);
    section(&mut out, "Selesai", table(&["ID", "Tugas", "Bukti"], done));
    out.join("\n")
}

/// Counts used in both derived documents. The main registry and AGEN-2 additions never share a
/// subtotal, so an addition cannot silently change the pinned A.8 baseline.
fn method_summary(catalog: &registry::CatalogFacts) -> Vec<String> {
    let count = |addition: Option<bool>, priority: Option<&str>, status: &str| {
        catalog
            .methods
            .iter()
            .filter(|method| addition.is_none_or(|wanted| method.addition == wanted))
            .filter(|method| priority.is_none_or(|wanted| method.priority == wanted))
            .filter(|method| method.status == status)
            .count()
    };
    let total = |addition: Option<bool>, priority: Option<&str>| {
        count(addition, priority, "implemented") + count(addition, priority, "planned")
    };
    let overall = [
        ("A.8", Some(false)),
        ("Additions AGEN-2", Some(true)),
        ("Katalog total", None),
    ]
    .into_iter()
    .map(|(name, addition)| {
        vec![
            name.to_string(),
            count(addition, None, "implemented").to_string(),
            count(addition, None, "planned").to_string(),
            total(addition, None).to_string(),
        ]
    })
    .collect::<Vec<_>>();
    let mut lines = vec![
        "`implemented` berarti metode ada dalam registrasi mesin (C-002); `planned` berarti belum ada."
            .to_string(),
        "Ini status katalog, bukan klaim seluruh DoI B.8 atau release readiness.".to_string(),
        String::new(),
    ];
    lines.extend(table(
        &["Cakupan", "implemented", "planned", "Total"],
        overall,
    ));
    lines.push(String::new());
    let priorities = METHOD_PRIORITIES
        .iter()
        .map(|priority| Some(*priority))
        .chain([None])
        .map(|priority| {
            let name = priority.unwrap_or("Total");
            vec![
                name.to_string(),
                count(Some(false), priority, "implemented").to_string(),
                count(Some(false), priority, "planned").to_string(),
                count(Some(true), priority, "implemented").to_string(),
                count(Some(true), priority, "planned").to_string(),
                total(None, priority).to_string(),
            ]
        })
        .collect::<Vec<_>>();
    lines.extend(table(
        &[
            "Prioritas",
            "A.8 implemented",
            "A.8 planned",
            "Additions implemented",
            "Additions planned",
            "Total",
        ],
        priorities,
    ));
    lines
}

/// The complete generated catalog: summary counts followed by one row per ID. Both status
/// documents contain this same marked block so neither can drift independently.
fn method_catalog(catalog: &registry::CatalogFacts) -> Vec<String> {
    let mut lines = method_summary(catalog);
    lines.push(String::new());
    lines.extend(method_rows(catalog));
    lines
}

/// One row per registry/addition ID, in the same order as the engine catalog contract.
fn method_rows(catalog: &registry::CatalogFacts) -> Vec<String> {
    let rows = catalog.methods.iter().map(|method| {
        vec![
            format!("`{}`", cell(&method.id)),
            cell(&method.tier),
            cell(&method.family),
            method.priority.to_string(),
            format!("`{}`", method.status),
            (if method.addition { "additions" } else { "A.8" }).to_string(),
        ]
    });
    table(
        &[
            "ID",
            "Tier",
            "Famili",
            "Prioritas",
            "Status katalog",
            "Sumber",
        ],
        rows,
    )
}

/// Adds exactly one pair of drift-check markers around generated catalog lines.
fn marked(lines: &[String]) -> Vec<String> {
    let mut marked = vec![METHOD_BEGIN.to_string()];
    marked.extend(lines.iter().cloned());
    marked.push(METHOD_END.to_string());
    marked
}

/// Returns the single marked block, rejecting missing, duplicate or out-of-order markers.
fn method_block(text: &str) -> Option<&str> {
    let start = text.find(METHOD_BEGIN)?;
    if text[..start].contains(METHOD_END) {
        return None;
    }
    let body = start + METHOD_BEGIN.len();
    if text[body..].contains(METHOD_BEGIN) {
        return None;
    }
    let end = body + text[body..].find(METHOD_END)?;
    if text[end + METHOD_END.len()..].contains(METHOD_END) {
        return None;
    }
    Some(&text[start..end + METHOD_END.len()])
}

/// Checks only the deterministic catalog blocks. Issue counts and ledger prose elsewhere in the
/// documents may change independently and therefore are not byte-compared here.
pub(crate) fn method_document_problems(
    root: &Path,
    catalog: &registry::CatalogFacts,
) -> Vec<(&'static str, String)> {
    let expected = [
        (STATUS, marked(&method_catalog(catalog))),
        (METHODS_STATUS, marked(&method_catalog(catalog))),
    ];
    let mut problems = Vec::new();
    for (path, lines) in expected {
        let expected = lines.join("\n");
        match derived_text(root, path) {
            Ok(text) => match method_block(&text) {
                Some(found) if found == expected => {}
                Some(_) => problems.push((
                    path,
                    "method catalog block is stale: run `gh workflow run autofix.yml --ref <branch>`"
                        .to_string(),
                )),
                None => problems.push((
                    path,
                    "method catalog markers are missing, duplicate or out of order".to_string(),
                )),
            },
            Err(error) => problems.push((path, error)),
        }
    }
    problems
}

fn derived_text(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(path)).map_err(|error| format!("cannot read {path}: {error}"))
}

/// The short form for the working memory of AGEN-1.
fn context_block(agents: &[Agent]) -> Vec<String> {
    let mut lines: Vec<String> = agents
        .iter()
        .map(|agent| {
            let ids = |tasks: Vec<&Task>| {
                let ids: Vec<&str> = tasks.iter().map(|task| task.id.as_str()).collect();
                if ids.is_empty() {
                    "-".to_string()
                } else {
                    ids.join(", ")
                }
            };
            let count = |status| agent.ledger.count(status);
            format!(
                "- {}: DONE {}, TODO {}, BLOCKED_EXTERNAL {}; aktif: {}; berikutnya: {}.",
                agent.name,
                count("DONE"),
                count("TODO"),
                count("BLOCKED_EXTERNAL"),
                ids(agent.with_status("IN_PROGRESS").collect()),
                ids(agent.with_status("TODO").take(SHOWN).collect()),
            )
        })
        .collect();
    let latest = agents.iter().filter_map(|agent| {
        let entry = agent.journal.first()?;
        Some(format!("- Jurnal terakhir {}: {entry}.", agent.name))
    });
    lines.extend(latest);
    lines
}

/// Replaces the text between the status markers.
fn with_block(text: &str, block: &[String]) -> Result<String, String> {
    let missing = |marker: &str| format!("{CONTEXT} has no `{marker}`");
    let (head, rest) = text.split_once(BEGIN).ok_or_else(|| missing(BEGIN))?;
    let (_, tail) = rest.split_once(END).ok_or_else(|| missing(END))?;
    Ok(format!(
        "{head}{BEGIN}\n\n{}\n\n{END}{tail}",
        block.join("\n")
    ))
}

/// Occurrences of the `unsafe` keyword in the `.rs` files of each crate (master prompt D.7).
fn unsafe_by_crate(root: &Path) -> Result<BTreeMap<String, usize>, String> {
    let listing = Repo { root }.run(&["ls-files", "-z"])?;
    let files: Vec<&str> = listing.split('\0').collect();
    let mut counts: BTreeMap<String, usize> = files
        .iter()
        .filter_map(|path| path.strip_suffix("/Cargo.toml"))
        .map(|dir| (dir.to_string(), 0))
        .collect();
    for path in files.iter().filter(|path| path.ends_with(".rs")) {
        let within = |dir: &&String| {
            let rest = path.strip_prefix(dir.as_str());
            rest.is_some_and(|rest| rest.starts_with('/'))
        };
        // The innermost crate that holds the file.
        let owner = counts.keys().filter(within).max_by_key(|dir| dir.len());
        if let Some(dir) = owner.cloned() {
            let found = unsafe_count(&read(root, path)?);
            *counts.entry(dir).or_default() += found;
        }
    }
    Ok(counts)
}

/// Occurrences of the keyword `unsafe` outside comments and literals.
fn unsafe_count(source: &str) -> usize {
    let bytes = source.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || !b.is_ascii();
    let (mut index, mut count) = (0, 0);
    while index < bytes.len() {
        let rest = &bytes[index..];
        index += if rest.starts_with(b"//") {
            rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len())
        } else if rest.starts_with(b"/*") {
            block_comment(rest)
        } else if rest[0] == b'"' {
            string(rest)
        } else if rest[0] == b'\'' {
            character(rest)
        } else if is_word(rest[0]) {
            let length = rest.iter().position(|&b| !is_word(b)).unwrap_or(rest.len());
            let (word, after) = rest.split_at(length);
            if word == b"unsafe" {
                count += 1;
            }
            // `r"..."`, `br"..."` and `cr#"..."#` have no escapes.
            if matches!(word, b"r" | b"br" | b"cr") {
                length + raw_string(after)
            } else {
                length
            }
        } else {
            1
        };
    }
    count
}

/// Length of a block comment, which may nest.
fn block_comment(rest: &[u8]) -> usize {
    let (mut index, mut depth) = (0, 0);
    while index < rest.len() {
        if rest[index..].starts_with(b"/*") {
            depth += 1;
            index += 2;
        } else if rest[index..].starts_with(b"*/") {
            depth -= 1;
            index += 2;
            if depth == 0 {
                break;
            }
        } else {
            index += 1;
        }
    }
    index
}

fn string(rest: &[u8]) -> usize {
    let mut index = 1;
    while index < rest.len() {
        match rest[index] {
            b'\\' => index += 2,
            b'"' => return index + 1,
            _ => index += 1,
        }
    }
    rest.len()
}

/// Length of the raw string after its prefix, or 0 when the prefix starts no string.
fn raw_string(rest: &[u8]) -> usize {
    let hashes = rest.iter().take_while(|&&b| b == b'#').count();
    if rest.get(hashes) != Some(&b'"') {
        return 0;
    }
    let mut close = vec![b'"'];
    close.resize(hashes + 1, b'#');
    let body = &rest[hashes + 1..];
    let end = body.windows(close.len()).position(|window| window == close);
    end.map_or(rest.len(), |at| hashes + 1 + at + close.len())
}

/// Length of a character literal, or 1 for the quote of a lifetime.
fn character(rest: &[u8]) -> usize {
    if rest.get(1) == Some(&b'\\') {
        let end = rest.iter().skip(3).position(|&b| b == b'\'');
        return end.map_or(rest.len(), |at| at + 4);
    }
    // One character of up to four bytes, then the closing quote.
    let end = (2..=5).find(|&at| rest.get(at) == Some(&b'\''));
    match end {
        Some(at) if std::str::from_utf8(&rest[1..at]).is_ok_and(|c| c.chars().count() == 1) => {
            at + 1
        }
        _ => 1,
    }
}

/// Open issues per label; pull requests are not counted.
fn open_issues() -> Result<BTreeMap<String, usize>, String> {
    let repository = std::env::var("GITHUB_REPOSITORY")
        .map_err(|_| "GITHUB_REPOSITORY is not set".to_string())?;
    let path = format!("repos/{repository}/issues?state=open&per_page=100");
    let list: Vec<Value> = serde_json::from_str(&github::gh(&["api", &path])?)
        .map_err(|error| format!("invalid issue list: {error}"))?;
    Ok(count_labels(&list))
}

fn count_labels(issues: &[Value]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    let issues = issues.iter().filter(|i| i.get("pull_request").is_none());
    for label in issues.flat_map(|issue| issue["labels"].as_array().into_iter().flatten()) {
        if let Some(name) = label["name"].as_str() {
            *counts.entry(name.to_string()).or_insert(0) += 1;
        }
    }
    counts
}

pub(crate) fn read(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(path)).map_err(|error| format!("cannot read {path}: {error}"))
}

/// The content of a file that an agent creates only when it starts.
fn optional(root: &Path, path: &str) -> Result<String, String> {
    match std::fs::read_to_string(root.join(path)) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        result => result.map_err(|error| format!("cannot read {path}: {error}")),
    }
}

pub(crate) fn save(root: &Path, path: &str, content: &str) -> Result<(), String> {
    let file = root.join(path);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("cannot write {path}: {error}"))?;
    }
    std::fs::write(file, content).map_err(|error| format!("cannot write {path}: {error}"))?;
    println!("wrote {path}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEDGER: &str = "\
| P-001 | PLATFORM | **Audit** | - | DONE | PR #2 |
| P-002 | PLATFORM | a\\|b | - | IN_PROGRESS | - |
| C-101 | METHODS | Metode | - | DELEGATED:AGEN-2 | - |
| A-001 | APP | Studi | - | TODO | - |
";

    fn agents() -> [Agent; 2] {
        let journal = "# JOURNAL\n\n## 2026-01-01 00:00 UTC, P-000\n\n## Catatan\n\n\
                       ## 2026-01-02 00:00 UTC, P-001\n";
        [
            Agent::new("AGEN-1", LEDGER, journal),
            Agent::new("AGEN-2", "", ""),
        ]
    }

    fn catalog() -> registry::CatalogFacts {
        registry::CatalogFacts {
            registry: 1,
            additions: 1,
            methods: vec![
                registry::StatusEntry {
                    id: "general.descriptives.summary".to_string(),
                    tier: "general".to_string(),
                    family: "descriptives".to_string(),
                    priority: "P1",
                    status: "implemented",
                    addition: false,
                },
                registry::StatusEntry {
                    id: "general.descriptives.moments".to_string(),
                    tier: "general".to_string(),
                    family: "descriptives".to_string(),
                    priority: "P2",
                    status: "planned",
                    addition: true,
                },
            ],
        }
    }

    fn facts() -> Facts {
        Facts {
            catalog: catalog(),
            purity: [("purity src", true), ("purity deps", false)],
            unsafe_code: BTreeMap::from([("platform/xtask".to_string(), 0)]),
            issues: Some(BTreeMap::from([("for:agent2".to_string(), 2)])),
        }
    }

    #[test]
    fn summarises_the_ledgers() {
        let facts = facts();
        let text = status_document(&agents(), &facts);
        for line in [
            "| AGEN-1 | 1 | 1 | 1 | 0 | 1 |",
            "| PLATFORM | 1 | 1 |",
            "| APP | 0 | 1 |",
            "| AGEN-1 | P-002 a\\|b | A-001 Studi |",
            "- AGEN-1: 2026-01-02 00:00 UTC, P-001",
            "| `purity deps` | gagal |",
            "| Ukuran/hash biner x86_64-pc-windows-msvc (debug) | 1800704 bytes; SHA-256 `278dd4daf75f408480354257deac910c7ed613fb0c55fde5511ed41571897bce` |",
            "| Ukuran/hash biner aarch64-pc-windows-msvc (debug) | 1446400 bytes; SHA-256 `b79ee0b52ce6bac5f1147ac9e1eefe76375c3424557734b5777f40a674e9679a` |",
            concat!(
                "| Waktu mulai x86_64-pc-windows-msvc (debug) | 61.982 ms; metric `WaitForInputIdle`; ",
                "P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264704; intentional portable product change; supersedes P-010-DEBUG-X64-BASELINE-003 |"
            ),
            concat!(
                "| Waktu mulai aarch64-pc-windows-msvc (debug) | 215.573 ms; metric `WaitForInputIdle`; ",
                "P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264712; intentional portable product change; supersedes P-010-DEBUG-ARM64-BASELINE-003 |"
            ),
            "| `platform/xtask` | 0 |",
            "| `for:agent2` | 2 |",
            "| A.8 | 1 | 0 | 1 |",
            "| Additions AGEN-2 | 0 | 1 | 1 |",
            "| Katalog total | 1 | 1 | 2 |",
        ] {
            assert!(text.lines().any(|l| l == line), "{line}\n{text}");
        }
        assert!(!text.contains("| METHODS |"), "{text}");
        assert!(!text.contains("belum ada biner (P-009, P-010)"), "{text}");
        assert!(text.ends_with("|\n") && !text.contains("\n\n\n"), "{text}");
        let methods = methods_document(&agents()[0], &facts.catalog);
        assert!(
            methods.contains("\n| P-001 | Audit | PR #2 |\n"),
            "{methods}"
        );
        let expected = marked(&method_catalog(&facts.catalog)).join("\n");
        for document in [&text, &methods] {
            assert!(document.contains(
                "| `general.descriptives.summary` | general | descriptives | P1 | `implemented` | A.8 |"
            ));
            assert!(document.contains(
                "| `general.descriptives.moments` | general | descriptives | P2 | `planned` | additions |"
            ));
            assert_eq!(method_block(document), Some(expected.as_str()));
        }
    }

    #[test]
    fn method_markers_reject_duplicates_and_disorder() {
        let block = marked(&["| A | B |".to_string()]).join("\n");
        assert_eq!(method_block(&block), Some(block.as_str()));
        assert_eq!(method_block(&format!("{block}\n{block}")), None);
        assert_eq!(method_block(&format!("{METHOD_END}\n{block}")), None);
        assert_eq!(method_block("no markers"), None);
    }

    #[test]
    fn catalog_drift_is_checked_in_both_status_documents() {
        let root = std::env::temp_dir().join(format!("xtask-catalog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("docs/progress")).expect("directories");
        let catalog = catalog();
        let block = marked(&method_catalog(&catalog)).join("\n");
        let write = |path: &str, text: &str| {
            std::fs::write(root.join(path), text).expect("status document");
        };
        for path in [STATUS, METHODS_STATUS] {
            write(path, &format!("# status\n\n{block}\n"));
        }
        assert!(method_document_problems(&root, &catalog).is_empty());

        write(
            STATUS,
            &format!("# status\n\n{}\n", block.replace("P1", "P3")),
        );
        let problems = method_document_problems(&root, &catalog);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].0, STATUS);
        write(STATUS, &format!("# status\n\n{block}\n"));
        write(
            METHODS_STATUS,
            &format!("# status\n\n{}\n", block.replace("P2", "P3")),
        );
        let problems = method_document_problems(&root, &catalog);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].0, METHODS_STATUS);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn replaces_the_status_block_of_the_context() {
        let block = context_block(&agents());
        assert_eq!(
            block[0],
            "- AGEN-1: DONE 1, TODO 1, BLOCKED_EXTERNAL 0; aktif: P-002; berikutnya: A-001."
        );
        let text = format!("a\n{BEGIN}\nold\n{END}\nb\n");
        let updated = with_block(&text, &block[..1]).expect("markers");
        assert_eq!(updated, format!("a\n{BEGIN}\n\n{}\n\n{END}\nb\n", block[0]));
        assert!(with_block("no markers", &block).is_err());
    }

    #[test]
    fn extracts_part_a_of_the_prompt() {
        let prompt = "intro\n# BAGIAN A: x\n\ntext\n\n---\n\n# BAGIAN B: y\n";
        assert_eq!(charter(prompt), Ok("# BAGIAN A: x\n\ntext\n\n---\n\n"));
        assert!(charter("# BAGIAN B: y\n").is_err());
    }

    #[test]
    fn counts_unsafe_outside_comments_and_literals() {
        let source = r##"
// unsafe
/* unsafe /* unsafe */ unsafe */
let a = "unsafe \" unsafe";
let b = r#"unsafe " unsafe"#;
let c = ['"', '\'', '\\', 'é'];
fn f<'a>(x: &'a str) -> &'a str { unsafe { x } }
unsafe fn g() {}
let unsafe_count = 1;
"##;
        assert_eq!(unsafe_count(source), 2);
    }

    #[test]
    fn counts_labels_of_issues_only() {
        let issues = serde_json::json!([
            {"labels": [{"name": "a"}, {"name": "b"}]},
            {"labels": [{"name": "a"}]},
            {"labels": [{"name": "a"}], "pull_request": {}},
        ]);
        let list = issues.as_array().expect("array");
        let counts = BTreeMap::from([("a".to_string(), 2), ("b".to_string(), 1)]);
        assert_eq!(count_labels(list), counts);
    }
}
