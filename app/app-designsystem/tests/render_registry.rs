use std::sync::Arc;

use app_designsystem::{
    AccentPalette, ContrastColors, IconError, IconId, IconRenderer, IconRequest, IconSize,
    IconState, IconStyle, IconTheme,
};
use nalar_graphics::DpiScale;
use nalar_graphics::Rgba;
use nalar_graphics::encode::{decode_nalar_png, ico_entries};
use nalar_identity::{BrandTokens, ICO_SIZES};

const DPI: [u16; 5] = [100, 125, 150, 200, 300];

fn scale(percent: u16) -> DpiScale {
    DpiScale::new(percent).unwrap()
}

fn contrast() -> ContrastColors {
    ContrastColors {
        canvas_text: Rgba::WHITE,
        highlight: Rgba::opaque(255, 255, 0),
        disabled: Rgba::opaque(120, 120, 120),
    }
}

#[test]
fn every_asset_renders_nonempty_at_every_required_size_style_and_dpi() {
    let renderer = IconRenderer::new(4 * 1024 * 1024);
    let mut renders = 0_usize;
    for id in IconId::ALL {
        for size in IconSize::ALL {
            for style in IconStyle::ALL {
                for percent in DPI {
                    let request = IconRequest::new(id, size, IconState::Normal)
                        .with_style(style)
                        .with_dpi(scale(percent));
                    let rendered = renderer.render(request).unwrap_or_else(|error| {
                        panic!("{id:?} {size:?} {style:?} {percent}%: {error}")
                    });
                    let expected = scale(percent).pixel_size(size.pixels()).unwrap();
                    assert_eq!(rendered.image().width(), expected);
                    assert_eq!(rendered.image().height(), expected);
                    assert!(rendered.image().is_nonempty());
                    renders += 1;
                }
            }
        }
    }
    assert_eq!(renders, 900);
}

#[test]
fn every_theme_and_state_has_a_tint_and_nonempty_render() {
    let renderer = IconRenderer::default();
    for theme in IconTheme::ALL {
        for state in IconState::ALL {
            for id in IconId::ALL {
                let request = IconRequest::new(id, IconSize::Navigation, state)
                    .with_theme(theme)
                    .with_contrast(contrast());
                let rendered = renderer.render(request).unwrap();
                assert!(rendered.image().is_nonempty());
                if state == IconState::Selected {
                    assert_eq!(request.style(), IconStyle::Filled);
                }
            }
        }
    }
    let missing = IconRequest::new(IconId::Add, IconSize::Button, IconState::Normal)
        .with_theme(IconTheme::HighContrast);
    assert!(matches!(
        missing.tint(),
        Err(IconError::MissingContrastColors)
    ));
}

#[test]
fn cache_hits_are_shared_and_pixel_inputs_invalidate() {
    let renderer = IconRenderer::default();
    let accent = AccentPalette::new(
        Rgba::opaque(1, 2, 3),
        Rgba::opaque(4, 5, 6),
        Rgba::opaque(7, 8, 9),
    );
    let request =
        IconRequest::new(IconId::Add, IconSize::Button, IconState::Hover).with_accent(accent);
    let first = renderer.render(request).unwrap();
    let second = renderer.render(request).unwrap();
    assert!(Arc::ptr_eq(first.image(), second.image()));
    assert!(renderer.cache_stats().hits >= 1);

    let changed = renderer
        .render(request.with_accent(AccentPalette::new(
            Rgba::opaque(20, 30, 40),
            Rgba::opaque(50, 60, 70),
            Rgba::opaque(80, 90, 100),
        )))
        .unwrap();
    assert_ne!(first.tint(), changed.tint());
    assert_ne!(first.image().pixels(), changed.image().pixels());

    let scaled = renderer.render(request.with_dpi(scale(300))).unwrap();
    assert_eq!(scaled.image().width(), 60);
    let mirrored = renderer
        .render(
            IconRequest::new(IconId::FolderOpen, IconSize::Button, IconState::Normal)
                .with_mirror(true),
        )
        .unwrap();
    let normal = renderer
        .render(IconRequest::new(
            IconId::FolderOpen,
            IconSize::Button,
            IconState::Normal,
        ))
        .unwrap();
    assert_ne!(mirrored.image().pixels(), normal.image().pixels());
}

#[test]
fn physical_origin_is_snapped_without_changing_logical_size() {
    let renderer = IconRenderer::default();
    let rendered = renderer
        .render(
            IconRequest::new(IconId::Add, IconSize::Dense, IconState::Normal)
                .with_dpi(scale(125))
                .at_logical_origin(1.25, -1.25),
        )
        .unwrap();
    assert_eq!(rendered.physical_origin(), (2, -2));
    assert_eq!(rendered.logical_size(), IconSize::Dense);
    assert_eq!(rendered.image().width(), 20);
}

#[test]
fn build_script_generated_ico_has_nine_decodable_sizes() {
    let path = std::path::Path::new(env!("NALAR_ICO_PATH"));
    assert!(path.is_file(), "missing build ICO {}", path.display());
    let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    assert!(
        path.canonicalize()
            .unwrap()
            .starts_with(workspace.join("target"))
    );
    let bytes = std::fs::read(path).unwrap();
    let entries = ico_entries(&bytes).unwrap();
    assert_eq!(entries.len(), ICO_SIZES.len());
    for (entry, size) in entries.iter().zip(ICO_SIZES) {
        assert_eq!(entry.width, size as u16);
        assert_eq!(entry.height, size as u16);
        let png = &bytes[entry.png_offset..entry.png_offset + entry.png_length];
        let image = decode_nalar_png(png).unwrap();
        assert_eq!((image.width(), image.height()), (size, size));
        assert!(image.is_nonempty());
        if size == 16 {
            let tokens = BrandTokens::LIGHT;
            for (x, y) in [(5, 4), (7, 6), (8, 8), (10, 10)] {
                assert_eq!(image.pixel(x, y), Some(tokens.accent_fill));
            }
            assert_eq!(image.pixel(2, 3), Some(tokens.on_accent));
            assert_eq!(image.pixel(7, 5), Some(tokens.regression));
        }
    }
}
