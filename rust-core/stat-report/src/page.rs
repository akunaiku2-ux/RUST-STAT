//! The page of a method, `docs/methods/<id>.md` (master prompt B.8, point 2).
//!
//! The catalog entry determines the title, the description, the variables, the options, the
//! references and the evidence. A person writes when to use the method, what it assumes and what it
//! reports. [`render`] rewrites the first kind and keeps the second, so that a page can be brought up
//! to date at any time.

use std::collections::BTreeMap;

use serde_json::Value;
use stat_contract::{
    DType, Measure, MethodDescriptor, OptionSpec, OptionType, Profile, Reference, Slot,
    VerificationLevel,
};

/// Stands in a section that nobody has written yet.
const UNWRITTEN: &str = "_To be written._";

/// The sections of a page in order; `true` marks the ones that a person writes.
const SECTIONS: [(&str, bool); 7] = [
    ("When to use it", true),
    ("Assumptions", true),
    ("Variables", false),
    ("Options", false),
    ("Output", true),
    ("References", false),
    ("Verification", false),
];

/// A page as it should be.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Page {
    pub text: String,
    /// Sections that still have to be written.
    pub unwritten: Vec<&'static str>,
}

/// What is wrong with the page of a method.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The page is missing or differs from the catalog; this is the page as it should be.
    Outdated { id: String, text: String },
    /// Sections of the page that nobody has written.
    Unwritten {
        id: String,
        sections: Vec<&'static str>,
    },
    /// The page has a section that would be lost.
    Unknown { id: String, section: String },
    /// A page whose method is not in the catalog.
    Orphan { id: String },
}

/// The page of a method. The sections written by a person come from `existing`; without a page they
/// contain a placeholder.
///
/// # Errors
///
/// The heading of a section in `existing` that pages do not have, or that occurs twice.
pub fn render(method: &MethodDescriptor, existing: Option<&str>) -> Result<Page, String> {
    let written = sections(existing.unwrap_or_default())?;
    let mut text = format!(
        "# {}\n\nMethod ID: `{}`",
        escape(&method.title_en),
        method.id
    );
    let profiles: Vec<String> = method.profiles_supported.iter().map(profile).collect();
    text.push_str(&format!(". Profiles: {}.\n\n", profiles.join(", ")));
    text.push_str(&format!("{}\n", escape(&method.description_en)));
    let mut unwritten = Vec::new();
    for (heading, by_person) in SECTIONS {
        let body = if by_person {
            let body = written.get(heading).map_or("", |body| body.trim());
            if body.is_empty() || body == UNWRITTEN {
                unwritten.push(heading);
                UNWRITTEN.to_string()
            } else {
                body.to_string()
            }
        } else {
            match heading {
                "Variables" => variables(&method.slots),
                "Options" => options(method),
                "References" => references(&method.references),
                _ => verification(method),
            }
        };
        text.push_str(&format!("\n## {heading}\n\n{body}\n"));
    }
    Ok(Page { text, unwritten })
}

/// Compares the pages, by method ID, with the catalog entries of the implemented methods.
pub fn audit(methods: &[MethodDescriptor], pages: &BTreeMap<String, String>) -> Vec<Problem> {
    let mut problems = Vec::new();
    for method in methods {
        let id = method.id.clone();
        // A checkout on Windows can have other line ends.
        let existing = pages.get(&id).map(|page| page.replace("\r\n", "\n"));
        let page = match render(method, existing.as_deref()) {
            Ok(page) => page,
            Err(section) => {
                problems.push(Problem::Unknown { id, section });
                continue;
            }
        };
        if !page.unwritten.is_empty() {
            problems.push(Problem::Unwritten {
                id: id.clone(),
                sections: page.unwritten,
            });
        }
        if existing.as_ref() != Some(&page.text) {
            let text = page.text;
            problems.push(Problem::Outdated { id, text });
        }
    }
    for id in pages.keys() {
        if !methods.iter().any(|method| method.id == *id) {
            problems.push(Problem::Orphan { id: id.clone() });
        }
    }
    problems
}

/// The body of each section by heading. Headings inside fenced code do not count.
fn sections(page: &str) -> Result<BTreeMap<&str, String>, String> {
    let mut found: BTreeMap<&str, String> = BTreeMap::new();
    let mut current: Option<&str> = None;
    let mut fenced = false;
    for line in page.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if let Some(heading) = line.strip_prefix("## ").filter(|_| !fenced) {
            let heading = heading.trim();
            let known = SECTIONS.iter().any(|(name, _)| *name == heading);
            if !known || found.insert(heading, String::new()).is_some() {
                return Err(heading.to_string());
            }
            current = Some(heading);
        } else if let Some(body) = current.and_then(|heading| found.get_mut(heading)) {
            body.push_str(line);
            body.push('\n');
        }
    }
    Ok(found)
}

fn variables(slots: &[Slot]) -> String {
    if slots.is_empty() {
        return "This method takes no variables.".to_string();
    }
    let mut table = String::from(
        "| Role | Key | Columns | Measurement level | Storage type |\n|---|---|---|---|---|",
    );
    for slot in slots {
        let count = match (slot.min, slot.max) {
            (min, Some(max)) if min == max => min.to_string(),
            (min, Some(max)) => format!("{min} to {max}"),
            (min, None) => format!("{min} or more"),
        };
        let needed = if slot.required { "" } else { ", optional" };
        let measures: Vec<&str> = slot.accepts.measures.iter().map(measure).collect();
        let dtypes: Vec<&str> = slot.accepts.dtypes.iter().map(dtype).collect();
        table.push_str(&format!(
            "\n| {} | `{}` | {count}{needed} | {} | {} |",
            escape(&slot.label_en),
            slot.key,
            any(&measures),
            any(&dtypes)
        ));
    }
    table
}

/// The names, or `any` when the slot does not restrict them.
fn any(names: &[&str]) -> String {
    if names.is_empty() {
        "any".to_string()
    } else {
        names.join(", ")
    }
}

fn options(method: &MethodDescriptor) -> String {
    if method.options.is_empty() {
        return "This method has no options.".to_string();
    }
    let mut table = String::from("| Option | Key | Values | Default |\n|---|---|---|---|");
    for option in &method.options {
        let advanced = if option.advanced { " (advanced)" } else { "" };
        table.push_str(&format!(
            "\n| {}{advanced} | `{}` | {} | {} |",
            escape(&option.label_en),
            option.key,
            values(option),
            defaults(option, &method.profiles_supported)
        ));
    }
    table
}

fn values(option: &OptionSpec) -> String {
    let kind = match option.kind {
        OptionType::Bool => "`true` or `false`",
        OptionType::Int => "whole number",
        OptionType::Float => "number",
        OptionType::Enum => {
            let choices: Vec<String> = option.choices.iter().map(|choice| code(choice)).collect();
            return choices.join(", ");
        }
        _ => "text",
    };
    match (option.min, option.max) {
        (Some(min), Some(max)) => format!("{kind}, {min} to {max}"),
        (Some(min), None) => format!("{kind}, at least {min}"),
        (None, Some(max)) => format!("{kind}, at most {max}"),
        (None, None) => kind.to_string(),
    }
}

/// The default, followed by the supported profiles that differ from it.
fn defaults(option: &OptionSpec, profiles: &[Profile]) -> String {
    let general = option.default_for(Profile::Neutral);
    let mut text = json(general);
    for &supported in profiles {
        let value = option.default_for(supported);
        if value != general {
            text.push_str(&format!("; {} under {}", json(value), profile(&supported)));
        }
    }
    text
}

fn json(value: &Value) -> String {
    match value {
        Value::Null => "none".to_string(),
        Value::String(text) if text.is_empty() => "empty".to_string(),
        Value::String(text) => code(text),
        other => code(&other.to_string()),
    }
}

fn references(references: &[Reference]) -> String {
    if references.is_empty() {
        return "None listed.".to_string();
    }
    let lines: Vec<String> = references
        .iter()
        .map(|reference| {
            let mut line = format!("- {}", escape(&reference.citation_text));
            if let Some(doi) = &reference.doi {
                line.push_str(&format!(" <https://doi.org/{doi}>"));
            } else if let Some(url) = &reference.url {
                line.push_str(&format!(" <{url}>"));
            }
            if !reference.why_en.is_empty() {
                line.push_str(&format!(" Used for: {}", escape(&reference.why_en)));
            }
            if !reference.verified {
                line.push_str(" (citation not checked)");
            }
            line
        })
        .collect();
    lines.join("\n")
}

fn verification(method: &MethodDescriptor) -> String {
    let Some(verification) = &method.verification else {
        return "No evidence recorded.".to_string();
    };
    let level = match verification.level {
        VerificationLevel::Certified => "T1, compared with certified reference values.",
        VerificationLevel::Published => "T2, compared with published values.",
        VerificationLevel::ReferenceImpl => {
            "T3, compared with a second implementation that uses another algorithm."
        }
        VerificationLevel::PropertyOnly => {
            "T4, checked by properties and simulation only; no reference values are available."
        }
        _ => "Unknown level.",
    };
    let mut text = level.to_string();
    if !verification.sources.is_empty() {
        text.push('\n');
    }
    for source in &verification.sources {
        text.push_str(&format!("\n- {}", escape(source)));
    }
    text
}

fn profile(profile: &Profile) -> String {
    let name = match profile {
        Profile::Neutral => "neutral",
        Profile::Spss => "spss",
        Profile::Stata => "stata",
        Profile::Eviews => "eviews",
        Profile::Smartpls => "smartpls",
        _ => "unknown",
    };
    code(name)
}

fn measure(measure: &Measure) -> &'static str {
    match measure {
        Measure::Nominal => "nominal",
        Measure::Ordinal => "ordinal",
        Measure::Scale => "scale",
        _ => "unknown",
    }
}

fn dtype(dtype: &DType) -> &'static str {
    match dtype {
        DType::F64 => "number",
        DType::I64 => "whole number",
        DType::Str => "text",
        DType::Bool => "true or false",
        DType::Date => "date",
        DType::Datetime => "date and time",
        _ => "unknown",
    }
}

/// A code span that is also safe in a table.
fn code(text: &str) -> String {
    format!("`{}`", text.replace('|', "\\|"))
}

/// Text without the characters that Markdown would interpret.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if matches!(
            character,
            '\\' | '`' | '*' | '_' | '<' | '>' | '[' | ']' | '|'
        ) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}
