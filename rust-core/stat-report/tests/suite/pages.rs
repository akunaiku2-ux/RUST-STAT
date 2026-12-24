use std::collections::BTreeMap;

use stat_contract::{
    DType, Measure, MethodDescriptor, OptionSpec, Profile, Reference, Slot, VerificationLevel,
};
use stat_report::page::{Problem, audit, render};

/// An invented method that uses every kind of entry.
fn method() -> MethodDescriptor {
    let choices = ["a|b", "both"];
    let doi = Reference::new(
        "one",
        "One, A. (1999). Title [Draft].",
        "",
        "the *main* formula.",
    )
    .with_doi("10.1000/1")
    .verified();
    let url =
        Reference::new("two", "Two, B. (2001). Manual.", "", "").with_url("https://x.org/a_b");
    MethodDescriptor::new("general.test.invented", "Karangan", "Invented a_b test")
        .with_description("Karangan.", "Compares <x> with y.")
        .with_profiles(&[Profile::Neutral, Profile::Spss, Profile::Stata])
        .with_slot(Slot::new("y", "Terikat", "Dependent").with_measures(&[Measure::Scale]))
        .with_slot(
            Slot::new("x", "Bebas", "Independent")
                .with_count(1, None)
                .with_dtypes(&[DType::F64, DType::I64])
                .optional(),
        )
        .with_slot(Slot::new("g", "Kelompok", "Groups").with_count(2, Some(3)))
        .with_option(
            OptionSpec::float("level", "Taraf", "Level", 0.95)
                .with_range(Some(0.5), Some(1.0))
                .with_default_for(Profile::Spss, 0.9)
                .with_default_for(Profile::Eviews, 0.8),
        )
        .with_option(OptionSpec::choice("side", "Sisi", "Side", &choices, "a|b"))
        .with_option(OptionSpec::boolean("exact", "Eksak", "Exact", false).advanced())
        .with_option(
            OptionSpec::integer("draws", "Ulangan", "Draws", 99).with_range(Some(1.0), None),
        )
        .with_option(OptionSpec::text("name", "Nama", "Name", ""))
        .with_reference(doi)
        .with_reference(url)
        .with_verification(VerificationLevel::Published, &["One (1999), table 2"])
}

const SKELETON: &str = "\
# Invented a\\_b test

Method ID: `general.test.invented`. Profiles: `neutral`, `spss`, `stata`.

Compares \\<x\\> with y.

## When to use it

_To be written._

## Assumptions

_To be written._

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Dependent | `y` | 1 | scale | any |
| Independent | `x` | 1 or more, optional | any | number, whole number |
| Groups | `g` | 2 to 3 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Level | `level` | number, 0.5 to 1 | `0.95`; `0.9` under `spss` |
| Side | `side` | `a\\|b`, `both` | `a\\|b` |
| Exact (advanced) | `exact` | `true` or `false` | `false` |
| Draws | `draws` | whole number, at least 1 | `99` |
| Name | `name` | text | empty |

## Output

_To be written._

## References

- One, A. (1999). Title \\[Draft\\]. <https://doi.org/10.1000/1> Used for: the \\*main\\* formula.
- Two, B. (2001). Manual. <https://x.org/a_b> (citation not checked)

## Verification

T2, compared with published values.

- One (1999), table 2
";

#[test]
fn the_skeleton_shows_the_whole_catalog_entry() {
    let page = render(&method(), None).expect("renders");
    assert_eq!(page.text, SKELETON);
    assert_eq!(page.unwritten, ["When to use it", "Assumptions", "Output"]);
    let bare = MethodDescriptor::new("general.test.bare", "Kosong", "Bare");
    let page = render(&bare, None).expect("renders").text;
    for line in [
        "This method takes no variables.",
        "This method has no options.",
        "None listed.",
        "No evidence recorded.",
    ] {
        assert!(page.contains(line), "{line}");
    }
}

/// The skeleton with its three sections written; one contains a heading inside a code block.
fn written() -> String {
    SKELETON
        .replacen("_To be written._", "For *two* groups.", 1)
        .replacen(
            "_To be written._",
            "- Independence.\n\n```text\n## no heading\n```",
            1,
        )
        .replacen("_To be written._", "One table.\n\n### Details\n\nMore.", 1)
}

#[test]
fn written_sections_survive_a_change_of_the_catalog() {
    let page = render(&method(), Some(&written())).expect("renders");
    assert_eq!(page.text, written());
    assert_eq!(page.unwritten, [] as [&str; 0]);
    let changed = method().with_option(OptionSpec::boolean("new", "Baru", "New", true));
    let page = render(&changed, Some(&written())).expect("renders");
    let row = "| Name | `name` | text | empty |\n";
    let longer = format!("{row}| New | `new` | `true` or `false` | `true` |\n");
    assert_eq!(page.text, written().replace(row, &longer));
}

fn pages(text: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(method().id, text.to_string())])
}

#[test]
fn the_audit_reports_what_has_to_be_done() {
    let id = method().id;
    let methods = [method()];
    assert_eq!(audit(&methods, &pages(&written())), []);
    let windows = written().replace('\n', "\r\n");
    assert_eq!(audit(&methods, &pages(&windows)), []);

    let sections = vec!["When to use it", "Assumptions", "Output"];
    let unwritten = Problem::Unwritten {
        id: id.clone(),
        sections,
    };
    let outdated = |text: &str| Problem::Outdated {
        id: id.clone(),
        text: text.to_string(),
    };
    let missing = audit(&methods, &BTreeMap::new());
    assert_eq!(missing, [unwritten.clone(), outdated(SKELETON)]);
    assert_eq!(audit(&methods, &pages(SKELETON)), [unwritten]);
    let old = written().replace("`0.95`", "`0.99`");
    assert_eq!(audit(&methods, &pages(&old)), [outdated(&written())]);
    assert_eq!(
        audit(&[], &pages(SKELETON)),
        [Problem::Orphan { id: id.clone() }]
    );

    for heading in ["History", "Options"] {
        let extra = format!("{}\n## {heading}\n\nText.\n", written());
        let section = heading.to_string();
        let unknown = Problem::Unknown {
            id: id.clone(),
            section,
        };
        assert_eq!(audit(&methods, &pages(&extra)), [unknown]);
    }
}
