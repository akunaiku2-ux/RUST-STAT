//! Pure-Rust pixels for the hello window and its screen-capture comparison.

use std::collections::HashSet;

use nalar_graphics::{RasterImage, Rgba};
use nalar_identity::{BrandTokens, MarkGeometry, MarkPalette, Wordmark};

const BACKGROUND: Rgba = Rgba::opaque(0xF4, 0xF7, 0xFB);
const HEADER: Rgba = Rgba::opaque(0x12, 0x38, 0x56);
const CARD: Rgba = Rgba::opaque(0xFF, 0xFF, 0xFF);
const BORDER: Rgba = Rgba::opaque(0xD5, 0xE0, 0xEA);
const TEXT: Rgba = Rgba::opaque(0x23, 0x3E, 0x52);
const MUTED: Rgba = Rgba::opaque(0x8A, 0xA4, 0xB8);
const ACCENT: Rgba = Rgba::opaque(0x07, 0x5E, 0x9C);
const REGRESSION: Rgba = Rgba::opaque(0x7C, 0xC4, 0xFF);

/// Draws an opaque, top-to-bottom RGBA image using only Rust raster/vector code.
pub fn draw(width: u32, height: u32) -> Result<RasterImage, String> {
    if !(320..=4096).contains(&width) || !(240..=4096).contains(&height) {
        return Err(format!("unsupported hello client size {width}x{height}"));
    }
    let length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or("hello image size overflow")?;
    let mut pixels = vec![0_u8; length];
    for pixel in pixels.as_chunks_mut::<4>().0 {
        *pixel = [BACKGROUND.r, BACKGROUND.g, BACKGROUND.b, 255];
    }

    let header_height = (height / 5).clamp(72, 96);
    rectangle(
        &mut pixels,
        width,
        height,
        0,
        0,
        width,
        header_height,
        HEADER,
    );
    let margin = 24_u32;
    let gap = 16_u32;
    let card_y = header_height + margin;
    let card_height = height.saturating_sub(card_y + margin);
    let card_width = (width - 2 * margin - gap) / 2;
    rectangle(
        &mut pixels,
        width,
        height,
        margin,
        card_y,
        card_width,
        card_height,
        BORDER,
    );
    rectangle(
        &mut pixels,
        width,
        height,
        margin + 1,
        card_y + 1,
        card_width - 2,
        card_height - 2,
        CARD,
    );
    let second_x = margin + card_width + gap;
    let second_width = width - second_x - margin;
    rectangle(
        &mut pixels,
        width,
        height,
        second_x,
        card_y,
        second_width,
        card_height,
        BORDER,
    );
    rectangle(
        &mut pixels,
        width,
        height,
        second_x + 1,
        card_y + 1,
        second_width - 2,
        card_height - 2,
        CARD,
    );

    // Rust-drawn placeholder copy and a small bar chart make occlusion and blank captures visible.
    for (index, width_fraction) in [82_u32, 64, 72, 45].into_iter().enumerate() {
        let y = card_y + 24 + index as u32 * 18;
        let line_width = (card_width - 48) * width_fraction / 100;
        rectangle(
            &mut pixels,
            width,
            height,
            margin + 24,
            y,
            line_width,
            6,
            if index == 0 { TEXT } else { MUTED },
        );
    }
    let chart_x = second_x + 24;
    let chart_bottom = height - margin - 28;
    let chart_width = second_width - 48;
    rectangle(
        &mut pixels,
        width,
        height,
        chart_x,
        chart_bottom,
        chart_width,
        2,
        BORDER,
    );
    let heights = [42_u32, 68, 54, 92, 76, 112];
    let slot = chart_width / heights.len() as u32;
    for (index, bar_height) in heights.into_iter().enumerate() {
        let bar_height = bar_height.min(chart_bottom.saturating_sub(card_y + 24));
        let x = chart_x + index as u32 * slot + 5;
        rectangle(
            &mut pixels,
            width,
            height,
            x,
            chart_bottom - bar_height,
            slot.saturating_sub(10),
            bar_height,
            if index == heights.len() - 1 {
                REGRESSION
            } else {
                ACCENT
            },
        );
    }

    let mut image = RasterImage::new(width, height, pixels).ok_or("invalid hello raster")?;
    let mark_size = 64_u32;
    let mark = MarkGeometry::new()
        .map_err(|error| format!("Nalar mark: {error}"))?
        .render(mark_size, MarkPalette::brand(BrandTokens::LIGHT))
        .map_err(|error| format!("Nalar mark render: {error}"))?;
    image
        .blit_over_opaque(
            &mark,
            margin as i32,
            ((header_height - mark_size) / 2) as i32,
        )
        .map_err(|error| format!("Nalar mark composite: {error}"))?;
    let wordmark = Wordmark::new()
        .map_err(|error| format!("Nalar wordmark: {error}"))?
        .render(40, Rgba::WHITE)
        .map_err(|error| format!("Nalar wordmark render: {error}"))?;
    image
        .blit_over_opaque(
            &wordmark,
            (margin + mark_size + 16) as i32,
            ((header_height - 40) / 2) as i32,
        )
        .map_err(|error| format!("Nalar wordmark composite: {error}"))?;
    Ok(image)
}

/// Pixel agreement plus bounded diagnostics for a failed screen capture.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct Comparison {
    pub matching: usize,
    pub total: usize,
    /// Inclusive `(min_x, min_y, max_x, max_y)` bounds of mismatching pixels.
    pub mismatch_bounds: Option<[u32; 4]>,
    pub band_matching: [usize; 4],
    pub band_total: [usize; 4],
}

impl Comparison {
    pub fn fraction(&self) -> f64 {
        self.matching as f64 / self.total as f64
    }

    pub fn band_fraction(&self, band: usize) -> f64 {
        self.band_matching[band] as f64 / self.band_total[band] as f64
    }
}

/// Compares actual screen pixels with the painted raster and localizes every mismatch.
pub fn compare(
    expected: &RasterImage,
    actual: &RasterImage,
    tolerance: u8,
) -> Result<Comparison, String> {
    if expected.width() != actual.width() || expected.height() != actual.height() {
        return Err(format!(
            "capture dimensions {}x{} differ from painted {}x{}",
            actual.width(),
            actual.height(),
            expected.width(),
            expected.height()
        ));
    }
    let width = expected.width() as usize;
    let height = expected.height() as usize;
    let mut comparison = Comparison {
        matching: 0,
        total: 0,
        mismatch_bounds: None,
        band_matching: [0; 4],
        band_total: [0; 4],
    };
    for (index, (expected, actual)) in expected
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(actual.pixels().as_chunks::<4>().0.iter())
        .enumerate()
    {
        let x = (index % width) as u32;
        let y = (index / width) as u32;
        let band = (y as usize * 4 / height).min(3);
        comparison.total += 1;
        comparison.band_total[band] += 1;
        if expected
            .iter()
            .zip(actual.iter())
            .all(|(&left, &right)| left.abs_diff(right) <= tolerance)
        {
            comparison.matching += 1;
            comparison.band_matching[band] += 1;
        } else {
            match &mut comparison.mismatch_bounds {
                Some(bounds) => {
                    bounds[0] = bounds[0].min(x);
                    bounds[1] = bounds[1].min(y);
                    bounds[2] = bounds[2].max(x);
                    bounds[3] = bounds[3].max(y);
                }
                None => comparison.mismatch_bounds = Some([x, y, x, y]),
            }
        }
    }
    if comparison.total == 0 {
        return Err("cannot compare an empty image".to_string());
    }
    Ok(comparison)
}

/// Fraction of pixels whose RGBA channels are within `tolerance` of the expected image.
pub fn agreement(
    expected: &RasterImage,
    actual: &RasterImage,
    tolerance: u8,
) -> Result<f64, String> {
    compare(expected, actual, tolerance).map(|comparison| comparison.fraction())
}

pub fn color_count(image: &RasterImage) -> usize {
    image
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .len()
}

#[allow(clippy::too_many_arguments)]
fn rectangle(
    pixels: &mut [u8],
    image_width: u32,
    image_height: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    colour: Rgba,
) {
    let x_end = x.saturating_add(width).min(image_width);
    let y_end = y.saturating_add(height).min(image_height);
    for row in y.min(image_height)..y_end {
        for column in x.min(image_width)..x_end {
            let at = (row as usize * image_width as usize + column as usize) * 4;
            pixels[at..at + 4].copy_from_slice(&[colour.r, colour.g, colour.b, 255]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_deterministic_nonblank_rust_pixels() {
        let first = draw(640, 420).expect("hello raster");
        let second = draw(640, 420).expect("hello raster");
        assert_eq!(first, second);
        assert_eq!((first.width(), first.height()), (640, 420));
        assert!(color_count(&first) > 16);
        assert_eq!(agreement(&first, &second, 0).expect("agreement"), 1.0);
        let comparison = compare(&first, &second, 0).expect("detailed agreement");
        assert_eq!(comparison.matching, comparison.total);
        assert_eq!(comparison.mismatch_bounds, None);
        assert_eq!(
            comparison.band_matching.iter().sum::<usize>(),
            comparison.total
        );
    }

    #[test]
    fn comparison_detects_changed_pixels_and_dimensions() {
        let expected = draw(640, 420).expect("hello raster");
        let mut changed = expected.pixels().to_vec();
        changed[..4].copy_from_slice(&[0, 0, 0, 255]);
        let changed = RasterImage::new(640, 420, changed).expect("changed raster");
        assert!(agreement(&expected, &changed, 0).expect("agreement") < 1.0);
        let comparison = compare(&expected, &changed, 0).expect("detailed comparison");
        assert_eq!(comparison.matching + 1, comparison.total);
        assert_eq!(comparison.mismatch_bounds, Some([0, 0, 0, 0]));
        assert_eq!(
            comparison.band_matching.iter().sum::<usize>(),
            comparison.matching
        );
        let smaller = draw(320, 240).expect("smaller raster");
        assert!(agreement(&expected, &smaller, 0).is_err());
        assert!(draw(10, 10).is_err());
    }
}
