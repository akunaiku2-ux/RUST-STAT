//! Deterministic headless PNG/ICO artifact generation for human visual review.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;
use std::sync::Arc;

use nalar_graphics::encode::{EncodeError, encode_png};
use nalar_graphics::raster::RasterError;
use nalar_graphics::{DpiScale, RasterImage, Rgba, SvgError};
use nalar_identity::{
    BrandTokens, ICO_SIZES, IdentityError, MarkGeometry, MarkPalette, Wordmark, generate_ico,
};

use crate::usage::main_navigation;
use crate::{
    ContrastColors, IconError, IconId, IconRenderer, IconRequest, IconSize, IconState, IconStyle,
    IconTheme,
};

const CELL: u32 = 28;
const DPI_CELL: u32 = 80;
const DPI: [u16; 5] = [100, 125, 150, 200, 300];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GalleryReport {
    pub files: usize,
    /// Successful render requests, including cache hits; pixel-only zoom copies are excluded.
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
    let mut report = GalleryReport::default();

    let image = variants_sheet(&renderer, &mut report.renders)?;
    write_counted_png(&output.join("variants.png"), &image, &mut report)?;
    for size in IconSize::ALL {
        let image = icon_contact_sheet(&renderer, size, &mut report.renders)?;
        write_counted_png(
            &output.join(format!("icons-{}-contact.png", size.pixels())),
            &image,
            &mut report,
        )?;
    }
    for theme in IconTheme::ALL {
        let image = theme_sheet(&renderer, theme, &mut report.renders)?;
        write_counted_png(
            &output.join(format!("icons-{}.png", theme_name(theme))),
            &image,
            &mut report,
        )?;
    }
    let image = dpi_sheet(&renderer, &mut report.renders)?;
    write_counted_png(&output.join("dpi.png"), &image, &mut report)?;
    let image = identity_sizes_sheet(&geometry, &mut report.renders)?;
    write_counted_png(&output.join("identity-sizes.png"), &image, &mut report)?;
    let image = identity_16_sheet(&geometry, &wordmark, &mut report.renders)?;
    write_counted_png(&output.join("identity-16.png"), &image, &mut report)?;
    let image = identity_review_sheet(&geometry, &wordmark, &mut report.renders)?;
    write_counted_png(&output.join("identity-review.png"), &image, &mut report)?;

    let ico = generate_ico(&geometry, MarkPalette::brand(BrandTokens::LIGHT))?;
    std::fs::write(output.join("nalar.ico"), ico)?;
    report.renders += ICO_SIZES.len();
    report.files += 1;
    let manifest = MANIFEST
        .replace("{files}", &(report.files + 1).to_string())
        .replace("{renders}", &report.renders.to_string());
    std::fs::write(output.join("gallery-manifest.md"), manifest)?;
    report.files += 1;

    Ok(report)
}

fn variants_sheet(
    renderer: &IconRenderer,
    renders: &mut usize,
) -> Result<RasterImage, GalleryError> {
    let mut canvas = canvas(6 * CELL, 30 * CELL, Rgba::WHITE)?;
    for (row, id) in IconId::ALL.into_iter().enumerate() {
        for size in IconSize::ALL {
            for style in IconStyle::ALL {
                let column = size_column(size) * 2 + style_column(style);
                let rendered = renderer
                    .render(IconRequest::new(id, size, IconState::Normal).with_style(style))?;
                *renders += 1;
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
    renders: &mut usize,
) -> Result<RasterImage, GalleryError> {
    let pixels = size.pixels();
    let mut canvas = canvas(pixels * 2, pixels * IconId::ALL.len() as u32, Rgba::WHITE)?;
    for (row, id) in IconId::ALL.into_iter().enumerate() {
        for style in IconStyle::ALL {
            let rendered =
                renderer.render(IconRequest::new(id, size, IconState::Normal).with_style(style))?;
            *renders += 1;
            canvas.blit_over_opaque(
                rendered.image(),
                style_column(style) as i32 * pixels as i32,
                row as i32 * pixels as i32,
            )?;
        }
    }
    Ok(canvas)
}

fn theme_sheet(
    renderer: &IconRenderer,
    theme: IconTheme,
    renders: &mut usize,
) -> Result<RasterImage, GalleryError> {
    let background = theme_background(theme);
    let mut canvas = canvas(30 * CELL, 5 * CELL, background)?;
    for (row, state) in IconState::ALL.into_iter().enumerate() {
        for (column, id) in IconId::ALL.into_iter().enumerate() {
            let rendered = renderer.render(
                IconRequest::new(id, IconSize::Navigation, state)
                    .with_theme(theme)
                    .with_contrast(sample_contrast()),
            )?;
            *renders += 1;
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

fn dpi_sheet(renderer: &IconRenderer, renders: &mut usize) -> Result<RasterImage, GalleryError> {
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
                    *renders += 1;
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

fn identity_sizes_sheet(
    geometry: &MarkGeometry,
    renders: &mut usize,
) -> Result<RasterImage, GalleryError> {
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
            *renders += 1;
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
    renders: &mut usize,
) -> Result<RasterImage, GalleryError> {
    let rows = identity_rows();
    let mut canvas = canvas(640, rows.len() as u32 * 140, Rgba::WHITE)?;
    for (row, (palette, background, wordmark_tint)) in rows.into_iter().enumerate() {
        let mut tile = RasterImage::solid(640, 140, background)
            .ok_or_else(|| GalleryError::Image("invalid 16px tile".into()))?;
        let mark = geometry.render(16, palette)?;
        *renders += 1;
        tile.blit_over_opaque(&mark, 8, 62)?;
        let zoomed_mark = mark
            .nearest_neighbor(8)
            .ok_or_else(|| GalleryError::Image("invalid mark zoom".into()))?;
        tile.blit_over_opaque(&zoomed_mark, 40, 6)?;
        let word = wordmark.render(16, wordmark_tint)?;
        *renders += 1;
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
    renders: &mut usize,
) -> Result<RasterImage, GalleryError> {
    const WIDTH: u32 = 224;
    const ROW_HEIGHT: u32 = 96;
    let rows = identity_rows();
    let mut canvas = canvas(WIDTH, rows.len() as u32 * ROW_HEIGHT, Rgba::WHITE)?;
    for (row, (palette, background, wordmark_tint)) in rows.into_iter().enumerate() {
        let mut tile = RasterImage::solid(WIDTH, ROW_HEIGHT, background)
            .ok_or_else(|| GalleryError::Image("invalid identity review tile".into()))?;
        let mark_64 = geometry.render(64, palette)?;
        *renders += 1;
        tile.blit_over_opaque(&mark_64, 8, 16)?;
        let mark_16 = geometry.render(16, palette)?;
        *renders += 1;
        tile.blit_over_opaque(&mark_16, 80, 40)?;
        let word_32 = wordmark.render(32, wordmark_tint)?;
        *renders += 1;
        tile.blit_over_opaque(&word_32, 112, 8)?;
        let word_16 = wordmark.render(16, wordmark_tint)?;
        *renders += 1;
        tile.blit_over_opaque(&word_16, 112, 64)?;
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

fn write_counted_png(
    path: &Path,
    image: &RasterImage,
    report: &mut GalleryReport,
) -> Result<(), GalleryError> {
    write_png(path, image)?;
    report.files += 1;
    Ok(())
}

const MANIFEST: &str = r#"# A-044 headless gallery

Schema: `nalar-a044-gallery-v2`; {files} files and {renders} render requests.
Render requests include cache hits; nearest-neighbor zoom copies are not additional requests.

| Artifact | Contents |
| --- | --- |
| `variants.png` | 30 rows (`IconId::ALL`), columns 16/20/24 × regular/filled, 28 px cells |
| `icons-16-contact.png`, `icons-20-contact.png`, `icons-24-contact.png` | Compact native-pixel review of all 30 IDs × regular/filled at each size; rows follow `IconId::ALL` |
| `icons-light.png`, `icons-dark.png`, `icons-high-contrast.png` | Five state rows × 30 icons, 24 px |
| `dpi.png` | Five navigation icons × three sizes × two styles; 100/125/150/200/300%, 80 px cells |
| `identity-sizes.png` | Five palettes × ICO sizes 16/20/24/32/40/48/64/128/256, 264 px cells; 16 px uses the dedicated hinted mark |
| `identity-16.png` | Per row: native 16 px hinted mark at (8,62), 8× mark zoom at (40,6), native 16 px-high wordmark at (192,118), 2× wordmark zoom at (192,6) |
| `identity-review.png` | Five compact rows with native 64/16 px marks and 32/16 px-high wordmarks |
| `nalar.ico` | Brand-light ICO with all nine sizes |
| `gallery-manifest.md` | This inventory and limitations |

## Limitations

- High-contrast colours are explicit sample inputs, not a captured Windows theme.
- Nearest-neighbor zoom adds no detail and is not hardware DPI evidence.
- The 16 px identity uses explicit pixel-grid vector geometry, solid two-pixel data points, and a
  minimum-alpha confidence band; larger sizes retain the detailed 64-unit artwork. This is an
  optical correction, not proof of visual acceptance.
- Nonempty rendering and these artifacts do not prove accessibility, performance, realized contrast,
  or hardware DPI behaviour. Human visual inspection remains required for every baseline change;
  agent inspection is evidence only. At native 16 px, review the major N/Nalar shapes, all four
  solid regression points, and the confidence band in the actual artifact; zoomed sheets add no new
  detail.
"#;

#[cfg(test)]
mod tests {
    use super::{
        dpi_sheet, icon_contact_sheet, identity_16_sheet, identity_review_sheet,
        identity_sizes_sheet, theme_sheet, variants_sheet,
    };
    use crate::{IconRenderer, IconSize, IconTheme};
    use nalar_identity::{MarkGeometry, Wordmark};

    #[test]
    fn sheets_have_stable_dimensions_deterministic_pixels_and_render_counts() {
        let renderer = IconRenderer::default();
        let mut variant_renders = 0;
        let variants = variants_sheet(&renderer, &mut variant_renders).unwrap();
        assert_eq!((variants.width(), variants.height()), (168, 840));
        assert_eq!(variant_renders, 180);
        let mut second_variant_renders = 0;
        assert_eq!(
            variants,
            variants_sheet(&renderer, &mut second_variant_renders).unwrap()
        );
        assert_eq!(second_variant_renders, 180);

        let mut theme_renders = 0;
        let dark = theme_sheet(&renderer, IconTheme::Dark, &mut theme_renders).unwrap();
        assert_eq!((dark.width(), dark.height()), (840, 140));
        assert_eq!(theme_renders, 150);
        for size in IconSize::ALL {
            let mut contact_renders = 0;
            let contact = icon_contact_sheet(&renderer, size, &mut contact_renders).unwrap();
            let pixels = size.pixels();
            assert_eq!(
                (contact.width(), contact.height()),
                (pixels * 2, pixels * 30)
            );
            assert_eq!(contact_renders, 60);
            let mut second_contact_renders = 0;
            assert_eq!(
                contact,
                icon_contact_sheet(&renderer, size, &mut second_contact_renders).unwrap()
            );
            assert_eq!(second_contact_renders, 60);
        }
    }

    #[test]
    fn native_and_zoomed_identity_sheet_is_deterministic() {
        let geometry = MarkGeometry::new().unwrap();
        let wordmark = Wordmark::new().unwrap();
        let mut first_renders = 0;
        let first = identity_16_sheet(&geometry, &wordmark, &mut first_renders).unwrap();
        assert_eq!((first.width(), first.height()), (640, 700));
        assert_eq!(first_renders, 10);
        let mut second_renders = 0;
        let second = identity_16_sheet(&geometry, &wordmark, &mut second_renders).unwrap();
        assert_eq!(first, second);
        assert_eq!(second_renders, 10);

        let mut review_renders = 0;
        let review = identity_review_sheet(&geometry, &wordmark, &mut review_renders).unwrap();
        assert_eq!((review.width(), review.height()), (224, 480));
        assert_eq!(review_renders, 20);
        let mut second_review_renders = 0;
        assert_eq!(
            review,
            identity_review_sheet(&geometry, &wordmark, &mut second_review_renders).unwrap()
        );
        assert_eq!(second_review_renders, 20);
    }

    #[test]
    fn dpi_and_identity_sizes_have_complete_render_counts() {
        let renderer = IconRenderer::default();
        let mut dpi_renders = 0;
        let dpi = dpi_sheet(&renderer, &mut dpi_renders).unwrap();
        assert_eq!((dpi.width(), dpi.height()), (400, 2400));
        assert_eq!(dpi_renders, 150);

        let geometry = MarkGeometry::new().unwrap();
        let mut identity_renders = 0;
        let identity = identity_sizes_sheet(&geometry, &mut identity_renders).unwrap();
        assert_eq!((identity.width(), identity.height()), (2376, 1320));
        assert_eq!(identity_renders, 45);
    }
}
