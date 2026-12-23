//! `.github/ownership.toml`: which paths each workstream may change.

use toml::{Table, Value};

#[derive(Debug)]
pub struct Ownership {
    workstreams: Vec<Workstream>,
    shared: Vec<String>,
    agent1_shared: Vec<String>,
    frozen: Vec<String>,
    session_branches: Vec<String>,
}

#[derive(Debug)]
pub struct Workstream {
    pub name: String,
    pub agent: i64,
    allow: Vec<String>,
    except: Vec<String>,
    create_once: Vec<String>,
}

impl Workstream {
    fn claims(&self, path: &str) -> bool {
        matches_any(&self.allow, path) && !matches_any(&self.except, path)
    }
}

impl Ownership {
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: Table = text
            .parse()
            .map_err(|error| format!("ownership.toml: {error}"))?;
        let sections = table
            .get("workstream")
            .and_then(Value::as_table)
            .ok_or("ownership.toml: no [workstream.*] sections")?;
        let mut workstreams = Vec::new();
        for (name, value) in sections {
            let (Some(section), Some(agent)) = (
                value.as_table(),
                value.get("agent").and_then(Value::as_integer),
            ) else {
                return Err(format!(
                    "ownership.toml: workstream.{name} needs an `agent`"
                ));
            };
            workstreams.push(Workstream {
                name: name.clone(),
                agent,
                allow: list(section, "allow")?,
                except: list(section, "except")?,
                create_once: list(section, "create_once")?,
            });
        }
        Ok(Self {
            workstreams,
            shared: list(&table, "shared")?,
            agent1_shared: list(&table, "agent1_shared")?,
            frozen: list(&table, "frozen")?,
            session_branches: list(&table, "session_branches")?,
        })
    }

    pub fn workstream(&self, name: &str) -> Option<&Workstream> {
        self.workstreams.iter().find(|w| w.name == name)
    }

    pub fn is_session_branch(&self, branch: &str) -> bool {
        self.session_branches
            .iter()
            .any(|prefix| branch.starts_with(prefix.as_str()))
    }

    pub fn is_frozen(&self, path: &str) -> bool {
        matches_any(&self.frozen, path)
    }

    /// `None` when `workstream` may change `path`, otherwise who owns the path. `existed` says
    /// whether the file was there before the change (bridge files may only be created).
    pub fn refusal(&self, workstream: &Workstream, path: &str, existed: bool) -> Option<String> {
        if matches_any(&self.shared, path)
            || (!existed && matches_any(&workstream.create_once, path))
        {
            return None;
        }
        let other_agent = self
            .workstreams
            .iter()
            .any(|w| w.agent != workstream.agent && w.claims(path));
        let agent1_shared = matches_any(&self.agent1_shared, path);
        let allowed = workstream.claims(path) || (workstream.agent == 1 && agent1_shared);
        if allowed && !other_agent {
            return None;
        }
        let owners: Vec<&str> = self
            .workstreams
            .iter()
            .filter(|w| w.claims(path))
            .map(|w| w.name.as_str())
            .collect();
        Some(match (owners.is_empty(), agent1_shared) {
            (false, _) => owners.join(" or "),
            (true, true) => "AGEN-1".to_string(),
            (true, false) => "nobody (add it to .github/ownership.toml)".to_string(),
        })
    }
}

/// A list of strings; a missing key is an empty list.
fn list(table: &Table, key: &str) -> Result<Vec<String>, String> {
    let Some(value) = table.get(key) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(String::from))
                .collect()
        })
        .ok_or_else(|| format!("ownership.toml: `{key}` must be a list of strings"))
}

fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|pattern| matches(pattern, path))
}

/// `**` matches any number of segments (at least one at the end of a pattern), `*` matches any
/// characters within one segment.
fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    match_segments(&pattern, &path)
}

fn match_segments(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((&"**", [])) => !path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| match_segments(rest, &path[skip..])),
        Some((first, rest)) => path
            .split_first()
            .is_some_and(|(head, tail)| match_segment(first, head) && match_segments(rest, tail)),
    }
}

fn match_segment(pattern: &str, text: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == text,
        Some((prefix, rest)) => text.strip_prefix(prefix).is_some_and(|after| {
            (0..=after.len())
                .filter(|&skip| after.is_char_boundary(skip))
                .any(|skip| match_segment(rest, &after[skip..]))
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository() -> Ownership {
        Ownership::parse(include_str!("../../../.github/ownership.toml")).expect("valid file")
    }

    fn refused(workstream: &str, path: &str, existed: bool) -> bool {
        let ownership = repository();
        let workstream = ownership.workstream(workstream).expect("known workstream");
        ownership.refusal(workstream, path, existed).is_some()
    }

    #[test]
    fn matches_globs_by_segment() {
        assert!(matches("app/**", "app/a/b.rs"));
        assert!(!matches("app/**", "app"));
        assert!(matches("docs/adr/CORE-*", "docs/adr/CORE-0001-data.md"));
        assert!(!matches("docs/adr/CORE-*", "docs/adr/APP-0001.md"));
        assert!(matches("*", "Cargo.toml"));
        assert!(!matches("*", "docs/STATUS.md"));
        assert!(matches(
            "rust-core/stat-*/**",
            "rust-core/stat-math/src/lib.rs"
        ));
        assert!(matches("a/**/c", "a/c"));
        assert!(matches("a/**/c", "a/x/y/c"));
        assert!(!matches("a/**/c", "a/x/y/d"));
    }

    #[test]
    fn each_workstream_keeps_to_its_paths() {
        let allowed = [
            ("platform", "platform/xtask/src/main.rs"),
            ("platform", ".github/workflows/ci-guard.yml"),
            ("platform", "Cargo.toml"),
            ("platform", "docs/progress/LEDGER.md"),
            ("platform", "docs/agent/CONTEXT.md"),
            ("app", "app/app-shell/src/lib.rs"),
            ("app", "docs/research/fluent.md"),
            ("core", "rust-core/stat-contract/src/lib.rs"),
            ("core", "docs/adr/CORE-0001-data.md"),
            ("methods", "rust-core/stat-methods-general/src/lib.rs"),
            ("methods", "platform/stat-refimpl/src/lib.rs"),
            ("methods", "docs/research/methods-ttest.md"),
            ("methods", "Cargo.lock"),
        ];
        for (workstream, path) in allowed {
            assert!(!refused(workstream, path, true), "{workstream} {path}");
        }
        let forbidden = [
            ("platform", "app/app-shell/src/lib.rs"),
            ("platform", "rust-core/stat-data/src/lib.rs"),
            ("platform", "platform/stat-refimpl/src/lib.rs"),
            ("platform", "contracts/v1/method-registry-additions.json"),
            ("platform", "docs/progress/LEDGER-METHODS.md"),
            ("app", "Cargo.toml"),
            ("core", "rust-core/stat-linalg/src/lib.rs"),
            ("core", "platform/xtask/src/main.rs"),
            ("methods", "rust-core/stat-api/src/lib.rs"),
            ("methods", "docs/progress/LEDGER.md"),
            ("methods", "docs/agent/CONTEXT.md"),
            ("methods", ".github/workflows/ci-fast.yml"),
            ("methods", "Cargo.toml"),
        ];
        for (workstream, path) in forbidden {
            assert!(refused(workstream, path, true), "{workstream} {path}");
        }
    }

    #[test]
    fn bridge_files_can_only_be_created_by_core() {
        let bridge = "rust-core/stat-methods/src/lib.rs";
        assert!(!refused("core", bridge, false));
        assert!(refused("core", bridge, true));
        assert!(!refused("methods", bridge, true));
        assert!(refused("platform", bridge, false));
    }

    #[test]
    fn names_the_owner() {
        let ownership = repository();
        let platform = ownership.workstream("platform").expect("platform");
        let owner = |path| ownership.refusal(platform, path, true);
        assert_eq!(owner("app/x.rs").as_deref(), Some("app"));
        assert_eq!(
            owner("docs/progress/LEDGER-METHODS.md").as_deref(),
            Some("methods")
        );
        assert_eq!(
            owner("tools/x.rs").as_deref(),
            Some("nobody (add it to .github/ownership.toml)")
        );
    }
}
