//! GitHub Actions workflow commands (annotations, groups, job summary) and the GitHub CLI.

use std::io::Write;
use std::process::Command;

use serde_json::Value;

pub fn in_actions() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|v| v == "true")
}

fn escape_data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn escape_property(text: &str) -> String {
    escape_data(text).replace(':', "%3A").replace(',', "%2C")
}

/// Formats an annotation command; `level` is `error`, `warning` or `notice`.
pub fn annotation(level: &str, title: &str, message: &str) -> String {
    format!(
        "::{level} title={}::{}",
        escape_property(title),
        escape_data(message)
    )
}

/// The toolchain action installs problem matchers. They stay active while xtask itself compiles
/// (so its errors are annotated) and are removed here so that only the digest is annotated.
pub fn silence_rust_matchers() {
    if in_actions() {
        for owner in ["clippy", "rustfmt", "rust-panic"] {
            println!("::remove-matcher owner={owner}::");
        }
    }
}

/// Standard output of a GitHub CLI command; runners ship `gh`, which `GH_TOKEN` authorises.
pub fn gh(args: &[&str]) -> Result<String, String> {
    let output = Command::new("gh")
        .args(args)
        .output()
        .map_err(|error| format!("cannot run gh: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("gh {}: {}", args.join(" "), stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// True in a run started by `workflow_dispatch`.
pub fn dispatched() -> bool {
    std::env::var("GITHUB_EVENT_NAME").is_ok_and(|event| event == "workflow_dispatch")
}

fn variable(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("{name} is not set"))
}

/// The open pull request of the branch of this run, for runs started by `workflow_dispatch`.
pub fn open_pull_request() -> Result<Option<Value>, String> {
    let repository = variable("GITHUB_REPOSITORY")?;
    let branch = variable("GITHUB_REF_NAME")?;
    let owner = repository.split('/').next().unwrap_or_default();
    let path = format!("repos/{repository}/pulls?state=open&head={owner}:{branch}");
    let list: Value = serde_json::from_str(&gh(&["api", &path])?)
        .map_err(|error| format!("invalid pull request list: {error}"))?;
    let mut requests = list.as_array().into_iter().flatten();
    Ok(requests
        .find(|request| request["head"]["ref"] == branch.as_str())
        .cloned())
}

/// Sets a commit status on the commit of this run. GitHub does not count the check runs of a
/// `workflow_dispatch` run for a pull request, so dispatched lanes report statuses as well.
pub fn commit_status(context: &str, state: &str, description: &str) -> Result<(), String> {
    let repository = variable("GITHUB_REPOSITORY")?;
    let path = format!("repos/{repository}/statuses/{}", variable("GITHUB_SHA")?);
    let server = variable("GITHUB_SERVER_URL")?;
    let run = variable("GITHUB_RUN_ID")?;
    let target = format!("target_url={server}/{repository}/actions/runs/{run}");
    let state = format!("state={state}");
    let context = format!("context={context}");
    let description = format!("description={description}");
    let fields = [&state, &context, &description, &target];
    let mut args = vec!["api", "--method", "POST", path.as_str()];
    for field in fields {
        args.extend(["-f", field.as_str()]);
    }
    gh(&args).map(drop)
}

/// Sets an output of the current workflow step; does nothing outside Actions.
pub fn set_output(name: &str, value: &str) -> Result<(), String> {
    let Ok(path) = std::env::var("GITHUB_OUTPUT") else {
        return Ok(());
    };
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .and_then(|mut file| writeln!(file, "{name}={value}"))
        .map_err(|error| format!("cannot set the output {name}: {error}"))
}

/// Appends Markdown to the job summary when running in Actions.
pub fn append_summary(markdown: &str) {
    let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") else {
        return;
    };
    let written = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .and_then(|mut file| file.write_all(markdown.as_bytes()));
    if let Err(error) = written {
        eprintln!("warning: could not write the job summary: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_annotation_properties_and_data() {
        assert_eq!(
            annotation("error", "a:b,c", "50%\nnext"),
            "::error title=a%3Ab%2Cc::50%25%0Anext"
        );
    }
}
