//! Master prompt B.10: every case under `qa/reference-data` runs through `stat-api` and its
//! results are compared. Task P-011 defines the case format and extends this test. Until then a
//! case file fails the test instead of being skipped.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::{fs, io};

fn collect_cases(folder: &Path, cases: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("a readable folder") {
        let path = entry.expect("a readable entry").path();
        if path.is_dir() {
            collect_cases(&path, cases);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            cases.push(path);
        }
    }
}

#[test]
fn every_reference_case_runs() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../qa/reference-data");
    let mut cases = Vec::new();
    if folder.exists() {
        collect_cases(&folder, &mut cases);
    }
    // Written to the handle, so that the test harness does not capture the count.
    let count = cases.len();
    writeln!(io::stderr(), "reference data cases: {count}").expect("stderr");
    assert!(
        cases.is_empty(),
        "no case format yet (task P-011): {cases:?}"
    );
}
