//! `cargo xtask readme guard`: the README and the SVG assets it embeds.
//!
//! The rules live in `docs/agent/skills/repo-readme/SKILL.md`; this step enforces the
//! enforceable subset on every pull request and push to `main` (the `readme-guard` workflow
//! may only call `cargo xtask`). Structural and security findings fail the step; the literary
//! voice guard and the sync reminder stay advisory, so that a trivial refactor is never
//! blocked by prose.

use std::path::Path;
use std::time::Instant;

use crate::github;
use crate::guard;
use crate::report::{Finding, Level, Step};

/// Hard byte cap for one SVG asset (the skill allows 80 KiB).
const MAX_SVG_BYTES: usize = 81920;
/// The document every rule of the skill guards.
const README: &str = "README.md";
/// The SVG assets of the README live here.
const ASSETS: &str = ".github/assets";
/// The permanent skill that owns the README rules.
const SKILL: &str = "docs/agent/skills/repo-readme/SKILL.md";
/// Media file types that must never be embedded in the README.
const BANNED_MEDIA: [&str; 4] = [".mp4", ".mov", ".webm", ".gif"];
/// The standalone pronouns the literary voice bans (`akulah` and `akupun` start with `aku`).
const PRONOUNS: [&str; 4] = ["aku", "akulah", "akupun", "diriku"];
/// Elements whose character data is readable copy.
const TEXT_ELEMENTS: [&str; 5] = ["text", "tspan", "textPath", "title", "desc"];

#[derive(Default)]
struct Outcome {
    findings: Vec<Finding>,
    notes: Vec<String>,
}

impl Outcome {
    fn problem(&mut self, file: Option<&str>, line: Option<u64>, message: String) {
        self.findings.push(Finding {
            level: Level::Error,
            tool: "readme",
            code: None,
            message,
            file: file.map(String::from),
            line,
        });
    }

    fn warning(&mut self, file: Option<&str>, line: Option<u64>, message: String) {
        self.findings.push(Finding {
            level: Level::Warning,
            tool: "readme",
            code: None,
            message,
            file: file.map(String::from),
            line,
        });
    }

    fn note(&mut self, message: String) {
        self.notes.push(format!("readme: {message}"));
    }
}

/// Checks the README and its SVG assets; only structural and security findings fail.
pub fn step(root: &Path) -> Step {
    let start = Instant::now();
    let mut outcome = Outcome::default();
    check_assets(root, &mut outcome);
    check_readme(root, &mut outcome);
    check_sync(root, &mut outcome);
    if github::in_actions() {
        for finding in &outcome.findings {
            if finding.level == Level::Warning {
                println!(
                    "{}",
                    github::annotation("warning", "readme-guard", &finding.compact())
                );
            }
        }
    }
    Step {
        name: "readme-guard",
        command: "cargo xtask readme guard".to_string(),
        success: outcome.findings.iter().all(|f| f.level != Level::Error),
        duration: start.elapsed(),
        findings: outcome.findings,
        notes: outcome.notes,
        tail: Vec::new(),
    }
}

/// The SVG assets of `.github/assets`, sorted by name.
fn svg_assets(root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    let Ok(entries) = std::fs::read_dir(root.join(ASSETS)) else {
        return names;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("svg")
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    names
}

/// The hard SVG rules of the skill, applied to every asset.
fn check_assets(root: &Path, outcome: &mut Outcome) {
    let names = svg_assets(root);
    if names.is_empty() {
        outcome.note(format!("no SVG assets under `{ASSETS}`"));
        return;
    }
    let mut total = 0usize;
    for name in &names {
        let path = format!("{ASSETS}/{name}");
        let Ok(bytes) = std::fs::read(root.join(&path)) else {
            outcome.problem(Some(&path), None, format!("cannot read `{path}`"));
            continue;
        };
        total += bytes.len();
        let text = String::from_utf8_lossy(&bytes);
        check_svg(&path, bytes.len(), &text, outcome);
    }
    outcome.note(format!(
        "checked {} SVG asset(s) under `{ASSETS}`, {total} bytes in total",
        names.len()
    ));
}

/// The hard rules for one SVG asset.
fn check_svg(path: &str, size: usize, text: &str, outcome: &mut Outcome) {
    if size > MAX_SVG_BYTES {
        outcome.problem(
            Some(path),
            None,
            format!("holds {size} bytes, more than {MAX_SVG_BYTES}"),
        );
    }
    let lower = text.to_ascii_lowercase();
    let forbidden = [
        ("<script", "holds a `<script>` element"),
        ("<foreignobject", "holds a `<foreignObject>` element"),
        ("@import", "holds an `@import`"),
        ("url(http", "holds an external `url()`"),
        ("url('http", "holds an external `url()`"),
        ("url(\"http", "holds an external `url()`"),
        ("href=\"http", "holds an external `href`"),
        ("href='http", "holds an external `href`"),
    ];
    for (token, message) in forbidden {
        if lower.contains(token) {
            outcome.problem(Some(path), None, message.to_string());
        }
    }
    let required = [
        ("xmlns=", "misses the `xmlns` attribute"),
        ("viewbox", "misses a `viewBox`"),
        ("<title", "misses a `<title>`"),
        ("<desc", "misses a `<desc>`"),
    ];
    for (token, message) in required {
        if !lower.contains(token) {
            outcome.problem(Some(path), None, message.to_string());
        }
    }
    if lower.contains("@keyframes") && !lower.contains("prefers-reduced-motion") {
        outcome.problem(
            Some(path),
            None,
            "animates `@keyframes` without a `prefers-reduced-motion` fallback".to_string(),
        );
    }
    if let Some(hit) = inline_handler(&lower) {
        outcome.problem(
            Some(path),
            None,
            format!("holds the inline handler `{hit}`"),
        );
    }
    match text_chunks(text) {
        Ok(chunks) => {
            for chunk in chunks {
                for term in pronoun_hits(&chunk) {
                    outcome.problem(
                        Some(path),
                        None,
                        format!("the SVG copy holds the banned pronoun `{term}`"),
                    );
                }
                if chunk.contains(':') {
                    outcome.problem(
                        Some(path),
                        None,
                        "the SVG copy holds a prose colon (the skill bans `:` in text)".to_string(),
                    );
                }
            }
        }
        Err(error) => outcome.problem(Some(path), None, error),
    }
}

/// The first `on*=` handler attribute of a lowercased document, if any.
fn inline_handler(lower: &str) -> Option<String> {
    let bytes = lower.as_bytes();
    for index in 0..bytes.len() {
        if bytes[index] != b'o' || bytes.get(index + 1) != Some(&b'n') {
            continue;
        }
        let boundary = index == 0 || !is_word_byte(bytes[index - 1]);
        if !boundary {
            continue;
        }
        let mut end = index + 2;
        while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
            end += 1;
        }
        if end > index + 2 && end < bytes.len() && bytes[end] == b'=' {
            return Some(lower[index..end].to_string());
        }
    }
    None
}

/// Walks the element structure of an SVG document. Returns the character data of the
/// text-bearing elements, or the first structural problem of the markup.
fn text_chunks(source: &str) -> Result<Vec<String>, String> {
    let mut stack: Vec<String> = Vec::new();
    let mut chunks: Vec<String> = Vec::new();
    let mut depth = 0usize;
    let mut rest = source;
    while let Some(open) = rest.find('<') {
        if depth > 0 {
            chunks.push(rest[..open].to_string());
        }
        let tail = &rest[open..];
        let Some(close) = tail.find('>') else {
            return Err("holds an unclosed tag".to_string());
        };
        let tag = &tail[1..close];
        rest = &tail[close + 1..];
        if let Some(inner) = tag.strip_prefix("!--") {
            if !inner.ends_with("--") {
                let Some(end) = rest.find("-->") else {
                    return Err("holds an unclosed comment".to_string());
                };
                rest = &rest[end + 3..];
            }
            continue;
        }
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            let name = name.trim();
            match stack.pop() {
                Some(open_name) if open_name == name => {}
                Some(open_name) => {
                    return Err(format!("closes `{name}` while `{open_name}` is open"));
                }
                None => return Err(format!("closes `{name}` without an open tag")),
            }
            if TEXT_ELEMENTS.contains(&name) {
                depth = depth.saturating_sub(1);
            }
        } else {
            let name = tag
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_string();
            if !tag.ends_with('/') {
                if TEXT_ELEMENTS.contains(&name.as_str()) {
                    depth += 1;
                }
                stack.push(name);
            }
        }
    }
    if let Some(name) = stack.last() {
        return Err(format!("never closes `{name}`"));
    }
    Ok(chunks)
}

/// The hard README rules plus the advisory voice guard.
fn check_readme(root: &Path, outcome: &mut Outcome) {
    let Ok(content) = std::fs::read_to_string(root.join(README)) else {
        outcome.problem(Some(README), None, "cannot read `README.md`".to_string());
        return;
    };
    check_media(&content, outcome);
    check_links(root, &content, outcome);
    check_pictures(&content, outcome);
    check_voice(&content, outcome);
    outcome.note("checked README.md (media embeds, links, picture pairs, voice)".to_string());
}

/// Media file types must never appear as a Markdown image or an `src`/`srcset` embed.
fn check_media(content: &str, outcome: &mut Outcome) {
    for (index, line) in content.lines().enumerate() {
        let number = (index + 1) as u64;
        for target in embed_targets(line) {
            let lower = target.to_ascii_lowercase();
            if BANNED_MEDIA.iter().any(|media| lower.ends_with(media)) {
                outcome.problem(
                    Some(README),
                    Some(number),
                    format!("embeds `{target}` (screenshots, GIFs and videos are banned)"),
                );
            }
        }
    }
}

/// The image and embed targets of one line: Markdown images and links, `src`, `srcset`.
fn embed_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        let tail = &rest[start + 2..];
        let end = tail.find(')').unwrap_or(tail.len());
        targets.push(tail[..end].to_string());
        rest = &tail[end..];
    }
    for marker in ["src=\"", "srcset=\""] {
        let mut rest = line;
        while let Some(start) = rest.find(marker) {
            let tail = &rest[start + marker.len()..];
            let end = tail.find('"').unwrap_or(tail.len());
            targets.push(tail[..end].to_string());
            rest = &tail[end..];
        }
    }
    targets
}

/// Relative link targets of the README must exist in the repository.
fn check_links(root: &Path, content: &str, outcome: &mut Outcome) {
    for (index, line) in content.lines().enumerate() {
        let number = (index + 1) as u64;
        for target in embed_targets(line) {
            let Some(relative) = relative_path(&target) else {
                continue;
            };
            if !root.join(&relative).exists() {
                outcome.problem(
                    Some(README),
                    Some(number),
                    format!("links to the missing file `{relative}`"),
                );
            }
        }
    }
}

/// Strips fragments and queries; `None` for remote, anchor and scheme targets.
fn relative_path(target: &str) -> Option<String> {
    let token = target.split_whitespace().next()?;
    if token.is_empty()
        || token.starts_with("http://")
        || token.starts_with("https://")
        || token.starts_with("mailto:")
        || token.starts_with("data:")
        || token.starts_with('#')
    {
        return None;
    }
    let without_fragment = token.split('#').next().unwrap_or_default();
    let without_query = without_fragment.split('?').next().unwrap_or_default();
    let path = without_query.trim_end_matches('/');
    if path.is_empty() {
        return None;
    }
    Some(path.to_string())
}

/// Every `<picture>` block pairs the dark and light variants and keeps the `img` fallback.
fn check_pictures(content: &str, outcome: &mut Outcome) {
    let mut rest = content;
    while let Some(start) = rest.find("<picture") {
        let tail = &rest[start..];
        let Some(end) = tail.find("</picture>") else {
            outcome.problem(
                Some(README),
                None,
                "holds an unclosed `<picture>` element".to_string(),
            );
            return;
        };
        let block = &tail[..end];
        let compact = block.split_whitespace().collect::<Vec<_>>().join("");
        let dark = compact.contains("prefers-color-scheme:dark");
        let light = compact.contains("prefers-color-scheme:light");
        let fallback = compact.contains("<img");
        if !dark || !light || !fallback {
            let missing = if !dark && !light {
                "the dark and light sources"
            } else if !dark {
                "the dark source"
            } else if !light {
                "the light source"
            } else {
                "the `img` fallback"
            };
            outcome.problem(
                Some(README),
                None,
                format!("a `<picture>` block misses {missing}"),
            );
        }
        rest = &tail[end + 10..];
    }
}

/// The advisory voice guard of the skill (warnings only).
fn check_voice(content: &str, outcome: &mut Outcome) {
    let mut fenced = false;
    let mut pronouns = 0usize;
    let mut colons = 0usize;
    for (index, line) in content.lines().enumerate() {
        let number = (index + 1) as u64;
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let plain = strip_line(line);
        for term in pronoun_hits(&plain) {
            pronouns += 1;
            outcome.warning(
                Some(README),
                Some(number),
                format!("the prose holds the banned pronoun `{term}`"),
            );
        }
        if let Some(column) = plain.find(':') {
            colons += 1;
            let column = plain[..column].chars().count() + 1;
            outcome.warning(
                Some(README),
                Some(number),
                format!("the prose holds a colon at column {column}"),
            );
        }
    }
    outcome.note(format!(
        "voice guard: {pronouns} banned pronoun(s), {colons} prose colon(s) (warnings only)"
    ));
}

/// Removes inline code spans, HTML tags and URLs from one Markdown line.
fn strip_line(line: &str) -> String {
    let mut outside = String::new();
    let mut in_code = false;
    for part in line.split('`') {
        if !in_code {
            outside.push_str(part);
        }
        in_code = !in_code;
    }
    let mut without_tags = String::new();
    let mut rest = outside.as_str();
    while let Some(open) = rest.find('<') {
        let tail = &rest[open..];
        let Some(close) = tail.find('>') else {
            break;
        };
        without_tags.push_str(&rest[..open]);
        rest = &tail[close + 1..];
    }
    without_tags.push_str(rest);
    let mut plain = String::new();
    let mut rest = without_tags.as_str();
    loop {
        let Some(start) = find_url(rest) else {
            plain.push_str(rest);
            break;
        };
        plain.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail.find([' ', ')', '"', '\'']).unwrap_or(tail.len());
        rest = &tail[end..];
    }
    plain
}

/// The byte offset of the first `http://` or `https://` URL of a line.
fn find_url(text: &str) -> Option<usize> {
    match (text.find("http://"), text.find("https://")) {
        (Some(http), Some(https)) => Some(http.min(https)),
        (Some(found), None) | (None, Some(found)) => Some(found),
        (None, None) => None,
    }
}

/// The banned standalone pronouns of one prose chunk, deduplicated in order.
fn pronoun_hits(chunk: &str) -> Vec<String> {
    let lower = chunk.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut hits: Vec<String> = Vec::new();
    for term in PRONOUNS {
        let mut rest = 0usize;
        while let Some(found) = lower[rest..].find(term) {
            let start = rest + found;
            let end = start + term.len();
            let before_ok = start == 0 || !is_word_byte(bytes[start - 1]);
            let after_ok = end == bytes.len() || !is_word_byte(bytes[end]);
            if before_ok && after_ok && !hits.iter().any(|hit| hit == term) {
                hits.push(term.to_string());
            }
            rest = end;
        }
    }
    hits
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The advisory sync reminder of the auto-trigger matrix.
fn check_sync(root: &Path, outcome: &mut Outcome) {
    let Ok(delta) = guard::delta(root) else {
        outcome.note("sync check skipped (no pull request or push context)".to_string());
        return;
    };
    let readme_touched = delta.changes.iter().any(|change| change.path == README);
    let signal: Vec<&str> = delta
        .changes
        .iter()
        .map(|change| change.path.as_str())
        .filter(|path| high_signal(path))
        .collect();
    if !signal.is_empty() && !readme_touched {
        outcome.warning(
            None,
            None,
            format!(
                "the change touches {} high-signal path(s) without `README.md`; check the auto-trigger matrix of `{SKILL}`",
                signal.len()
            ),
        );
    }
    outcome.note(format!(
        "sync check: {} changed path(s), {} high-signal, README {}",
        delta.changes.len(),
        signal.len(),
        if readme_touched { "included" } else { "absent" }
    ));
}

/// Paths whose change should come with a README refresh (the skill's auto-trigger matrix).
fn high_signal(path: &str) -> bool {
    path == "LICENSE"
        || path == "SECURITY.md"
        || path == "CONTRIBUTING.md"
        || path == "Cargo.toml"
        || path == "rust-toolchain.toml"
        || path.starts_with("contracts/v1/")
        || path == "docs/CHARTER.md"
        || path.starts_with("docs/adr/")
        || path.starts_with("docs/design/")
        || path == "docs/TESTING.md"
        || path.starts_with(".github/workflows/")
        || (path.starts_with("rust-core/") && path.ends_with("Cargo.toml"))
        || path.starts_with("rust-core/stat-api/src/")
        || (path.starts_with("app/") && path.ends_with("Cargo.toml"))
        || path.starts_with("app/nalar/src/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_svg_walk_collects_copy_and_catches_structure() {
        let source =
            "<svg><title>Judul</title><text>Nalar</text><g><text>lanjutan</text></g></svg>";
        let chunks = text_chunks(source).unwrap();
        assert_eq!(chunks, ["Judul", "Nalar", "lanjutan"]);
        assert!(text_chunks("<svg><g></svg>").is_err());
        assert!(text_chunks("<svg><g>").is_err());
        assert!(text_chunks("<svg><!-- terbuka").is_err());
    }

    #[test]
    fn comments_and_self_closing_tags_pass_the_walk() {
        let source =
            "<svg><!-- catatan > dengan tanda --><path d=\"M 0 0\"/><text>isi</text></svg>";
        assert_eq!(text_chunks(source).unwrap(), ["isi"]);
    }

    #[test]
    fn the_handler_scan_ignores_words_and_values() {
        assert_eq!(
            inline_handler("rect onclick=\"x()\""),
            Some("onclick".to_string())
        );
        assert_eq!(inline_handler("pointer-events=\"none\""), None);
        assert_eq!(inline_handler("font-family=\"ui-monospace\""), None);
        assert_eq!(inline_handler("vector-effect=\"non-scaling-stroke\""), None);
    }

    #[test]
    fn the_pronoun_scan_respects_word_boundaries() {
        let hits = pronoun_hits("melakukan waktu akurasi, tapi aku lelah");
        assert_eq!(hits, ["aku".to_string()]);
        assert!(pronoun_hits("ia menyimpan potongan yang sering terlupa").is_empty());
    }

    #[test]
    fn stripping_removes_code_tags_and_urls() {
        let plain = strip_line("Lisensi `Apache-2.0`, lihat [LICENSE](LICENSE)");
        assert!(!plain.contains("Apache-2.0"));
        assert!(plain.contains("[LICENSE](LICENSE)"));
        let plain = strip_line("kode `a:b` dan <span>x</span> serta https://x.test/y");
        assert!(!plain.contains(':'));
        assert!(!plain.contains("span"));
        assert!(!plain.contains("https://"));
    }

    #[test]
    fn embeds_and_relative_paths_are_classified() {
        assert_eq!(
            embed_targets("![x](.github/assets/hero-dark.svg)"),
            [".github/assets/hero-dark.svg".to_string()]
        );
        assert!(relative_path("https://github.com/a").is_none());
        assert!(relative_path("#bagian").is_none());
        assert_eq!(
            relative_path("docs/TESTING.md#nightly").as_deref(),
            Some("docs/TESTING.md")
        );
    }

    #[test]
    fn picture_blocks_need_both_skins_and_a_fallback() {
        let mut outcome = Outcome::default();
        let full = "<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"a\">\
                    <source media=\"(prefers-color-scheme: light)\" srcset=\"b\">\
                    <img src=\"c\"></picture>";
        check_pictures(full, &mut outcome);
        assert!(outcome.findings.is_empty());
        let half = "<picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"a\">\
                    <img src=\"c\"></picture>";
        check_pictures(half, &mut outcome);
        assert_eq!(outcome.findings.len(), 1);
    }
}
