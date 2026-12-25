//! Generate the review artifacts in the same directory that CI uploads.

use std::path::PathBuf;

use app_designsystem::gallery::write_gallery;
use app_designsystem::usage::main_navigation;
use app_designsystem::{IconId, IconSize, IconState, IconStyle, IconTheme};
use nalar_graphics::encode::{crc32, decode_nalar_png, ico_entries};
use nalar_identity::ICO_SIZES;

#[test]
fn generate_and_decode_headless_gallery() {
    let output = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/digest/a044-gallery");
    let report = write_gallery(&output).expect("write A-044 gallery");
    let palette_rows = 5;
    let variant_renders = IconId::ALL.len() * IconSize::ALL.len() * IconStyle::ALL.len();
    let expected_renders = variant_renders // variants sheet
        + variant_renders // three native contact sheets
        + IconId::ALL.len() * IconState::ALL.len() * IconTheme::ALL.len()
        + main_navigation().len() * IconSize::ALL.len() * IconStyle::ALL.len() * 5
        + palette_rows * ICO_SIZES.len() // identity sizes
        + palette_rows * 2 // native identity mark and wordmark
        + palette_rows * 4 // compact identity review
        + ICO_SIZES.len(); // ICO entries
    println!(
        "A044-DEBUG renders expected={expected_renders} actual={}",
        report.renders
    );
    assert_eq!(expected_renders, 1_044);
    assert_eq!(report.renders, expected_renders);
    let actual_files = std::fs::read_dir(&output)
        .expect("read gallery directory")
        .map(|entry| entry.expect("gallery directory entry"))
        .count();
    println!(
        "A044-DEBUG files report={} actual={actual_files}",
        report.files
    );
    assert_eq!((report.files, actual_files), (13, 13));

    // Diagnostic renders reconstructed from CI annotations were visually reviewed; the required
    // current-head CI artifact ZIP has not been downloaded. CRC-32 is a regression fingerprint,
    // not cryptographic provenance or visual acceptance; diagnostic SHA-256 values are in JOURNAL.
    let expected = [
        ("variants.png", 168, 840, 0x5aaf151f, 0xa01cd53f),
        ("icons-16-contact.png", 32, 480, 0x614869fa, 0x62b0f5f6),
        ("icons-20-contact.png", 40, 600, 0x1179b205, 0x69ad5f91),
        ("icons-24-contact.png", 48, 720, 0x840ae33d, 0xacffe739),
        ("icons-light.png", 840, 140, 0x283cfa24, 0x9ff78ea1),
        ("icons-dark.png", 840, 140, 0x11deceae, 0x3e33f96a),
        ("icons-high-contrast.png", 840, 140, 0x60153574, 0x1a5b3a95),
        ("dpi.png", 400, 2400, 0x9156e59a, 0xaeaaff2d),
        ("identity-sizes.png", 2376, 1320, 0x8d23918a, 0x39e5f4b0),
        ("identity-16.png", 640, 700, 0x20a15d5e, 0x166a23fd),
        ("identity-review.png", 224, 480, 0xa088e155, 0x2bb7c696),
    ];
    for (name, width, height, encoded_crc, pixel_crc) in expected {
        let bytes = std::fs::read(output.join(name)).expect("gallery PNG");
        let decoded = decode_nalar_png(&bytes).expect("decode gallery PNG");
        println!(
            "A044-DEBUG png={name} encoded={:08x} pixel={:08x}",
            crc32(&bytes),
            crc32(decoded.pixels())
        );
        assert_eq!(
            (decoded.width(), decoded.height()),
            (width, height),
            "{name}"
        );
        assert_eq!(crc32(&bytes), encoded_crc, "{name} encoded baseline");
        assert_eq!(crc32(decoded.pixels()), pixel_crc, "{name} pixel baseline");
        assert!(
            decoded.pixels().windows(4).any(|pixel| pixel != [0; 4]),
            "{name}"
        );
    }
    let ico = std::fs::read(output.join("nalar.ico")).expect("gallery ICO");
    assert_eq!(crc32(&ico), 0xa02688e7, "ICO encoded baseline");
    let entries = ico_entries(&ico).expect("decode gallery ICO");
    assert_eq!(entries.len(), ICO_SIZES.len());
    let expected_ico = [
        (16, 0x9593b2e3, 0x15f72354),
        (20, 0x799cb819, 0xd8f7e79c),
        (24, 0xbf39b670, 0xebd0838a),
        (32, 0x3cfe12c9, 0xc8606bfe),
        (40, 0xd3dcd3dc, 0x602db5c8),
        (48, 0x95acd663, 0x48635f51),
        (64, 0xfc763bec, 0xfd998ee1),
        (128, 0xfd879728, 0x210dc132),
        (256, 0x8c782cf8, 0x7720c586),
    ];
    for (entry, (size, encoded_crc, pixel_crc)) in entries.iter().zip(expected_ico) {
        assert_eq!((entry.width, entry.height), (size as u16, size as u16));
        let png = &ico[entry.png_offset..entry.png_offset + entry.png_length];
        let image = decode_nalar_png(png).expect("decode gallery ICO image");
        println!(
            "A044-DEBUG ico={size} encoded={:08x} pixel={:08x}",
            crc32(png),
            crc32(image.pixels())
        );
        assert_eq!((image.width(), image.height()), (size, size));
        assert_eq!(crc32(png), encoded_crc, "ICO {size} encoded baseline");
        assert_eq!(
            crc32(image.pixels()),
            pixel_crc,
            "ICO {size} pixel baseline"
        );
        assert!(image.is_nonempty());
    }
    let manifest =
        std::fs::read_to_string(output.join("gallery-manifest.md")).expect("gallery manifest");
    println!(
        "A044-DEBUG manifest human={} count={} files_placeholder={} renders_placeholder={}",
        manifest.contains("Human visual inspection remains required"),
        manifest.contains("13 files and 1,044 render requests"),
        manifest.contains("{files}"),
        manifest.contains("{renders}")
    );
    assert!(manifest.contains("Human visual inspection remains required"));
    assert!(manifest.contains("13 files and 1,044 render requests"));
    assert!(!manifest.contains("{files}"));
    assert!(!manifest.contains("{renders}"));
    assert_eq!(variant_renders, 180);
}
