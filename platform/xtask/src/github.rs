//! GitHub Actions workflow commands (annotations, groups, job summary).

use std::io::Write;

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
