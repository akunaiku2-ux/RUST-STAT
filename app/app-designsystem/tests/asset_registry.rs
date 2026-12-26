use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use app_designsystem::{IconId, IconSize, IconStyle, RtlMetadata};
use serde_json::Value;

fn assets_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons")
}

fn expected_files() -> BTreeSet<String> {
    let mut expected = BTreeSet::new();
    for id in IconId::ALL {
        for size in IconSize::ALL {
            for style in IconStyle::ALL {
                expected.insert(id.asset_path(size, style));
            }
        }
    }
    expected
}

#[test]
fn registry_has_no_missing_or_orphaned_svg_assets() {
    let expected = expected_files();
    assert_eq!(expected.len(), 180);
    let mut actual = BTreeSet::new();
    for entry in std::fs::read_dir(assets_dir()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "svg") {
            actual.insert(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    assert_eq!(actual, expected, "missing/orphaned SVG assets");
    for id in IconId::ALL {
        for size in IconSize::ALL {
            for style in IconStyle::ALL {
                let path = assets_dir().join(id.asset_path(size, style));
                assert_eq!(id.asset_data(size, style), std::fs::read(path).unwrap());
            }
        }
    }
}

#[test]
fn provenance_matches_every_embedded_asset_and_budget() {
    let root = assets_dir();
    let provenance: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("PROVENANCE.json")).unwrap())
            .unwrap();
    assert_eq!(provenance["file_count"], 180);
    assert_eq!(provenance["source_commit"].as_str().unwrap().len(), 40);
    let files = provenance["files"].as_array().unwrap();
    assert_eq!(files.len(), 180);
    let mut total_svg_bytes = 0_usize;
    for record in files {
        let name = record["file"].as_str().unwrap();
        let data = std::fs::read(root.join(name)).unwrap();
        assert_eq!(data.len(), record["bytes"].as_u64().unwrap() as usize);
        assert!(data.len() <= 524_288, "{name}");
        total_svg_bytes += data.len();
        let id = IconId::ALL
            .into_iter()
            .find(|id| id.semantic_name() == record["semantic_name"].as_str().unwrap())
            .unwrap();
        let size = IconSize::ALL
            .into_iter()
            .find(|size| size.pixels() as u64 == record["size"].as_u64().unwrap())
            .unwrap();
        let style = IconStyle::ALL
            .into_iter()
            .find(|style| style.as_str() == record["style"].as_str().unwrap())
            .unwrap();
        assert_eq!(id.asset_data(size, style), data);
    }
    assert_eq!(total_svg_bytes, 132_085);
    let folder_bytes: usize = std::fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().metadata().unwrap().len() as usize)
        .sum();
    assert!(
        folder_bytes <= 1_048_576,
        "icon folder is {folder_bytes} bytes"
    );
}

#[test]
fn licence_files_and_rtl_metadata_are_explicit() {
    let root = assets_dir();
    assert!(
        std::fs::read_to_string(root.join("LICENSE.fluent-system-icons.txt"))
            .unwrap()
            .contains("Copyright (c) 2020 Microsoft Corporation")
    );
    assert!(
        root.join("LICENSE.fluent-system-icons-NOTICE.txt")
            .is_file()
    );
    assert!(root.join("ATTRIBUTION.md").is_file());
    let mirrored: BTreeSet<_> = IconId::ALL
        .into_iter()
        .filter(|id| id.rtl_metadata() == RtlMetadata::Mirror)
        .map(IconId::semantic_name)
        .collect();
    assert_eq!(
        mirrored,
        BTreeSet::from(["Arrow Redo", "Arrow Undo", "Folder Open"])
    );
    assert_eq!(IconId::ArrowLeft.rtl_metadata(), RtlMetadata::Unspecified);
}
