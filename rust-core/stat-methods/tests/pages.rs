//! Every implemented method has an up-to-date page `docs/methods/<id>.md` (master prompt B.8).

use std::collections::BTreeMap;
use std::path::Path;

use stat_data::method::MethodRegistry;
use stat_report::page::{Problem, audit};

/// The pages of `docs/methods` by method ID. The directory does not exist before the first method.
fn pages() -> BTreeMap<String, String> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/methods");
    if !directory.exists() {
        return BTreeMap::new();
    }
    let entries = std::fs::read_dir(&directory).expect("a readable directory");
    entries
        .map(|entry| entry.expect("a readable entry").path())
        .map(|path| {
            assert_eq!(
                path.extension().and_then(|e| e.to_str()),
                Some("md"),
                "{path:?}"
            );
            let id = path.file_stem().and_then(|stem| stem.to_str());
            let text = std::fs::read_to_string(&path).expect("a readable page");
            (id.expect("a Unicode name").to_string(), text)
        })
        .collect()
}

/// Prints outdated pages as they should be, one JSON object per line and part. `dev-rust` shows the last
/// lines of the output, so that the pages can be copied without a local compiler.
#[test]
fn every_method_has_a_current_page() {
    let mut registry = MethodRegistry::new();
    stat_methods::register_all(&mut registry);
    let methods: Vec<_> = registry
        .methods()
        .map(|method| method.descriptor())
        .collect();
    let problems = audit(&methods, &pages());
    for problem in &problems {
        match problem {
            Problem::Outdated { id, text } => {
                // GitHub cuts an annotation after 4 KB.
                let characters: Vec<char> = text.chars().collect();
                for (part, text) in characters.chunks(2500).enumerate() {
                    let text: String = text.iter().collect();
                    let line = serde_json::json!({"outdated": id, "part": part, "page": text});
                    println!("{line}");
                }
            }
            other => println!("{other:?}"),
        }
    }
    assert!(
        problems.is_empty(),
        "{} problems in docs/methods",
        problems.len()
    );
}
