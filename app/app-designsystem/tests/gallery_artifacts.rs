//! Generate the review artifacts in the same directory that CI uploads.

use std::path::PathBuf;

use app_designsystem::gallery::write_gallery;
use app_designsystem::{IconId, IconSize, IconStyle};
use nalar_graphics::encode::{decode_nalar_png, ico_entries};
use nalar_identity::ICO_SIZES;

#[test]
fn generate_and_decode_headless_gallery() {
    let output = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/digest/a044-gallery");
    let report = write_gallery(&output).expect("write A-044 gallery");
    assert_eq!((report.files, report.renders), (13, 1_044));

    let expected = [
        ("variants.png", 168, 840),
        ("icons-16-contact.png", 32, 480),
        ("icons-20-contact.png", 40, 600),
        ("icons-24-contact.png", 48, 720),
        ("icons-light.png", 840, 140),
        ("icons-dark.png", 840, 140),
        ("icons-high-contrast.png", 840, 140),
        ("dpi.png", 400, 2400),
        ("identity-sizes.png", 2376, 1320),
        ("identity-16.png", 640, 700),
        ("identity-review.png", 224, 480),
    ];
    for (name, width, height) in expected {
        let bytes = std::fs::read(output.join(name)).expect("gallery PNG");
        let decoded = decode_nalar_png(&bytes).expect("decode gallery PNG");
        assert_eq!(
            (decoded.width(), decoded.height()),
            (width, height),
            "{name}"
        );
        assert!(
            decoded.pixels().windows(4).any(|pixel| pixel != [0; 4]),
            "{name}"
        );
    }
    let ico = std::fs::read(output.join("nalar.ico")).expect("gallery ICO");
    let entries = ico_entries(&ico).expect("decode gallery ICO");
    assert_eq!(entries.len(), ICO_SIZES.len());
    for (entry, size) in entries.iter().zip(ICO_SIZES) {
        assert_eq!((entry.width, entry.height), (size as u16, size as u16));
        let png = &ico[entry.png_offset..entry.png_offset + entry.png_length];
        let image = decode_nalar_png(png).expect("decode gallery ICO image");
        assert_eq!((image.width(), image.height()), (size, size));
        assert!(image.is_nonempty());
    }
    let manifest =
        std::fs::read_to_string(output.join("gallery-manifest.md")).expect("gallery manifest");
    assert!(manifest.contains("Human visual inspection remains required"));
    assert_eq!(
        IconId::ALL.len() * IconSize::ALL.len() * IconStyle::ALL.len(),
        180
    );
}
