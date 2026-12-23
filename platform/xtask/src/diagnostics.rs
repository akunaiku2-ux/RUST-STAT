//! Parsers for cargo JSON messages, `rustfmt --check` diffs and libtest failures.

use std::path::Path;

use serde_json::Value;

use crate::report::{Finding, Level};

/// One line of `cargo --message-format=json` output.
pub enum CargoLine {
    /// A compiler diagnostic with its human readable rendering.
    Diagnostic {
        finding: Option<Finding>,
        rendered: String,
    },
    /// Any other JSON record (artifacts, build scripts).
    Other,
}

/// Returns `None` for lines that are not cargo JSON records.
pub fn parse_cargo_line(line: &str) -> Option<CargoLine> {
    if !line.starts_with('{') {
        return None;
    }
    let value: Value = serde_json::from_str(line).ok()?;
    if value.get("reason")?.as_str()? != "compiler-message" {
        return Some(CargoLine::Other);
    }
    let message = value.get("message")?;
    let rendered = str_field(message, "rendered")
        .unwrap_or_default()
        .to_string();
    let finding = finding_from_message(message);
    Some(CargoLine::Diagnostic { finding, rendered })
}

fn str_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn array_field<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn finding_from_message(message: &Value) -> Option<Finding> {
    let level = match str_field(message, "level")? {
        "warning" => Level::Warning,
        other if other.starts_with("error") => Level::Error,
        _ => return None,
    };
    let text = str_field(message, "message").unwrap_or_default();
    let primary = array_field(message, "spans")
        .find(|s| s.get("is_primary").and_then(Value::as_bool) == Some(true));
    // Summaries such as "aborting due to 2 previous errors" have no location.
    if primary.is_none() && (text.starts_with("aborting due to") || text.ends_with("emitted")) {
        return None;
    }
    let code = message
        .get("code")
        .and_then(|c| str_field(c, "code"))
        .map(str::to_string);
    let mut full = text.to_string();
    for child in array_field(message, "children") {
        if str_field(child, "level") != Some("help") {
            continue;
        }
        full.push_str(" | help: ");
        full.push_str(str_field(child, "message").unwrap_or_default());
        let replacement =
            array_field(child, "spans").find_map(|s| str_field(s, "suggested_replacement"));
        if let Some(replacement) = replacement {
            full.push_str(" `");
            full.push_str(replacement);
            full.push('`');
        }
    }
    Some(Finding {
        level,
        tool: "rustc",
        code,
        message: full,
        file: primary
            .and_then(|s| str_field(s, "file_name"))
            .map(str::to_string),
        line: primary
            .and_then(|s| s.get("line_start"))
            .and_then(Value::as_u64),
    })
}

/// Parses `cargo fmt --check` output into one finding per differing hunk.
pub fn parse_rustfmt(output: &str, root: &Path) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    let mut in_hunk = false;
    for line in output.lines() {
        if let Some((path, number)) = parse_diff_header(line) {
            findings.push(Finding {
                level: Level::Error,
                tool: "rustfmt",
                code: None,
                message: String::new(),
                file: Some(relative(path, root)),
                line: Some(number),
            });
            in_hunk = true;
        } else if in_hunk
            && (line.starts_with('-') || line.starts_with('+'))
            && let Some(finding) = findings.last_mut()
            && finding.message.lines().count() < 16
        {
            finding.message.push('\n');
            finding.message.push_str(line);
        }
    }
    findings
}

fn parse_diff_header(line: &str) -> Option<(&str, u64)> {
    let rest = line.strip_prefix("Diff in ")?.trim_end_matches(':');
    let (path, number) = rest
        .rsplit_once(" at line ")
        .or_else(|| rest.rsplit_once(':'))?;
    Some((path, number.parse().ok()?))
}

fn relative(path: &str, root: &Path) -> String {
    let path = Path::new(path);
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/")
}

/// Extracts failed tests from the libtest text output.
pub fn parse_test_failures(lines: &[&str]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut current: Option<(&str, Vec<&str>)> = None;
    for &line in lines {
        let header = line
            .strip_prefix("---- ")
            .and_then(|l| l.strip_suffix(" stdout ----"));
        if header.is_some() || line == "failures:" {
            if let Some((name, body)) = current.take() {
                findings.push(failure_finding(name, &body));
            }
            current = header.map(|name| (name, Vec::new()));
        } else if let Some((_, body)) = current.as_mut() {
            body.push(line);
        }
    }
    if let Some((name, body)) = current {
        findings.push(failure_finding(name, &body));
    }
    findings
}

fn failure_finding(name: &str, body: &[&str]) -> Finding {
    let panic_line = body.iter().position(|l| l.contains("panicked at "));
    let location = panic_line
        .and_then(|i| body[i].split_once("panicked at "))
        .and_then(|(_, rest)| split_location(rest.trim_end_matches(':')));
    let start = panic_line.map_or(0, |i| i + 1);
    let message = body
        .iter()
        .skip(start)
        // The action sets `RUST_BACKTRACE=short`; the frames bury the assertion.
        .take_while(|l| **l != "stack backtrace:")
        .filter(|l| !l.is_empty() && !l.starts_with("note: "))
        .take(8)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    Finding {
        level: Level::Error,
        tool: "test",
        code: Some(name.to_string()),
        message,
        file: location.map(|(file, _)| file.to_string()),
        line: location.map(|(_, line)| line),
    }
}

/// Splits `path/file.rs:10:5` into the path and line number.
fn split_location(location: &str) -> Option<(&str, u64)> {
    let (rest, _column) = location.rsplit_once(':')?;
    let (file, line) = rest.rsplit_once(':')?;
    Some((file, line.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_compiler_message_with_help() {
        let line = concat!(
            r#"{"reason":"compiler-message","message":{"level":"error","#,
            r#""message":"mismatched types","code":{"code":"E0308"},"#,
            r#""rendered":"error[E0308]","spans":[{"is_primary":true,"#,
            r#""file_name":"a.rs","line_start":7}],"children":[{"level":"help","#,
            r#""message":"try","spans":[{"suggested_replacement":"x.into()"}]}]}}"#
        );
        let Some(CargoLine::Diagnostic { finding, rendered }) = parse_cargo_line(line) else {
            panic!("expected a diagnostic");
        };
        assert_eq!(rendered, "error[E0308]");
        let finding = finding.expect("finding");
        assert_eq!(finding.code.as_deref(), Some("E0308"));
        assert_eq!(finding.file.as_deref(), Some("a.rs"));
        assert_eq!(finding.line, Some(7));
        assert_eq!(finding.message, "mismatched types | help: try `x.into()`");
    }

    #[test]
    fn ignores_plain_text_and_other_records() {
        assert!(parse_cargo_line("running 3 tests").is_none());
        let other = parse_cargo_line(r#"{"reason":"build-finished"}"#);
        assert!(matches!(other, Some(CargoLine::Other)));
    }

    #[test]
    fn parses_rustfmt_diffs() {
        let output =
            "Diff in /w/src/a.rs:3:\n context\n-old\n+new\nDiff in /w/b.rs at line 9:\n-x\n";
        let findings = parse_rustfmt(output, Path::new("/w"));
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].file.as_deref(), Some("src/a.rs"));
        assert_eq!(findings[0].line, Some(3));
        assert_eq!(findings[0].message, "\n-old\n+new");
        assert_eq!(findings[1].file.as_deref(), Some("b.rs"));
        assert_eq!(findings[1].line, Some(9));
    }

    #[test]
    fn parses_libtest_failures() {
        let lines = [
            "failures:",
            "",
            "---- tests::adds stdout ----",
            "",
            "thread 'tests::adds' (42) panicked at src/lib.rs:10:5:",
            "assertion `left == right` failed",
            "  left: 1",
            " right: 2",
            "stack backtrace:",
            "   0: __rustc::rust_begin_unwind",
            "",
            "failures:",
            "    tests::adds",
        ];
        let findings = parse_test_failures(&lines);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code.as_deref(), Some("tests::adds"));
        assert_eq!(findings[0].file.as_deref(), Some("src/lib.rs"));
        assert_eq!(findings[0].line, Some(10));
        assert!(findings[0].message.starts_with("assertion"));
        assert!(findings[0].message.ends_with("right: 2"));
    }
}
