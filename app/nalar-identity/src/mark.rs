use nalar_graphics::{RasterImage, Rgba, SvgError, VectorGraphic, render_vector_layers};

const LOGICAL_SIZE: u32 = 64;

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

/// Parsed original N/regression geometry, reusable across sizes and palettes.
pub struct MarkGeometry {
    background: VectorGraphic,
    confidence_band: VectorGraphic,
    left_stem: VectorGraphic,
    right_stem: VectorGraphic,
    diagonal: VectorGraphic,
    regression: VectorGraphic,
    points: [PointGeometry; 4],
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
        })
    }

    pub fn render(
        &self,
        size: u32,
        palette: MarkPalette,
    ) -> Result<RasterImage, nalar_graphics::raster::RasterError> {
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
    use super::{BrandTokens, MarkGeometry, MarkPalette};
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
        let image = geometry
            .render(64, MarkPalette::monochrome(Rgba::opaque(120, 120, 120)))
            .unwrap();
        for pixel in image.pixels().as_chunks::<4>().0 {
            if pixel[3] != 0 {
                assert_eq!(pixel[0], 120);
                assert_eq!(pixel[1], 120);
                assert_eq!(pixel[2], 120);
            }
        }
    }

    #[test]
    fn sixteen_px_preserves_major_mark_regions() {
        let geometry = MarkGeometry::new().unwrap();
        let image = geometry
            .render(16, MarkPalette::brand(BrandTokens::LIGHT))
            .unwrap();
        for (x, y) in [(4, 7), (11, 7)] {
            let pixel = image.pixel(x, y).unwrap();
            assert!(pixel.r > 200 && pixel.g > 200 && pixel.b > 200);
        }
        assert!(image.alpha_pixel_count() > 100);
    }
}
