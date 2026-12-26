use std::error::Error;
use std::fmt::{Display, Formatter};

use tiny_skia::{FillRule, Paint, Pixmap, Transform};

use crate::{Rgba, VectorGraphic};

pub const MAX_RASTER_DIMENSION: u32 = 4_096;
pub const MAX_RASTER_BYTES: usize = 67_108_864;

/// Integer display scale, constrained to the required 100–300% interval.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DpiScale(u16);

impl DpiScale {
    pub const fn new(percent: u16) -> Option<Self> {
        if percent >= 100 && percent <= 300 {
            Some(Self(percent))
        } else {
            None
        }
    }

    pub const fn percent(self) -> u16 {
        self.0
    }

    pub fn factor(self) -> f64 {
        f64::from(self.0) / 100.0
    }

    /// Rounds a logical length to the nearest whole device pixel, with halves rounded upward.
    pub fn pixel_size(self, logical: u32) -> Option<u32> {
        let scaled = (u64::from(logical) * u64::from(self.0) + 50) / 100;
        let sized = u32::try_from(scaled).ok()?;
        (sized > 0 && sized <= MAX_RASTER_DIMENSION).then_some(sized)
    }
}

/// Rounds a logical origin onto the physical pixel grid.
pub fn snap_logical_origin(x: f64, y: f64, scale: DpiScale) -> Option<(i32, i32)> {
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let x = (x * scale.factor()).round();
    let y = (y * scale.factor()).round();
    if x < f64::from(i32::MIN)
        || x > f64::from(i32::MAX)
        || y < f64::from(i32::MIN)
        || y > f64::from(i32::MAX)
    {
        return None;
    }
    Some((x as i32, y as i32))
}

/// Straight-alpha RGBA pixels in top-to-bottom, row-major order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RasterImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RasterImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        let expected = image_byte_len(width, height)?;
        (expected == pixels.len()).then_some(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn solid(width: u32, height: u32, colour: Rgba) -> Option<Self> {
        let length = image_byte_len(width, height)?;
        let mut pixels = Vec::with_capacity(length);
        for _ in 0..width * height {
            pixels.extend_from_slice(&[colour.r, colour.g, colour.b, colour.a]);
        }
        Self::new(width, height, pixels)
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<Rgba> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y as usize * self.width as usize + x as usize) * 4;
        Some(Rgba::new(
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ))
    }

    pub fn alpha_pixel_count(&self) -> usize {
        self.pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[3] != 0)
            .count()
    }

    pub fn is_nonempty(&self) -> bool {
        self.alpha_pixel_count() != 0
    }

    /// Source-over blitting onto an opaque destination, clipped to the destination bounds.
    pub fn blit_over_opaque(
        &mut self,
        source: &Self,
        destination_x: i32,
        destination_y: i32,
    ) -> Result<(), RasterError> {
        for source_y in 0..source.height() {
            let y = destination_y + source_y as i32;
            if y < 0 || y >= self.height() as i32 {
                continue;
            }
            for source_x in 0..source.width() {
                let x = destination_x + source_x as i32;
                if x < 0 || x >= self.width() as i32 {
                    continue;
                }
                let source_index =
                    (source_y as usize * source.width() as usize + source_x as usize) * 4;
                let destination_index = (y as usize * self.width() as usize + x as usize) * 4;
                let source = Rgba::new(
                    source.pixels[source_index],
                    source.pixels[source_index + 1],
                    source.pixels[source_index + 2],
                    source.pixels[source_index + 3],
                );
                let destination = Rgba::new(
                    self.pixels[destination_index],
                    self.pixels[destination_index + 1],
                    self.pixels[destination_index + 2],
                    self.pixels[destination_index + 3],
                );
                if destination.a != 255 {
                    return Err(RasterError::new("blit destination must be opaque"));
                }
                let blended = source.over_opaque(destination);
                self.pixels[destination_index..destination_index + 4]
                    .copy_from_slice(&[blended.r, blended.g, blended.b, blended.a]);
            }
        }
        Ok(())
    }

    /// Replicates whole pixels for visual inspection; this does not add image detail.
    pub fn nearest_neighbor(&self, scale: u32) -> Option<Self> {
        if scale == 0 {
            return None;
        }
        let width = self.width().checked_mul(scale)?;
        let height = self.height().checked_mul(scale)?;
        image_byte_len(width, height)?;
        let mut pixels = vec![0_u8; width as usize * height as usize * 4];
        for y in 0..height {
            for x in 0..width {
                let source =
                    ((y / scale) as usize * self.width() as usize + (x / scale) as usize) * 4;
                let destination = (y as usize * width as usize + x as usize) * 4;
                pixels[destination..destination + 4]
                    .copy_from_slice(&self.pixels[source..source + 4]);
            }
        }
        Self::new(width, height, pixels)
    }

    /// Composites this image over an opaque colour without changing its dimensions.
    pub fn composite_over(&self, background: Rgba) -> Option<Self> {
        if background.a != 255 {
            return None;
        }
        let mut pixels = Vec::with_capacity(self.pixels.len());
        for source in self.pixels.as_chunks::<4>().0 {
            let source = Rgba::new(source[0], source[1], source[2], source[3]);
            let result = source.over_opaque(background);
            pixels.extend_from_slice(&[result.r, result.g, result.b, result.a]);
        }
        Self::new(self.width, self.height, pixels)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    pub width: u32,
    pub height: u32,
    pub tint: Rgba,
    pub mirror: bool,
    pub anti_alias: bool,
}

impl RenderOptions {
    pub const fn new(width: u32, height: u32, tint: Rgba) -> Self {
        Self {
            width,
            height,
            tint,
            mirror: false,
            anti_alias: true,
        }
    }

    pub const fn mirrored(mut self, mirror: bool) -> Self {
        self.mirror = mirror;
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RasterError {
    message: String,
}

impl RasterError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for RasterError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for RasterError {}

/// Tessellates and rasterizes a vector directly at the requested device dimensions.
pub fn render_vector(
    vector: &VectorGraphic,
    options: RenderOptions,
) -> Result<RasterImage, RasterError> {
    render_vector_layers(
        &[(vector, options.tint)],
        options.width,
        options.height,
        options.mirror,
        options.anti_alias,
    )
}

/// Draws all layers into one premultiplied pixmap before returning straight-alpha RGBA.
///
/// Every vector is mapped from its own logical rectangle to the same output rectangle. Layer order is
/// bottom to top. This avoids approximating alpha compositing in callers of the renderer.
pub fn render_vector_layers(
    layers: &[(&VectorGraphic, Rgba)],
    width: u32,
    height: u32,
    mirror: bool,
    anti_alias: bool,
) -> Result<RasterImage, RasterError> {
    let byte_len = image_byte_len(width, height)
        .ok_or_else(|| RasterError::new("raster dimensions are zero or excessive"))?;
    if layers.is_empty() {
        return Err(RasterError::new("at least one vector layer is required"));
    }
    let mut pixmap =
        Pixmap::new(width, height).ok_or_else(|| RasterError::new("could not allocate pixmap"))?;
    for (vector, tint) in layers {
        let mut paint = Paint::default();
        paint.set_color_rgba8(tint.r, tint.g, tint.b, tint.a);
        paint.anti_alias = anti_alias;
        paint.force_hq_pipeline = true;
        let sx = width as f32 / vector.width() as f32;
        let sy = height as f32 / vector.height() as f32;
        let transform = if mirror {
            Transform::from_row(-sx, 0.0, 0.0, sy, width as f32, 0.0)
        } else {
            Transform::from_row(sx, 0.0, 0.0, sy, 0.0, 0.0)
        };
        pixmap.fill_path(vector.path(), &paint, FillRule::Winding, transform, None);
    }

    let mut pixels = Vec::with_capacity(byte_len);
    for pixel in pixmap.pixels() {
        let colour = pixel.demultiply();
        pixels.extend_from_slice(&[colour.red(), colour.green(), colour.blue(), colour.alpha()]);
    }
    let mut image = RasterImage::new(width, height, pixels)
        .ok_or_else(|| RasterError::new("renderer returned an invalid RGBA buffer"))?;
    // Premultiplied 8-bit rounding can change RGB at antialiased edges. When every
    // nontransparent layer has one hue, source-over cannot introduce another hue;
    // restore that straight-alpha hue while retaining the computed coverage alpha.
    if let Some(hue) = shared_hue(layers) {
        for pixel in image.pixels.as_chunks_mut::<4>().0 {
            if pixel[3] != 0 {
                pixel[0] = hue.r;
                pixel[1] = hue.g;
                pixel[2] = hue.b;
            }
        }
    }
    Ok(image)
}

fn shared_hue(layers: &[(&VectorGraphic, Rgba)]) -> Option<Rgba> {
    let mut hue: Option<Rgba> = None;
    for (_, tint) in layers {
        if tint.a == 0 {
            continue;
        }
        if let Some(previous) = hue
            && (previous.r != tint.r || previous.g != tint.g || previous.b != tint.b)
        {
            return None;
        }
        hue = Some(*tint);
    }
    hue
}

pub(crate) fn image_byte_len(width: u32, height: u32) -> Option<usize> {
    if width == 0 || height == 0 || width > MAX_RASTER_DIMENSION || height > MAX_RASTER_DIMENSION {
        return None;
    }
    let length = width as usize * height as usize * 4;
    (length <= MAX_RASTER_BYTES).then_some(length)
}

#[cfg(test)]
mod tests {
    use super::{DpiScale, RenderOptions, render_vector, snap_logical_origin};
    use crate::{Rgba, VectorGraphic};

    #[test]
    fn dpi_sizes_and_origins_are_explicitly_rounded() {
        let scale = DpiScale::new(125).unwrap();
        assert_eq!(scale.pixel_size(16), Some(20));
        assert_eq!(scale.pixel_size(20), Some(25));
        assert_eq!(scale.pixel_size(24), Some(30));
        assert_eq!(DpiScale::new(175).unwrap().pixel_size(20), Some(35));
        assert_eq!(DpiScale::new(300).unwrap().pixel_size(24), Some(72));
        assert_eq!(DpiScale::new(99), None);
        assert_eq!(DpiScale::new(301), None);
        assert_eq!(snap_logical_origin(1.25, -1.25, scale), Some((2, -2)));
        assert_eq!(snap_logical_origin(f64::NAN, 0.0, scale), None);
    }

    #[test]
    fn renders_nonempty_straight_alpha_rgba() {
        let vector = VectorGraphic::from_path_data(4, "M1 0H3V4H1Z").unwrap();
        let image =
            render_vector(&vector, RenderOptions::new(4, 4, Rgba::opaque(10, 20, 30))).unwrap();
        assert_eq!(image.alpha_pixel_count(), 8);
        assert_eq!(image.pixel(0, 0), Some(Rgba::TRANSPARENT));
        assert_eq!(image.pixel(1, 1), Some(Rgba::opaque(10, 20, 30)));
    }

    #[test]
    fn translucent_single_hue_preserves_rgb_and_coverage() {
        let vector = VectorGraphic::from_path_data(4, "M0.5 0.25H3.5V3.75H0.5Z").unwrap();
        let image = render_vector(
            &vector,
            RenderOptions::new(4, 4, Rgba::new(120, 120, 120, 70)),
        )
        .unwrap();
        assert!(
            image
                .pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|pixel| { pixel[3] > 0 && pixel[3] < 70 })
        );
        for pixel in image.pixels().as_chunks::<4>().0 {
            if pixel[3] != 0 {
                assert_eq!([pixel[0], pixel[1], pixel[2]], [120, 120, 120]);
            }
        }
    }

    #[test]
    fn mirroring_flips_integer_aligned_geometry() {
        let vector = VectorGraphic::from_path_data(4, "M1 0H3V4H1Z").unwrap();
        let normal = render_vector(&vector, RenderOptions::new(4, 4, Rgba::WHITE)).unwrap();
        let mirrored = render_vector(
            &vector,
            RenderOptions::new(4, 4, Rgba::WHITE).mirrored(true),
        )
        .unwrap();
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(mirrored.pixel(x, y), normal.pixel(3 - x, y));
            }
        }
    }
}
