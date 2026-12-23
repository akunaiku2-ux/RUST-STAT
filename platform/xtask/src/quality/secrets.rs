//! Credentials of common providers, in the tracked files and in the lines that new commits add.
//! A finding never prints the value.

use std::path::Path;

use super::{Checked, problem};
use crate::git::Repo;
use crate::report::Level;

/// A token is `prefix` followed by at least `length` ASCII letters, digits or `extra` characters.
struct Token {
    label: &'static str,
    prefix: &'static str,
    length: usize,
    extra: &'static str,
}

const fn token(
    label: &'static str,
    prefix: &'static str,
    length: usize,
    extra: &'static str,
) -> Token {
    Token {
        label,
        prefix,
        length,
        extra,
    }
}

const TOKENS: [Token; 15] = [
    token("GitHub token", "ghp_", 36, ""),
    token("GitHub OAuth token", "gho_", 36, ""),
    token("GitHub user token", "ghu_", 36, ""),
    token("GitHub app token", "ghs_", 36, ""),
    token("GitHub refresh token", "ghr_", 36, ""),
    token("GitHub fine-grained token", "github_pat_", 22, "_"),
    token("AWS access key", "AKIA", 16, ""),
    token("AWS temporary key", "ASIA", 16, ""),
    token("Google API key", "AIza", 35, "_-"),
    token("Slack bot token", "xoxb-", 10, "-"),
    token("Slack user token", "xoxp-", 10, "-"),
    token("Slack app token", "xapp-", 10, "-"),
    token("Stripe live key", "sk_live_", 24, ""),
    token("npm token", "npm_", 36, ""),
    token("PyPI token", "pypi-AgEIcHlwaS5vcmc", 16, "_-"),
];

/// Split so that this file does not match its own rule.
const KEY_END: &str = concat!("PRIVATE ", "KEY-----");

/// The kind of credential on a line.
fn find(line: &str) -> Option<&'static str> {
    if line.contains("-----BEGIN ") && line.contains(KEY_END) {
        return Some("private key");
    }
    TOKENS
        .iter()
        .find(|token| token.matches(line))
        .map(|token| token.label)
}

impl Token {
    fn matches(&self, line: &str) -> bool {
        line.match_indices(self.prefix).any(|(index, _)| {
            let before = line[..index].chars().next_back();
            let rest = &line[index + self.prefix.len()..];
            let length = rest
                .chars()
                .take_while(|&c| c.is_ascii_alphanumeric() || self.extra.contains(c))
                .count();
            length >= self.length && !before.is_some_and(|c| c.is_ascii_alphanumeric())
        })
    }
}

pub fn check(root: &Path, tracked: &[&str], commits: &[String]) -> Result<Checked, String> {
    let mut checked = Checked::default();
    for &path in tracked {
        let content = std::fs::read(root.join(path))
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        for (index, line) in String::from_utf8_lossy(&content).lines().enumerate() {
            if let Some(label) = find(line) {
                let message = format!("{label}: revoke it and remove it");
                let line = Some(index as u64 + 1);
                checked
                    .strict
                    .push(problem("secret", Some(path), line, message));
            }
        }
    }
    let repo = Repo { root };
    for sha in commits {
        let patch = repo.run(&[
            "show",
            "--format=",
            "--unified=0",
            "--no-color",
            "--no-renames",
            sha,
            "--",
        ])?;
        let mut file = "";
        for line in patch.lines() {
            if let Some(path) = line.strip_prefix("+++ b/") {
                file = path;
            } else if let Some(label) = line.strip_prefix('+').and_then(find)
                && !checked
                    .strict
                    .iter()
                    .any(|f| f.file.as_deref() == Some(file))
            {
                // Removed by a later commit, but still in the history of the branch. History is
                // not rewritten, so this warns instead of failing.
                let short = sha.get(..7).unwrap_or(sha);
                let message = format!("commit {short} added a {label}: revoke it");
                let mut finding = problem("secret", Some(file), None, message);
                finding.level = Level::Warning;
                checked.strict.push(finding);
            }
        }
    }
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_tokens_of_the_full_length() {
        let token = format!("token = \"ghp_{}\"", "a1".repeat(18));
        assert_eq!(find(&token), Some("GitHub token"));
        let aws = format!("AKIA{}", "Q7".repeat(8));
        assert_eq!(find(&aws), Some("AWS access key"));
        let key = format!("-----BEGIN RSA {KEY_END}");
        assert_eq!(find(&key), Some("private key"));
        assert_eq!(find("ghp_short and AKIA alone"), None);
        assert_eq!(find(&format!("xghp_{}", "a".repeat(36))), None);
    }
}
