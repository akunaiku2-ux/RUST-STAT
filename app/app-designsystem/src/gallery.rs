//! Deterministic headless PNG/ICO artifact generation for human visual review.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::sync::Arc;

use nalar_graphics::encode::{EncodeError, encode_png};
use nalar_graphics::raster::RasterError;
use nalar_graphics::{DpiScale, RasterImage, Rgba, SvgError};
use nalar_identity::{
    BrandTokens, ICO_SIZES, IdentityError, MarkGeometry, MarkPalette, Wordmark, write_ico,
};

use crate::usage::main_navigation;
use crate::{
    ContrastColors, IconError, IconId, IconRenderer, IconRequest, IconSize, IconState, IconStyle,
    IconTheme,
};

const CELL: u32 = 28;
const DPI_CELL: u32 = 80;
const DPI: [u16; 5] = [100, 125, 150, 200, 300];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GalleryReport {
    pub files: usize,
    pub renders: usize,
}

#[derive(Debug)]
pub enum GalleryError {
    Icon(IconError),
    Svg(SvgError),
    Identity(IdentityError),
    Encode(EncodeError),
    Raster(RasterError),
    Io(std::io::Error),
    Image(String),
}

impl Display for GalleryError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Icon(error) => write!(formatter, "gallery icon: {error}"),
            Self::Svg(error) => write!(formatter, "gallery SVG: {error}"),
            Self::Identity(error) => write!(formatter, "gallery identity: {error}"),
            Self::Encode(error) => write!(formatter, "gallery encoding: {error}"),
            Self::Raster(error) => write!(formatter, "gallery raster: {error}"),
            Self::Io(error) => write!(formatter, "gallery I/O: {error}"),
            Self::Image(error) => formatter.write_str(error),
        }
    }
}

impl Error for GalleryError {}

impl From<IconError> for GalleryError {
    fn from(error: IconError) -> Self {
        Self::Icon(error)
    }
}

impl From<SvgError> for GalleryError {
    fn from(error: SvgError) -> Self {
        Self::Svg(error)
    }
}

impl From<IdentityError> for GalleryError {
    fn from(error: IdentityError) -> Self {
        Self::Identity(error)
    }
}

impl From<EncodeError> for GalleryError {
    fn from(error: EncodeError) -> Self {
        Self::Encode(error)
    }
}

impl From<RasterError> for GalleryError {
    fn from(error: RasterError) -> Self {
        Self::Raster(error)
    }
}

impl From<std::io::Error> for GalleryError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Writes the complete review gallery. Every output stays below the caller-selected target folder.
pub fn write_gallery(output: &Path) -> Result<GalleryReport, GalleryError> {
    std::fs::create_dir_all(output)?;
    let renderer = IconRenderer::default();
    let geometry = MarkGeometry::new()?;
    let wordmark = Wordmark::new()?;

    write_png(&output.join("variants.png"), &variants_sheet(&renderer)?)?;
    for size in IconSize::ALL {
        write_png(
            &output.join(format!("icons-{}-contact.png", size.pixels())),
            &icon_contact_sheet(&renderer, size)?,
        )?;
    }
    for theme in IconTheme::ALL {
        write_png(
            &output.join(format!("icons-{}.png", theme_name(theme))),
            &theme_sheet(&renderer, theme)?,
        )?;
    }
    write_png(&output.join("dpi.png"), &dpi_sheet(&renderer)?)?;
    write_png(
        &output.join("identity-sizes.png"),
        &identity_sizes_sheet(&geometry)?,
    )?;
    write_png(
        &output.join("identity-16.png"),
        &identity_16_sheet(&geometry, &wordmark)?,
    )?;
    write_png(
        &output.join("identity-review.png"),
        &identity_review_sheet(&geometry, &wordmark)?,
    )?;
    write_ico(
        &output.join("nalar.ico"),
        &geometry,
        MarkPalette::brand(BrandTokens::LIGHT),
    )?;
    std::fs::write(output.join("gallery-manifest.md"), MANIFEST)?;

    Ok(GalleryReport {
        files: 13,
        renders: 1_044,
    })
}

fn variants_sheet(renderer: &IconRenderer) -> Result<RasterImage, GalleryError> {
    let mut canvas = canvas(6 * CELL, 30 * CELL, Rgba::WHITE)?;
    for (row, id) in IconId::ALL.into_iter().enumerate() {
        for size in IconSize::ALL {
            for style in IconStyle::ALL {
                let column = size_column(size) * 2 + style_column(style);
                let rendered = renderer
                    .render(IconRequest::new(id, size, IconState::Normal).with_style(style))?;
                let image = Arc::clone(rendered.image());
                blit_centered(
                    &mut canvas,
                    &image,
                    column as u32 * CELL,
                    row as u32 * CELL,
                    CELL,
                )?;
            }
        }
    }
    Ok(canvas)
}

/// Packs every regular/filled variant at one native size without decorative cell padding.
/// Rows follow `IconId::ALL`; columns are regular then filled.
fn icon_contact_sheet(
    renderer: &IconRenderer,
    size: IconSize,
) -> Result<RasterImage, GalleryError> {
    let pixels = size.pixels();
    let mut canvas = canvas(pixels * 2, pixels * IconId::ALL.len() as u32, Rgba::WHITE)?;
    for (row, id) in IconId::ALL.into_iter().enumerate() {
        for style in IconStyle::ALL {
            let rendered =
                renderer.render(IconRequest::new(id, size, IconState::Normal).with_style(style))?;
            canvas.blit_over_opaque(
                rendered.image(),
                style_column(style) as i32 * pixels as i32,
                row as i32 * pixels as i32,
            )?;
        }
    }
    Ok(canvas)
}

fn theme_sheet(renderer: &IconRenderer, theme: IconTheme) -> Result<RasterImage, GalleryError> {
    let background = theme_background(theme);
    let mut canvas = canvas(30 * CELL, 5 * CELL, background)?;
    for (row, state) in IconState::ALL.into_iter().enumerate() {
        for (column, id) in IconId::ALL.into_iter().enumerate() {
            let rendered = renderer.render(
                IconRequest::new(id, IconSize::Navigation, state)
                    .with_theme(theme)
                    .with_contrast(sample_contrast()),
            )?;
            let image = Arc::clone(rendered.image());
            blit_centered(
                &mut canvas,
                &image,
                column as u32 * CELL,
                row as u32 * CELL,
                CELL,
            )?;
        }
    }
    Ok(canvas)
}

fn dpi_sheet(renderer: &IconRenderer) -> Result<RasterImage, GalleryError> {
    let mut canvas = canvas(5 * DPI_CELL, 30 * DPI_CELL, Rgba::WHITE)?;
    let mut row = 0_usize;
    for item in main_navigation() {
        for size in IconSize::ALL {
            for style in IconStyle::ALL {
                for (column, percent) in DPI.into_iter().enumerate() {
                    let rendered = renderer.render(
                        IconRequest::new(item.icon(), size, IconState::Normal)
                            .with_style(style)
                            .with_dpi(DpiScale::new(percent).unwrap()),
                    )?;
                    let image = Arc::clone(rendered.image());
                    blit_centered(
                        &mut canvas,
                        &image,
                        column as u32 * DPI_CELL,
                        row as u32 * DPI_CELL,
                        DPI_CELL,
                    )?;
                }
                row += 1;
            }
        }
    }
    debug_assert_eq!(row, 30);
    Ok(canvas)
}

fn identity_sizes_sheet(geometry: &MarkGeometry) -> Result<RasterImage, GalleryError> {
    const IDENTITY_CELL: u32 = 264;
    let rows = identity_rows();
    let mut canvas = canvas(
        ICO_SIZES.len() as u32 * IDENTITY_CELL,
        rows.len() as u32 * IDENTITY_CELL,
        Rgba::WHITE,
    )?;
    for (row, (palette, background, _)) in rows.into_iter().enumerate() {
        for (column, size) in ICO_SIZES.into_iter().enumerate() {
            let mut tile = RasterImage::solid(IDENTITY_CELL, IDENTITY_CELL, background)
                .ok_or_else(|| GalleryError::Image("invalid identity tile".into()))?;
            let image = geometry.render(size, palette)?;
            blit_centered(&mut tile, &image, 0, 0, IDENTITY_CELL)?;
            canvas.blit_over_opaque(
                &tile,
                column as i32 * IDENTITY_CELL as i32,
                row as i32 * IDENTITY_CELL as i32,
            )?;
        }
    }
    Ok(canvas)
}

fn identity_16_sheet(
    geometry: &MarkGeometry,
    wordmark: &Wordmark,
) -> Result<RasterImage, GalleryError> {
    let rows = identity_rows();
    let mut canvas = canvas(640, rows.len() as u32 * 140, Rgba::WHITE)?;
    for (row, (palette, background, wordmark_tint)) in rows.into_iter().enumerate() {
        let mut tile = RasterImage::solid(640, 140, background)
            .ok_or_else(|| GalleryError::Image("invalid 16px tile".into()))?;
        let mark = geometry.render(16, palette)?;
        tile.blit_over_opaque(&mark, 8, 62)?;
        let zoomed_mark = mark
            .nearest_neighbor(8)
            .ok_or_else(|| GalleryError::Image("invalid mark zoom".into()))?;
        tile.blit_over_opaque(&zoomed_mark, 40, 6)?;
        let word = wordmark.render(16, wordmark_tint)?;
        tile.blit_over_opaque(&word, 192, 118)?;
        let zoomed_word = word
            .nearest_neighbor(2)
            .ok_or_else(|| GalleryError::Image("invalid wordmark zoom".into()))?;
        tile.blit_over_opaque(&zoomed_word, 192, 6)?;
        canvas.blit_over_opaque(&tile, 0, row as i32 * 140)?;
    }
    Ok(canvas)
}

/// Compact native-pixel review: each row contains 64 px and 16 px marks plus 32 px-high and
/// 16 px-high wordmarks for one palette. Rows follow `identity_rows()`.
fn identity_review_sheet(
    geometry: &MarkGeometry,
    wordmark: &Wordmark,
) -> Result<RasterImage, GalleryError> {
    const WIDTH: u32 = 224;
    const ROW_HEIGHT: u32 = 96;
    let rows = identity_rows();
    let mut canvas = canvas(WIDTH, rows.len() as u32 * ROW_HEIGHT, Rgba::WHITE)?;
    for (row, (palette, background, wordmark_tint)) in rows.into_iter().enumerate() {
        let mut tile = RasterImage::solid(WIDTH, ROW_HEIGHT, background)
            .ok_or_else(|| GalleryError::Image("invalid identity review tile".into()))?;
        tile.blit_over_opaque(&geometry.render(64, palette)?, 8, 16)?;
        tile.blit_over_opaque(&geometry.render(16, palette)?, 80, 40)?;
        tile.blit_over_opaque(&wordmark.render(32, wordmark_tint)?, 112, 8)?;
        tile.blit_over_opaque(&wordmark.render(16, wordmark_tint)?, 112, 64)?;
        canvas.blit_over_opaque(&tile, 0, row as i32 * ROW_HEIGHT as i32)?;
    }
    Ok(canvas)
}

fn identity_rows() -> [(MarkPalette, Rgba, Rgba); 5] {
    [
        (
            MarkPalette::brand(BrandTokens::LIGHT),
            Rgba::opaque(0xf3, 0xf6, 0xf8),
            Rgba::opaque(0x17, 0x24, 0x2e),
        ),
        (
            MarkPalette::brand(BrandTokens::DARK),
            Rgba::opaque(0x10, 0x16, 0x1c),
            Rgba::opaque(0xf3, 0xf7, 0xfa),
        ),
        (
            MarkPalette::monochrome(Rgba::BLACK),
            Rgba::opaque(0xf3, 0xf6, 0xf8),
            Rgba::BLACK,
        ),
        (
            MarkPalette::monochrome(Rgba::WHITE),
            Rgba::opaque(0x10, 0x16, 0x1c),
            Rgba::WHITE,
        ),
        (
            MarkPalette::high_contrast(Rgba::BLACK, Rgba::WHITE, Rgba::opaque(255, 255, 0)),
            Rgba::BLACK,
            Rgba::WHITE,
        ),
    ]
}

fn sample_contrast() -> ContrastColors {
    ContrastColors {
        canvas_text: Rgba::WHITE,
        highlight: Rgba::opaque(255, 255, 0),
        disabled: Rgba::opaque(120, 120, 120),
    }
}

fn theme_background(theme: IconTheme) -> Rgba {
    match theme {
        IconTheme::Light => Rgba::opaque(0xf3, 0xf6, 0xf8),
        IconTheme::Dark => Rgba::opaque(0x10, 0x16, 0x1c),
        IconTheme::HighContrast => Rgba::BLACK,
    }
}

const fn theme_name(theme: IconTheme) -> &'static str {
    match theme {
        IconTheme::Light => "light",
        IconTheme::Dark => "dark",
        IconTheme::HighContrast => "high-contrast",
    }
}

const fn size_column(size: IconSize) -> usize {
    match size {
        IconSize::Dense => 0,
        IconSize::Button => 1,
        IconSize::Navigation => 2,
    }
}

const fn style_column(style: IconStyle) -> usize {
    match style {
        IconStyle::Regular => 0,
        IconStyle::Filled => 1,
    }
}

fn canvas(width: u32, height: u32, colour: Rgba) -> Result<RasterImage, GalleryError> {
    RasterImage::solid(width, height, colour)
        .ok_or_else(|| GalleryError::Image(format!("invalid canvas {width}x{height}")))
}

fn blit_centered(
    canvas: &mut RasterImage,
    image: &RasterImage,
    x: u32,
    y: u32,
    cell: u32,
) -> Result<(), GalleryError> {
    let offset_x = x + (cell - image.width()) / 2;
    let offset_y = y + (cell - image.height()) / 2;
    canvas.blit_over_opaque(image, offset_x as i32, offset_y as i32)?;
    Ok(())
}

fn write_png(path: &Path, image: &RasterImage) -> Result<(), GalleryError> {
    std::fs::write(path, encode_png(image)?)?;
    Ok(())
}

const MANIFEST: &str = r#"# A-044 headless gallery

Schema: `nalar-a044-gallery-v2`; thirteen files and 1,044 renders.

| Artifact | Contents |
| --- | --- |
| `variants.png` | 30 rows (`IconId::ALL`), columns 16/20/24 × regular/filled, 28 px cells |
| `icons-16-contact.png`, `icons-20-contact.png`, `icons-24-contact.png` | Compact native-pixel review of all 30 IDs × regular/filled at each size; rows follow `IconId::ALL` |
| `icons-light.png`, `icons-dark.png`, `icons-high-contrast.png` | Five state rows × 30 icons, 24 px |
| `dpi.png` | Five navigation icons × three sizes × two styles; 100/125/150/200/300%, 80 px cells |
| `identity-sizes.png` | Five palettes × ICO sizes 16/20/24/32/40/48/64/128/256, 264 px cells |
| `identity-16.png` | Per row: native 16 px mark at (8,62), 8× mark zoom at (40,6), native 16 px-high wordmark at (192,118), 2× wordmark zoom at (192,6) |
| `identity-review.png` | Five compact rows with native 64/16 px marks and 32/16 px-high wordmarks |
| `nalar.ico` | Brand-light ICO with all nine sizes |
| `gallery-manifest.md` | This inventory and limitations |

## Limitations

- High-contrast colours are explicit sample inputs, not a captured Windows theme.
- Nearest-neighbor zoom adds no detail and is not hardware DPI evidence.
- Nonempty rendering and these artifacts do not prove accessibility, performance,
  or final 16 px legibility. Human visual inspection remains required.
"#;

#[cfg(test)]
fn ascii_preview(image: &RasterImage) -> String {
    // Diagnostic only: this is a text rendering of actual RGBA pixels, not a substitute
    // for opening the PNG artifact or a claim about final visual legibility.
    const SHADES: [u8; 9] = *b"@#*+=-:. ";
    let flattened = image.composite_over(Rgba::WHITE).unwrap();
    let mut output = String::new();
    for y in 0..flattened.height() {
        for x in 0..flattened.width() {
            let pixel = flattened.pixel(x, y).unwrap();
            let luminance = (u32::from(pixel.r) * 77
                + u32::from(pixel.g) * 150
                + u32::from(pixel.b) * 29
                + 128)
                >> 8;
            let index = luminance as usize * (SHADES.len() - 1) / 255;
            output.push(char::from(SHADES[index]));
        }
        output.push('\n');
    }
    output
}

#[cfg(test)]
fn print_png_hex(label: &str, image: &RasterImage) {
    use nalar_graphics::encode::crc32;
    use std::fmt::Write as _;

    const MAX_HEX_CHARS: usize = 24_000;
    const HEX_CHUNK_CHARS: usize = 3_000;
    let bytes = nalar_graphics::encode::encode_png(image).unwrap();
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in &bytes {
        write!(&mut hex, "{byte:02x}").unwrap();
    }
    assert!(
        hex.len() <= MAX_HEX_CHARS,
        "{label} needs {} hex characters; split the review sheet",
        hex.len()
    );
    for (index, chunk) in hex.as_bytes().chunks(HEX_CHUNK_CHARS).enumerate() {
        println!(
            "A044PNG {label} {index:03} {}",
            std::str::from_utf8(chunk).unwrap()
        );
    }
    println!("A044PNG {label} END {} {:08x}", bytes.len(), crc32(&bytes));
}

#[cfg(test)]
mod tests {
    use super::{
        ascii_preview, dpi_sheet, icon_contact_sheet, identity_16_sheet, identity_review_sheet,
        identity_sizes_sheet, print_png_hex, theme_sheet, variants_sheet,
    };
    use crate::{IconId, IconRenderer, IconRequest, IconSize, IconState, IconTheme};
    use nalar_graphics::Rgba;
    use nalar_identity::{BrandTokens, MarkGeometry, MarkPalette, Wordmark};

    #[test]
    fn sheets_have_stable_dimensions_and_deterministic_pixels() {
        let renderer = IconRenderer::default();
        let variants = variants_sheet(&renderer).unwrap();
        assert_eq!((variants.width(), variants.height()), (168, 840));
        assert_eq!(variants, variants_sheet(&renderer).unwrap());
        let dark = theme_sheet(&renderer, IconTheme::Dark).unwrap();
        assert_eq!((dark.width(), dark.height()), (840, 140));
        for size in IconSize::ALL {
            let contact = icon_contact_sheet(&renderer, size).unwrap();
            let pixels = size.pixels();
            assert_eq!(
                (contact.width(), contact.height()),
                (pixels * 2, pixels * 30)
            );
            assert_eq!(contact, icon_contact_sheet(&renderer, size).unwrap());
        }
    }

    #[test]
    fn native_and_zoomed_identity_sheet_is_deterministic() {
        let geometry = MarkGeometry::new().unwrap();
        let wordmark = Wordmark::new().unwrap();
        let first = identity_16_sheet(&geometry, &wordmark).unwrap();
        let second = identity_16_sheet(&geometry, &wordmark).unwrap();
        assert_eq!((first.width(), first.height()), (640, 700));
        assert_eq!(first, second);
        let review = identity_review_sheet(&geometry, &wordmark).unwrap();
        assert_eq!((review.width(), review.height()), (224, 480));
        assert_eq!(review, identity_review_sheet(&geometry, &wordmark).unwrap());
    }

    #[test]
    fn ascii_preview_exposes_native_identity_pixels() {
        let geometry = MarkGeometry::new().unwrap();
        let brand = geometry
            .render(16, MarkPalette::brand(BrandTokens::LIGHT))
            .unwrap();
        let monochrome = geometry
            .render(16, MarkPalette::monochrome(Rgba::BLACK))
            .unwrap();
        let wordmark = Wordmark::new().unwrap().render(16, Rgba::BLACK).unwrap();
        let renderer = IconRenderer::default();
        let add = renderer
            .render(IconRequest::new(
                IconId::Add,
                IconSize::Dense,
                IconState::Normal,
            ))
            .unwrap();
        let brand_ascii = ascii_preview(&brand);
        let monochrome_ascii = ascii_preview(&monochrome);
        let wordmark_ascii = ascii_preview(&wordmark);
        let add_ascii = ascii_preview(add.image());
        println!(
            "A-044 ASCII diagnostic; actual Rust pixels, not final visual acceptance\nBRAND 16px\n{brand_ascii}MONOCHROME 16px\n{monochrome_ascii}WORDMARK 16px high\n{wordmark_ascii}ADD 16px\n{add_ascii}"
        );
        for preview in [&brand_ascii, &monochrome_ascii, &wordmark_ascii, &add_ascii] {
            assert_eq!(preview.lines().count(), 16);
            assert!(
                preview
                    .chars()
                    .any(|character| "@#*+=-:.".contains(character))
            );
        }
        assert_ne!(brand_ascii, monochrome_ascii);
    }

    #[test]
    fn png_hex_diagnostic() {
        let geometry = MarkGeometry::new().unwrap();
        let brand = geometry
            .render(16, MarkPalette::brand(BrandTokens::LIGHT))
            .unwrap();
        let wordmark = Wordmark::new().unwrap().render(16, Rgba::BLACK).unwrap();
        assert!(brand.is_nonempty());
        assert!(wordmark.is_nonempty());
        print_png_hex("brand16", &brand);
        print_png_hex("wordmark16", &wordmark);
    }

    #[test]
    fn png_hex_sizes() {
        let renderer = IconRenderer::default();
        let geometry = MarkGeometry::new().unwrap();
        let wordmark = Wordmark::new().unwrap();
        let mut sheets = vec![
            ("variants".to_string(), variants_sheet(&renderer).unwrap()),
            (
                "identity-sizes".to_string(),
                identity_sizes_sheet(&geometry).unwrap(),
            ),
            (
                "identity-16".to_string(),
                identity_16_sheet(&geometry, &wordmark).unwrap(),
            ),
            (
                "identity-review".to_string(),
                identity_review_sheet(&geometry, &wordmark).unwrap(),
            ),
            ("dpi".to_string(), dpi_sheet(&renderer).unwrap()),
        ];
        for size in IconSize::ALL {
            sheets.push((
                format!("icons-{}", size.pixels()),
                icon_contact_sheet(&renderer, size).unwrap(),
            ));
        }
        for theme in IconTheme::ALL {
            sheets.push((
                format!("theme-{theme:?}"),
                theme_sheet(&renderer, theme).unwrap(),
            ));
        }
        for (label, image) in sheets {
            let bytes = nalar_graphics::encode::encode_png(&image).unwrap();
            println!("A044SIZE {label} {}", bytes.len());
        }
        let ico = nalar_identity::generate_ico(&geometry, MarkPalette::brand(BrandTokens::LIGHT))
            .unwrap();
        println!("A044SIZE nalar-ico {}", ico.len());
    }

    fn diagnostic_bytes(label: &str) -> Vec<u8> {
        let renderer = IconRenderer::default();
        let geometry = MarkGeometry::new().unwrap();
        let wordmark = Wordmark::new().unwrap();
        match label {
            "variants" => {
                nalar_graphics::encode::encode_png(&variants_sheet(&renderer).unwrap()).unwrap()
            }
            "identity-sizes" => {
                nalar_graphics::encode::encode_png(&identity_sizes_sheet(&geometry).unwrap())
                    .unwrap()
            }
            "identity-16" => nalar_graphics::encode::encode_png(
                &identity_16_sheet(&geometry, &wordmark).unwrap(),
            )
            .unwrap(),
            "identity-review" => nalar_graphics::encode::encode_png(
                &identity_review_sheet(&geometry, &wordmark).unwrap(),
            )
            .unwrap(),
            "dpi" => nalar_graphics::encode::encode_png(&dpi_sheet(&renderer).unwrap()).unwrap(),
            "theme-Light" => nalar_graphics::encode::encode_png(
                &theme_sheet(&renderer, IconTheme::Light).unwrap(),
            )
            .unwrap(),
            "theme-Dark" => nalar_graphics::encode::encode_png(
                &theme_sheet(&renderer, IconTheme::Dark).unwrap(),
            )
            .unwrap(),
            "theme-HighContrast" => nalar_graphics::encode::encode_png(
                &theme_sheet(&renderer, IconTheme::HighContrast).unwrap(),
            )
            .unwrap(),
            "nalar-ico" => {
                nalar_identity::generate_ico(&geometry, MarkPalette::brand(BrandTokens::LIGHT))
                    .unwrap()
            }
            _ => panic!("unknown diagnostic artifact {label}"),
        }
    }

    fn print_diagnostic_chunk(label: &str, bytes: &[u8], index: usize) {
        use nalar_graphics::encode::crc32;
        use std::fmt::Write as _;

        const CHUNK_BYTES: usize = 12_000;
        const HEX_CHUNK_CHARS: usize = 3_000;
        let chunk_count = (bytes.len() + CHUNK_BYTES - 1) / CHUNK_BYTES;
        assert!(index < chunk_count, "diagnostic chunk out of range");
        let start = index * CHUNK_BYTES;
        let end = (start + CHUNK_BYTES).min(bytes.len());
        let chunk = &bytes[start..end];
        let mut hex = String::with_capacity(chunk.len() * 2);
        for byte in chunk {
            write!(&mut hex, "{byte:02x}").unwrap();
        }
        for (line_index, part) in hex.as_bytes().chunks(HEX_CHUNK_CHARS).enumerate() {
            println!(
                "A044CHUNK {label} {index:03} {chunk_count:03} {start} {line_index:03} {}",
                std::str::from_utf8(part).unwrap()
            );
        }
        println!(
            "A044CHUNK {label} END {} {:08x} {index:03} {chunk_count:03} {start} {} {:08x}",
            bytes.len(),
            crc32(bytes),
            chunk.len(),
            crc32(chunk),
        );
    }

    macro_rules! diagnostic_chunk_test {
        ($name:ident, $label:literal, $index:expr) => {
            #[test]
            fn $name() {
                let bytes = diagnostic_bytes($label);
                print_diagnostic_chunk($label, &bytes, $index);
            }
        };
    }

    diagnostic_chunk_test!(png_hex_variants_0, "variants", 0);
    diagnostic_chunk_test!(png_hex_variants_1, "variants", 1);
    diagnostic_chunk_test!(png_hex_identity_sizes_0, "identity-sizes", 0);
    diagnostic_chunk_test!(png_hex_identity_sizes_1, "identity-sizes", 1);
    diagnostic_chunk_test!(png_hex_identity_sizes_2, "identity-sizes", 2);
    diagnostic_chunk_test!(png_hex_identity_sizes_3, "identity-sizes", 3);
    diagnostic_chunk_test!(png_hex_identity_sizes_4, "identity-sizes", 4);
    diagnostic_chunk_test!(png_hex_identity_sizes_5, "identity-sizes", 5);
    diagnostic_chunk_test!(png_hex_identity_sizes_6, "identity-sizes", 6);
    diagnostic_chunk_test!(png_hex_identity_16_0, "identity-16", 0);
    diagnostic_chunk_test!(png_hex_identity_16_1, "identity-16", 1);
    diagnostic_chunk_test!(png_hex_identity_review_0, "identity-review", 0);
    diagnostic_chunk_test!(png_hex_identity_review_1, "identity-review", 1);
    diagnostic_chunk_test!(png_hex_dpi_0, "dpi", 0);
    diagnostic_chunk_test!(png_hex_dpi_1, "dpi", 1);
    diagnostic_chunk_test!(png_hex_dpi_2, "dpi", 2);
    diagnostic_chunk_test!(png_hex_dpi_3, "dpi", 3);
    diagnostic_chunk_test!(png_hex_dpi_4, "dpi", 4);
    diagnostic_chunk_test!(png_hex_theme_light_0, "theme-Light", 0);
    diagnostic_chunk_test!(png_hex_theme_light_1, "theme-Light", 1);
    diagnostic_chunk_test!(png_hex_theme_dark_0, "theme-Dark", 0);
    diagnostic_chunk_test!(png_hex_theme_dark_1, "theme-Dark", 1);
    diagnostic_chunk_test!(png_hex_theme_high_contrast_0, "theme-HighContrast", 0);
    diagnostic_chunk_test!(png_hex_theme_high_contrast_1, "theme-HighContrast", 1);
    diagnostic_chunk_test!(png_hex_nalar_ico_0, "nalar-ico", 0);
    diagnostic_chunk_test!(png_hex_nalar_ico_1, "nalar-ico", 1);

    fn print_icon_contact_hex(size: IconSize) {
        let renderer = IconRenderer::default();
        let sheet = icon_contact_sheet(&renderer, size).unwrap();
        print_png_hex(&format!("icons-{}", size.pixels()), &sheet);
    }

    #[test]
    fn png_hex_icon_contact_16() {
        print_icon_contact_hex(IconSize::Dense);
    }

    #[test]
    fn png_hex_icon_contact_20() {
        print_icon_contact_hex(IconSize::Button);
    }

    #[test]
    fn png_hex_icon_contact_24() {
        print_icon_contact_hex(IconSize::Navigation);
    }
}
