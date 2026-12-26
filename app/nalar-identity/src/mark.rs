use nalar_graphics::{RasterImage, Rgba, SvgError, VectorGraphic, render_vector_layers};

const LOGICAL_SIZE: u32 = 64;
const SMALL_LOGICAL_SIZE: u32 = 16;
const SMALL_BAND_MIN_ALPHA: u8 = 72;

type PixelRect = (u32, u32, u32, u32);

/// Semantic source colours for the original Nalar application mark.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BrandTokens {
    pub accent_fill: Rgba,
    pub on_accent: Rgba,
    pub regression: Rgba,
}

impl BrandTokens {
    pub const LIGHT: Self = Self::new(
        Rgba::opaque(0x07, 0x5e, 0x9c),
        Rgba::WHITE,
        Rgba::opaque(0x7c, 0xc4, 0xff),
    );
    pub const DARK: Self = Self::new(
        Rgba::opaque(0x0b, 0x5c, 0x8c),
        Rgba::WHITE,
        Rgba::opaque(0x7c, 0xc4, 0xff),
    );

    pub const fn new(accent_fill: Rgba, on_accent: Rgba, regression: Rgba) -> Self {
        Self {
            accent_fill,
            on_accent,
            regression,
        }
    }
}

/// Colour inputs for every layer; high-contrast system colours are supplied by the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MarkPalette {
    pub background: Rgba,
    pub stem: Rgba,
    pub diagonal: Rgba,
    pub regression: Rgba,
    pub confidence_band: Rgba,
    pub point_outer: Rgba,
    pub point_inner: Option<Rgba>,
}

impl MarkPalette {
    pub const fn brand(tokens: BrandTokens) -> Self {
        Self {
            background: tokens.accent_fill,
            stem: tokens.on_accent,
            diagonal: tokens.on_accent,
            regression: tokens.regression,
            confidence_band: tokens.regression.with_alpha(38),
            point_outer: tokens.on_accent,
            point_inner: Some(tokens.regression),
        }
    }

    /// One-hue artwork on transparency; alpha separates the regression and data points.
    pub const fn monochrome(foreground: Rgba) -> Self {
        Self {
            background: Rgba::TRANSPARENT,
            stem: foreground,
            diagonal: foreground.with_alpha(70),
            regression: foreground.with_alpha(140),
            confidence_band: foreground.with_alpha(25),
            point_outer: foreground,
            point_inner: None,
        }
    }

    /// Maps host-provided contrast colours without inventing a fixed Windows theme palette.
    pub const fn high_contrast(background: Rgba, foreground: Rgba, accent: Rgba) -> Self {
        Self {
            background,
            stem: foreground,
            diagonal: foreground,
            regression: accent,
            confidence_band: accent.with_alpha(72),
            point_outer: foreground,
            point_inner: Some(accent),
        }
    }
}

struct PointGeometry {
    outer: VectorGraphic,
    inner: VectorGraphic,
}

/// Native-16px optical correction. These are still Rust vector paths, but their coordinates are
/// deliberately expressed on the destination pixel grid instead of shrinking subpixel detail from
/// the 64-unit artwork. Solid two-pixel points replace rings, and the confidence band receives a
/// minimum alpha so that it survives compositing over the brand background.
struct SmallMarkGeometry {
    background: VectorGraphic,
    confidence_band: VectorGraphic,
    left_stem: VectorGraphic,
    right_stem: VectorGraphic,
    diagonal: VectorGraphic,
    regression: VectorGraphic,
    points: VectorGraphic,
}

impl SmallMarkGeometry {
    fn new() -> Result<Self, SvgError> {
        let diagonal = small_diagonal();
        let confidence_band = diagonal
            .iter()
            .map(|&(x, y, _, _)| (x.saturating_sub(1), y, 6, 1))
            .collect::<Vec<_>>();
        let regression = diagonal
            .iter()
            .filter_map(|&(x, y, _, _)| {
                let regression_x = x + 1;
                (regression_x < 14).then_some((regression_x, y, 1, 1))
            })
            .collect::<Vec<_>>();
        Ok(Self {
            background: rectangles(&small_background())?,
            confidence_band: rectangles(&confidence_band)?,
            left_stem: rectangles(&[(2, 3, 2, 10)])?,
            right_stem: rectangles(&[(12, 3, 2, 10)])?,
            diagonal: rectangles(&diagonal)?,
            regression: rectangles(&regression)?,
            points: rectangles(&[(5, 4, 2, 2), (7, 6, 2, 2), (8, 8, 2, 2), (10, 10, 2, 2)])?,
        })
    }

    fn render(
        &self,
        palette: MarkPalette,
    ) -> Result<RasterImage, nalar_graphics::raster::RasterError> {
        // An opaque background gives the solid points a contrasting cut-out colour. On a
        // transparent monochrome mark there is no background hue to borrow, so use the supplied
        // foreground against the deliberately translucent diagonal instead.
        let point = if palette.background.a == 255 {
            palette.background
        } else {
            palette.point_outer
        };
        let confidence_band = if palette.confidence_band.a == 0 {
            palette.confidence_band
        } else {
            palette
                .confidence_band
                .with_alpha(palette.confidence_band.a.max(SMALL_BAND_MIN_ALPHA))
        };
        // Stems are last so the diagonal and its data points never notch the vertical N strokes.
        let layers = [
            (&self.background, palette.background),
            (&self.confidence_band, confidence_band),
            (&self.diagonal, palette.diagonal),
            (&self.regression, palette.regression),
            (&self.points, point),
            (&self.left_stem, palette.stem),
            (&self.right_stem, palette.stem),
        ];
        render_vector_layers(
            &layers,
            SMALL_LOGICAL_SIZE,
            SMALL_LOGICAL_SIZE,
            false,
            false,
        )
    }
}

/// Parsed original N/regression geometry, reusable across sizes and palettes. Size 16 uses the
/// explicitly hinted variant; all other sizes retain the detailed 64-unit geometry.
pub struct MarkGeometry {
    background: VectorGraphic,
    confidence_band: VectorGraphic,
    left_stem: VectorGraphic,
    right_stem: VectorGraphic,
    diagonal: VectorGraphic,
    regression: VectorGraphic,
    points: [PointGeometry; 4],
    small: SmallMarkGeometry,
}

impl MarkGeometry {
    pub fn new() -> Result<Self, SvgError> {
        Ok(Self {
            background: vector(
                "M16 2H48 C55.732 2 62 8.268 62 16 V48 C62 55.732 55.732 62 48 62 H16 C8.268 62 2 55.732 2 48 V16 C2 8.268 8.268 2 16 2Z",
            )?,
            confidence_band: vector("M13.248 21.435L41.248 51.435L50.752 42.565L22.752 12.565Z")?,
            left_stem: vector(
                "M16 14H19 C20.105 14 21 14.895 21 16 V48 C21 49.105 20.105 50 19 50 H16 C14.895 50 14 49.105 14 48 V16 C14 14.895 14.895 14 16 14Z",
            )?,
            right_stem: vector(
                "M45 14H48 C49.105 14 50 14.895 50 16 V48 C50 49.105 49.105 50 48 50 H45 C43.895 50 43 49.105 43 48 V16 C43 14.895 43.895 14 45 14Z",
            )?,
            diagonal: vector("M15.441 19.388L43.441 49.388L48.559 44.612L20.559 14.612Z")?,
            regression: vector("M17.013 17.921L45.013 47.921L46.987 46.079L18.987 16.079Z")?,
            points: [
                point(
                    "M25.54 22.4 C25.54 23.781 24.421 24.9 23.04 24.9 C21.659 24.9 20.54 23.781 20.54 22.4 C20.54 21.019 21.659 19.9 23.04 19.9 C24.421 19.9 25.54 21.019 25.54 22.4Z",
                    "M24.39 22.4 C24.39 23.146 23.786 23.75 23.04 23.75 C22.294 23.75 21.69 23.146 21.69 22.4 C21.69 21.654 22.294 21.05 23.04 21.05 C23.786 21.05 24.39 21.654 24.39 22.4Z",
                )?,
                point(
                    "M31.42 28.7 C31.42 30.081 30.301 31.2 28.92 31.2 C27.539 31.2 26.42 30.081 26.42 28.7 C26.42 27.319 27.539 26.2 28.92 26.2 C30.301 26.2 31.42 27.319 31.42 28.7Z",
                    "M30.27 28.7 C30.27 29.446 29.666 30.05 28.92 30.05 C28.174 30.05 27.57 29.446 27.57 28.7 C27.57 27.954 28.174 27.35 28.92 27.35 C29.666 27.35 30.27 27.954 30.27 28.7Z",
                )?,
                point(
                    "M37.58 35.3 C37.58 36.681 36.461 37.8 35.08 37.8 C33.699 37.8 32.58 36.681 32.58 35.3 C32.58 33.919 33.699 32.8 35.08 32.8 C36.461 32.8 37.58 33.919 37.58 35.3Z",
                    "M36.43 35.3 C36.43 36.046 35.826 36.65 35.08 36.65 C34.334 36.65 33.73 36.046 33.73 35.3 C33.73 34.554 34.334 33.95 35.08 33.95 C35.826 33.95 36.43 34.554 36.43 35.3Z",
                )?,
                point(
                    "M43.46 41.6 C43.46 42.981 42.341 44.1 40.96 44.1 C39.579 44.1 38.46 42.981 38.46 41.6 C38.46 40.219 39.579 39.1 40.96 39.1 C42.341 39.1 43.46 40.219 43.46 41.6Z",
                    "M42.31 41.6 C42.31 42.346 41.706 42.95 40.96 42.95 C40.214 42.95 39.61 42.346 39.61 41.6 C39.61 40.854 40.214 40.25 40.96 40.25 C41.706 40.25 42.31 40.854 42.31 41.6Z",
                )?,
            ],
            small: SmallMarkGeometry::new()?,
        })
    }

    pub fn render(
        &self,
        size: u32,
        palette: MarkPalette,
    ) -> Result<RasterImage, nalar_graphics::raster::RasterError> {
        if size == SMALL_LOGICAL_SIZE {
            return self.small.render(palette);
        }
        let mut layers = vec![
            (&self.background, palette.background),
            (&self.confidence_band, palette.confidence_band),
            (&self.left_stem, palette.stem),
            (&self.right_stem, palette.stem),
            (&self.diagonal, palette.diagonal),
            (&self.regression, palette.regression),
        ];
        for point in &self.points {
            layers.push((&point.outer, palette.point_outer));
            if let Some(tint) = palette.point_inner {
                layers.push((&point.inner, tint));
            }
        }
        render_vector_layers(&layers, size, size, false, true)
    }
}

fn small_background() -> Vec<PixelRect> {
    (0..SMALL_LOGICAL_SIZE)
        .map(|y| {
            let (x, width) = match y {
                0 | 15 => (2, 12),
                1 | 14 => (1, 14),
                _ => (0, 16),
            };
            (x, y, width, 1)
        })
        .collect()
}

fn small_diagonal() -> Vec<PixelRect> {
    // The x positions are the rounded destinations of a 4..12 diagonal over rows 3..12.
    // Clipping at x=14 keeps the stroke inside the right stem instead of touching the canvas edge.
    const X: [u32; 10] = [4, 5, 6, 7, 8, 8, 9, 10, 11, 12];
    let mut rectangles = Vec::new();
    for (index, x) in X.into_iter().enumerate() {
        let width = 4_u32.min(14_u32.saturating_sub(x));
        if width != 0 {
            rectangles.push((x, index as u32 + 3, width, 1));
        }
    }
    rectangles
}

fn rectangles(rects: &[PixelRect]) -> Result<VectorGraphic, SvgError> {
    let mut data = String::new();
    for &(x, y, width, height) in rects {
        data.push_str(&format!(
            "M{x} {y}H{}V{}H{x}Z ",
            x.saturating_add(width),
            y.saturating_add(height)
        ));
    }
    VectorGraphic::from_path_data(SMALL_LOGICAL_SIZE, &data)
}

fn vector(data: &str) -> Result<VectorGraphic, SvgError> {
    VectorGraphic::from_path_data(LOGICAL_SIZE, data)
}

fn point(outer: &str, inner: &str) -> Result<PointGeometry, SvgError> {
    Ok(PointGeometry {
        outer: vector(outer)?,
        inner: vector(inner)?,
    })
}

#[cfg(test)]
mod tests {
    use super::{BrandTokens, MarkGeometry, MarkPalette, SMALL_BAND_MIN_ALPHA, SMALL_LOGICAL_SIZE};
    use crate::ICO_SIZES;
    use nalar_graphics::Rgba;

    #[test]
    fn every_ico_size_and_palette_is_nonempty() {
        let geometry = MarkGeometry::new().unwrap();
        let palettes = [
            MarkPalette::brand(BrandTokens::LIGHT),
            MarkPalette::brand(BrandTokens::DARK),
            MarkPalette::monochrome(Rgba::WHITE),
            MarkPalette::high_contrast(Rgba::BLACK, Rgba::WHITE, Rgba::opaque(255, 255, 0)),
        ];
        for palette in palettes {
            for size in ICO_SIZES {
                let image = geometry.render(size, palette).unwrap();
                assert_eq!((image.width(), image.height()), (size, size));
                assert!(image.is_nonempty(), "empty {size}px variant");
            }
        }
    }

    #[test]
    fn monochrome_output_uses_only_the_supplied_hue() {
        let geometry = MarkGeometry::new().unwrap();
        for size in [16, 64] {
            let image = geometry
                .render(size, MarkPalette::monochrome(Rgba::opaque(120, 120, 120)))
                .unwrap();
            for pixel in image.pixels().as_chunks::<4>().0 {
                if pixel[3] != 0 {
                    assert_eq!(pixel[0], 120);
                    assert_eq!(pixel[1], 120);
                    assert_eq!(pixel[2], 120);
                }
            }
        }
    }

    #[test]
    fn sixteen_px_has_hinted_stems_regression_points_and_confidence_band() {
        let geometry = MarkGeometry::new().unwrap();
        let tokens = BrandTokens::LIGHT;
        let image = geometry
            .render(SMALL_LOGICAL_SIZE, MarkPalette::brand(tokens))
            .unwrap();

        for (x, y) in [(2, 3), (3, 12), (12, 3), (13, 12)] {
            assert_eq!(image.pixel(x, y), Some(tokens.on_accent), "stem {x},{y}");
        }
        // Each former subpixel ring is now a solid, two-pixel contrasting data point.
        for (x, y) in [(5, 4), (7, 6), (8, 8), (10, 10)] {
            assert_eq!(
                image.pixel(x, y),
                Some(tokens.accent_fill),
                "data point {x},{y}"
            );
        }
        for (x, y) in [(5, 4), (6, 4), (5, 5), (6, 5)] {
            assert_eq!(image.pixel(x, y), Some(tokens.accent_fill));
        }
        assert_eq!(image.pixel(7, 4), Some(tokens.on_accent));
        assert_eq!(image.pixel(7, 5), Some(tokens.regression));

        let expected_band = tokens
            .regression
            .with_alpha(SMALL_BAND_MIN_ALPHA)
            .over_opaque(tokens.accent_fill);
        assert_eq!(image.pixel(8, 3), Some(expected_band));
        assert_eq!(image.pixel(9, 3), Some(tokens.accent_fill));
        assert!(
            image
                .pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel[3] == 0 || pixel[3] == 255),
            "native 16px geometry must not introduce antialiased coverage"
        );
    }

    #[test]
    fn sixteen_px_monochrome_and_high_contrast_keep_distinct_points() {
        let geometry = MarkGeometry::new().unwrap();
        let cases = [
            (
                MarkPalette::monochrome(Rgba::BLACK),
                Rgba::BLACK,
                Rgba::BLACK,
            ),
            (
                MarkPalette::monochrome(Rgba::WHITE),
                Rgba::WHITE,
                Rgba::WHITE,
            ),
            (
                MarkPalette::high_contrast(Rgba::BLACK, Rgba::WHITE, Rgba::opaque(255, 255, 0)),
                Rgba::BLACK,
                Rgba::WHITE,
            ),
        ];
        for (palette, point, stem) in cases {
            let image = geometry.render(SMALL_LOGICAL_SIZE, palette).unwrap();
            for (x, y) in [(2, 3), (3, 12), (12, 3), (13, 12)] {
                assert_eq!(image.pixel(x, y), Some(stem));
            }
            for (x, y) in [(5, 4), (7, 6), (8, 8), (10, 10)] {
                assert_eq!(image.pixel(x, y), Some(point));
            }
            assert_ne!(image.pixel(7, 5), image.pixel(5, 4));
        }
    }
}
