//! Checks on every tracked file: the `.editorconfig` rules, parsing, size, the forbidden names and
//! patterns of A.12 and the table cells that GitHub splits.

use std::collections::BTreeSet;
use std::path::Path;

use yaml_rust2::YamlLoader;

use super::{Checked, problem};
use crate::git::Repo;
use crate::ownership;
use crate::report::Finding;

/// Larger files belong in release assets or a data source, not in the repository.
const MAX_BYTES: usize = 1024 * 1024;

pub fn check(
    root: &Path,
    tracked: &[&str],
    frozen: &BTreeSet<String>,
    commits: &[String],
) -> Result<Checked, String> {
    let config = std::fs::read_to_string(root.join(".editorconfig"))
        .map_err(|error| format!("cannot read .editorconfig: {error}"))?;
    let config = EditorConfig::parse(&config);
    let mut checked = Checked::default();
    for &path in tracked {
        let content = std::fs::read(root.join(path))
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        if let Some(message) = name_problem(path) {
            checked
                .scoped
                .push(problem("name", Some(path), None, message.to_string()));
        }
        if content.len() > MAX_BYTES {
            let message = format!("{} bytes, more than 1 MiB", content.len());
            checked
                .scoped
                .push(problem("size", Some(path), None, message));
        }
        // Images and fonts have no lines.
        if content.contains(&0) {
            continue;
        }
        let text = String::from_utf8_lossy(&content);
        if let Some(message) = parse_problem(path, &text) {
            checked
                .strict
                .push(problem("parse", Some(path), None, message));
        }
        checked
            .scoped
            .extend(config.problems(path, &content, &text));
        if !frozen.contains(path) {
            checked.scoped.extend(prose_problems(path, &text));
        }
    }
    checked.strict.extend(commit_problems(root, commits)?);
    Ok(checked)
}

/// Commits of agents have no emoji; commits of people and bots are left alone.
fn commit_problems(root: &Path, commits: &[String]) -> Result<Vec<Finding>, String> {
    let repo = Repo { root };
    let mut findings = Vec::new();
    for sha in commits {
        let commit = repo.commit(sha)?;
        let message = repo.run(&["log", "-1", "--format=%B", sha, "--"])?;
        if !commit.workstreams.is_empty() && message.chars().any(is_emoji) {
            let message = format!("commit {} has an emoji (A.12)", commit.short());
            findings.push(problem("emoji", None, None, message));
        }
    }
    Ok(findings)
}

/// Backup, scratch and catch-all names (A.12 and D.9).
fn name_problem(path: &str) -> Option<&'static str> {
    let (directories, name) = path.rsplit_once('/').unwrap_or(("", path));
    let name = name.to_ascii_lowercase();
    let catch_all = directories.split('/').any(|directory| {
        let directory = directory.to_ascii_lowercase();
        matches!(directory.as_str(), "misc" | "temp" | "tmp" | "old")
    });
    let extension = name.rsplit_once('.').map(|(_, extension)| extension);
    if catch_all || matches!(name.split('.').next(), Some("temp" | "misc")) {
        Some("catch-all names such as `misc`, `temp` and `old` are not allowed")
    } else if name.ends_with('~') || matches!(extension, Some("orig" | "bak" | "rej" | "swp")) {
        Some("backup and merge leftovers are not committed")
    } else {
        None
    }
}

fn parse_problem(path: &str, text: &str) -> Option<String> {
    let error = match path.rsplit_once('.').map(|(_, extension)| extension)? {
        "json" => serde_json::from_str::<serde_json::Value>(text)
            .err()
            .map(|error| error.to_string()),
        "toml" => toml_error(text),
        "lock" if path.ends_with("Cargo.lock") => toml_error(text),
        "yml" | "yaml" => YamlLoader::load_from_str(text)
            .err()
            .map(|error| error.to_string()),
        _ => None,
    };
    error.map(|error| format!("does not parse: {}", error.replace('\n', " ")))
}

fn toml_error(text: &str) -> Option<String> {
    text.parse::<toml::Table>()
        .err()
        .map(|error| error.to_string())
}

struct Section {
    globs: Vec<String>,
    properties: Vec<(String, String)>,
}

/// The sections of `.editorconfig`.
struct EditorConfig {
    sections: Vec<Section>,
}

impl EditorConfig {
    fn parse(text: &str) -> Self {
        let mut sections: Vec<Section> = Vec::new();
        for line in text.lines().map(str::trim) {
            if line.starts_with(['#', ';']) {
                continue;
            }
            if let Some(glob) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                sections.push(Section {
                    globs: expand(glob),
                    properties: Vec::new(),
                });
            } else if let Some((key, value)) = line.split_once('=')
                && let Some(section) = sections.last_mut()
            {
                let key = key.trim().to_ascii_lowercase();
                let value = value.trim().to_ascii_lowercase();
                section.properties.push((key, value));
            }
        }
        Self { sections }
    }

    /// The value of `key` for `path`: later sections win and `unset` removes it.
    fn property(&self, path: &str, key: &str) -> Option<&str> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let matching = |section: &&Section| {
            let mut globs = section.globs.iter();
            globs.any(|glob| glob_matches(glob, path, name))
        };
        self.sections
            .iter()
            .filter(matching)
            .flat_map(|section| &section.properties)
            .rfind(|(found, _)| found == key)
            .map(|(_, value)| value.as_str())
            .filter(|value| *value != "unset")
    }

    fn problems(&self, path: &str, content: &[u8], text: &str) -> Vec<Finding> {
        let is = |key: &str, value: &str| self.property(path, key) == Some(value);
        let mut findings = Vec::new();
        let mut report = |message: &str, line: Option<u64>| {
            findings.push(problem(
                "editorconfig",
                Some(path),
                line,
                message.to_string(),
            ));
        };
        let utf8 = std::str::from_utf8(content).is_ok() && !content.starts_with(b"\xEF\xBB\xBF");
        if is("charset", "utf-8") && !utf8 {
            report("not UTF-8 without a byte order mark", None);
        }
        let first = |test: fn(&str) -> bool| {
            let line = text.split('\n').position(test);
            line.map(|index| index as u64 + 1)
        };
        if is("end_of_line", "lf")
            && let Some(line) = first(|l| l.ends_with('\r'))
        {
            report("CRLF line ending", Some(line));
        }
        if is("insert_final_newline", "true") && !content.is_empty() && !content.ends_with(b"\n") {
            report("no newline at the end of the file", None);
        }
        if is("trim_trailing_whitespace", "true")
            && let Some(line) = first(|l| l.trim_end_matches('\r').ends_with([' ', '\t']))
        {
            report("trailing whitespace", Some(line));
        }
        if is("indent_style", "space")
            && let Some(line) = first(|l| l.starts_with('\t'))
        {
            report("indented with a tab", Some(line));
        }
        findings
    }
}

/// Expands the `{a,b}` alternatives of a glob.
fn expand(glob: &str) -> Vec<String> {
    let alternatives = glob.split_once('{').and_then(|(head, rest)| {
        let (body, tail) = rest.split_once('}')?;
        Some((head, body, tail))
    });
    match alternatives {
        Some((head, body, tail)) => body
            .split(',')
            .flat_map(|choice| expand(&format!("{head}{choice}{tail}")))
            .collect(),
        None => vec![glob.to_string()],
    }
}

/// A glob without `/` matches file names in any directory.
fn glob_matches(glob: &str, path: &str, name: &str) -> bool {
    if glob.contains('/') {
        ownership::matches(glob.trim_start_matches('/'), path)
    } else {
        ownership::matches(glob, name)
    }
}

/// Emoji, untracked task markers in comments and table cells that GitHub splits.
fn prose_problems(path: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut report = |code: &str, index: usize, message: &str| {
        let line = Some(index as u64 + 1);
        findings.push(problem(code, Some(path), line, message.to_string()));
    };
    if let Some(index) = text.split('\n').position(|l| l.chars().any(is_emoji)) {
        report("emoji", index, "emoji are not allowed (A.12)");
    }
    let marker = match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("rs") => Some("//"),
        Some("toml" | "yml" | "yaml") => Some("#"),
        _ => None,
    };
    if let Some(marker) = marker {
        for (index, line) in text.split('\n').enumerate() {
            if comment(line, marker).is_some_and(untracked_marker) {
                report("todo", index, "a task marker needs an Issue: `(#<number>)`");
            }
        }
    }
    if path.ends_with(".md") {
        for index in split_cells(text) {
            let message = "GitHub splits table cells at `|` inside code; write `\\|`";
            report("table", index, message);
        }
    }
    findings
}

/// Pictographs that render as emoji; arrows, mathematics and box drawing stay allowed.
pub fn is_emoji(c: char) -> bool {
    matches!(
        c,
        '\u{1F000}'..='\u{1FAFF}'
            | '\u{FE0F}'
            | '\u{231A}'
            | '\u{231B}'
            | '\u{23E9}'..='\u{23EC}'
            | '\u{23F0}'
            | '\u{23F3}'
            | '\u{25FD}'
            | '\u{25FE}'
            | '\u{2614}'
            | '\u{2615}'
            | '\u{2648}'..='\u{2653}'
            | '\u{267F}'
            | '\u{2693}'
            | '\u{26A1}'
            | '\u{26AA}'
            | '\u{26AB}'
            | '\u{26BD}'
            | '\u{26BE}'
            | '\u{26C4}'
            | '\u{26C5}'
            | '\u{26CE}'
            | '\u{26D4}'
            | '\u{26EA}'
            | '\u{26F2}'
            | '\u{26F3}'
            | '\u{26F5}'
            | '\u{26FA}'
            | '\u{26FD}'
            | '\u{2705}'
            | '\u{270A}'
            | '\u{270B}'
            | '\u{2728}'
            | '\u{274C}'
            | '\u{274E}'
            | '\u{2753}'..='\u{2755}'
            | '\u{2757}'
            | '\u{2795}'..='\u{2797}'
            | '\u{27B0}'
            | '\u{27BF}'
            | '\u{2B1B}'
            | '\u{2B1C}'
            | '\u{2B50}'
            | '\u{2B55}'
    )
}

/// The comment of a line of code, skipping string literals.
fn comment<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    let mut quoted = false;
    let mut chars = line.char_indices();
    while let Some((index, c)) = chars.next() {
        match c {
            '\\' if quoted => {
                chars.next();
            }
            '"' => quoted = !quoted,
            // The character literal of a double quote does not open a string.
            '\'' if !quoted && line[index..].starts_with("'\"'") => {
                chars.next();
                chars.next();
            }
            _ if !quoted && line[index..].starts_with(marker) => return Some(&line[index..]),
            _ => {}
        }
    }
    None
}

fn untracked_marker(comment: &str) -> bool {
    ["TODO", "FIXME"].iter().any(|word| {
        comment.match_indices(word).any(|(index, _)| {
            let before = comment[..index].chars().next_back();
            let after = &comment[index + word.len()..];
            let tracked = after
                .strip_prefix("(#")
                .and_then(|rest| rest.split_once(')'))
                .is_some_and(|(number, _)| number.parse::<u64>().is_ok());
            !tracked
                && !before.is_some_and(char::is_alphanumeric)
                && !after.starts_with(char::is_alphanumeric)
        })
    })
}

/// Indices of table rows with an unescaped `|` inside a code span.
fn split_cells(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.split('\n').map(str::trim).collect();
    let mut fenced = false;
    let mut table: Vec<usize> = Vec::new();
    let mut found = Vec::new();
    // The empty line after the last one closes a table at the end of the file.
    for (index, line) in lines.iter().chain([&""]).enumerate() {
        if line.starts_with("```") || line.starts_with("~~~") {
            fenced = !fenced;
        }
        if !fenced && line.starts_with('|') {
            table.push(index);
            continue;
        }
        if table.iter().any(|&row| is_delimiter(lines[row])) {
            let rows = table.iter().copied();
            found.extend(rows.filter(|&row| pipe_in_code(lines[row])));
        }
        table.clear();
    }
    found
}

/// The `|---|---|` row under the header of a table.
fn is_delimiter(row: &str) -> bool {
    row.contains('-') && row.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn pipe_in_code(row: &str) -> bool {
    let bytes = row.as_bytes();
    let ticks = |from: usize| bytes[from..].iter().take_while(|&&b| b == b'`').count();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'`' => {
                let length = ticks(index);
                let start = index + length;
                // The span closes at the next run of the same length.
                let mut close = start;
                while close < bytes.len() && ticks(close) != length {
                    close += ticks(close).max(1);
                }
                if close >= bytes.len() {
                    index = start;
                    continue;
                }
                if (start..close).any(|i| bytes[i] == b'|' && bytes[i - 1] != b'\\') {
                    return true;
                }
                index = close + length;
            }
            _ => index += 1,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(findings: &[Finding]) -> Vec<&str> {
        findings.iter().filter_map(|f| f.code.as_deref()).collect()
    }

    #[test]
    fn follows_the_editorconfig_of_the_repository() {
        let config = EditorConfig::parse(include_str!("../../../../.editorconfig"));
        assert_eq!(config.property("a/b.yml", "indent_size"), Some("2"));
        assert_eq!(config.property("a/b.rs", "indent_size"), Some("4"));
        let prompt = "docs/agent/MASTER_PROMPT.md";
        assert_eq!(config.property(prompt, "trim_trailing_whitespace"), None);
        let broken = b"a \r\n\tb";
        let findings = config.problems("x.rs", broken, "a \r\n\tb");
        assert_eq!(findings.len(), 4);
        assert!(config.problems(prompt, broken, "a \r\n\tb").is_empty());
        assert!(config.problems("x.rs", b"a\n", "a\n").is_empty());
    }

    #[test]
    fn reports_files_that_do_not_parse() {
        assert!(parse_problem("a.json", "{").is_some());
        assert!(parse_problem("Cargo.lock", "[[package]").is_some());
        assert!(parse_problem("a.yml", "a: [").is_some());
        assert!(parse_problem("a.toml", "a = 1\n").is_none());
        assert!(parse_problem("a.md", "{").is_none());
    }

    #[test]
    fn refuses_backup_and_catch_all_names() {
        for path in ["a/misc/b.md", "old/b.rs", "temp.md", "a.rs.orig", "a.md~"] {
            assert!(name_problem(path).is_some(), "{path}");
        }
        for path in [
            "docs/agent/CONTEXT.md",
            "platform/xtask/src/git.rs",
            ".gitignore",
        ] {
            assert!(name_problem(path).is_none(), "{path}");
        }
    }

    #[test]
    fn finds_emoji_and_untracked_markers() {
        let text = "let a = \"// TODO\"; // TODO: later\n// TODO(#12): tracked\n";
        assert_eq!(codes(&prose_problems("a.rs", text)), ["todo"]);
        assert!(prose_problems("a.rs", "let c = '\"'; // done\n").is_empty());
        assert_eq!(codes(&prose_problems("a.md", "ok \u{2705}\n")), ["emoji"]);
        assert!(prose_problems("a.md", "a \u{2192} b \u{2264} c\n").is_empty());
    }

    #[test]
    fn finds_pipes_that_split_table_cells() {
        let table = "| a | b |\n|---|---|\n| `||x||` | y |\n| `\\|x\\|` | y |\n";
        assert_eq!(split_cells(table), [2]);
        assert!(split_cells("a `x|y` line\n| `x|y` |\n").is_empty());
        assert!(split_cells("```text\n| `a|b` |\n|---|\n```\n").is_empty());
    }
}
