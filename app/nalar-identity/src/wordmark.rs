//! Inter-derived Nalar wordmark outlines; no font binary is included.
//!
//! Source: rsms/inter `353b61b9f4430d5f420d56605a6e7993e0941470`,
//! `docs/font-files/InterVariable.ttf`, SHA-256
//! `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf`.
//! Instance: `wght=600`, `opsz=32`; HarfBuzz kerning/ligatures enabled. SIL OFL 1.1;
//! see `LICENSE.Inter.txt` and `WORDMARK-PROVENANCE.json`.

use nalar_graphics::raster::RasterError;
use nalar_graphics::{RasterImage, RenderOptions, Rgba, SvgError, VectorGraphic, render_vector};

pub const LOGICAL_WIDTH: u32 = 167;
pub const LOGICAL_HEIGHT: u32 = 64;
pub const PATH_SHA256: &str = "3271967d9708bdf6abecebea1238fd5b9bcde7dbd716a7c2e4b40f4581760305";
const PATH: &str = concat!(
    "M8 55.456V8H17.081L33.759 34.48Q34.442 35.548 35.482 37.338Q36.522 39.129 37.7 41.202Q38.878 43.274 39.931 45.213L39.011 47.277Q38.913 45.268 38.828 42.634Q38.743 40 38.705 37.589Q38.667 35.178 38.667 33.87V8H47.106V55.456H37.985L22.968 31.648Q22.176 30.372 20.901 28.252Q19.626 26.131 18.028 23.362Q16.43 20.592 14.642 17.45L16.011 16.197Q16.204 19.765 16.295 22.788Q16.387 25.811 16.413 28.064Q16.439 30.316 16.439 31.607V55.456Z ",
    "M64.877 56Q61.521 56 58.901 54.876Q56.28 53.753 54.764 51.504Q53.248 49.256 53.248 45.911Q53.248 43.036 54.327 41.169Q55.406 39.302 57.256 38.186Q59.105 37.071 61.492 36.49Q63.88 35.908 66.465 35.635Q69.59 35.281 71.42 35.018Q73.25 34.755 74.036 34.222Q74.822 33.69 74.822 32.542V32.292Q74.822 30.846 74.089 29.744Q73.357 28.642 71.983 28.014Q70.609 27.385 68.676 27.385Q66.741 27.385 65.262 28.01Q63.784 28.636 62.918 29.739Q62.051 30.841 61.924 32.277H54.201Q54.406 28.924 56.215 26.428Q58.024 23.931 61.239 22.536Q64.454 21.14 68.86 21.14Q72.134 21.14 74.724 21.93Q77.315 22.721 79.113 24.209Q80.911 25.697 81.849 27.798Q82.787 29.9 82.787 32.522V55.456H74.891V50.701H74.763Q73.975 52.198 72.705 53.402Q71.434 54.605 69.524 55.302Q67.614 56 64.877 56ZM66.857 50.047Q69.47 50.047 71.259 49.093Q73.048 48.14 73.958 46.55Q74.868 44.96 74.868 43.014V39.36Q74.492 39.601 73.763 39.822Q73.033 40.042 72.031 40.246Q71.028 40.451 69.857 40.645Q68.686 40.84 67.448 41.019Q65.734 41.262 64.285 41.821Q62.836 42.379 61.96 43.343Q61.083 44.307 61.083 45.84Q61.083 47.148 61.795 48.096Q62.507 49.043 63.804 49.545Q65.101 50.047 66.857 50.047Z ",
    "M97.94 8V55.456H89.888V8Z ",
    "M115.327 56Q111.971 56 109.351 54.876Q106.73 53.753 105.214 51.504Q103.698 49.256 103.698 45.911Q103.698 43.036 104.777 41.169Q105.856 39.302 107.705 38.186Q109.555 37.071 111.942 36.49Q114.329 35.908 116.914 35.635Q120.039 35.281 121.87 35.018Q123.7 34.755 124.486 34.222Q125.272 33.69 125.272 32.542V32.292Q125.272 30.846 124.539 29.744Q123.807 28.642 122.433 28.014Q121.059 27.385 119.126 27.385Q117.191 27.385 115.712 28.01Q114.234 28.636 113.368 29.739Q112.501 30.841 112.374 32.277H104.651Q104.856 28.924 106.665 26.428Q108.474 23.931 111.689 22.536Q114.904 21.14 119.309 21.14Q122.584 21.14 125.174 21.93Q127.765 22.721 129.563 24.209Q131.361 25.697 132.299 27.798Q133.237 29.9 133.237 32.522V55.456H125.341V50.701H125.213Q124.425 52.198 123.154 53.402Q121.884 54.605 119.974 55.302Q118.064 56 115.327 56ZM117.307 50.047Q119.92 50.047 121.709 49.093Q123.498 48.14 124.408 46.55Q125.318 44.96 125.318 43.014V39.36Q124.942 39.601 124.212 39.822Q123.483 40.042 122.48 40.246Q121.478 40.451 120.307 40.645Q119.136 40.84 117.898 41.019Q116.184 41.262 114.735 41.821Q113.286 42.379 112.409 43.343Q111.533 44.307 111.533 45.84Q111.533 47.148 112.245 48.096Q112.957 49.043 114.254 49.545Q115.551 50.047 117.307 50.047Z ",
    "M140.338 55.456V21.823H148.089V27.408H148.193Q149.117 24.51 151.1 23.003Q153.084 21.497 156.352 21.497Q157.153 21.497 157.82 21.537Q158.487 21.578 158.966 21.619V28.753Q158.521 28.692 157.442 28.6Q156.362 28.509 155.172 28.509Q153.279 28.509 151.732 29.38Q150.186 30.251 149.288 32.004Q148.389 33.756 148.389 36.405V55.456Z",
);

/// Parsed wordmark vector with preserved Inter shaping and outline proportions.
pub struct Wordmark {
    vector: VectorGraphic,
}

impl Wordmark {
    pub fn new() -> Result<Self, SvgError> {
        Ok(Self {
            vector: VectorGraphic::from_path_data_rect(LOGICAL_WIDTH, LOGICAL_HEIGHT, PATH)?,
        })
    }

    pub const fn logical_width() -> u32 {
        LOGICAL_WIDTH
    }

    pub const fn logical_height() -> u32 {
        LOGICAL_HEIGHT
    }

    pub fn width_for_height(height: u32) -> Option<u32> {
        let width = (u64::from(height) * u64::from(LOGICAL_WIDTH) + 32) / 64;
        u32::try_from(width).ok()
    }

    /// Renders at a requested height while preserving aspect ratio up to whole-pixel rounding.
    pub fn render(&self, height: u32, tint: Rgba) -> Result<RasterImage, RasterError> {
        let width = Self::width_for_height(height).unwrap_or(0);
        render_vector(&self.vector, RenderOptions::new(width, height, tint))
    }
}

#[cfg(test)]
mod tests {
    use super::{LOGICAL_HEIGHT, LOGICAL_WIDTH, PATH, Wordmark};
    use nalar_graphics::Rgba;

    #[test]
    fn pinned_outline_is_complete_and_nonempty() {
        assert_eq!(PATH.len(), 3132);
        assert_eq!((LOGICAL_WIDTH, LOGICAL_HEIGHT), (167, 64));
        let wordmark = Wordmark::new().unwrap();
        for height in [16, 24, 32, 64, 128] {
            let image = wordmark.render(height, Rgba::WHITE).unwrap();
            assert_eq!(image.height(), height);
            assert_eq!(image.width(), Wordmark::width_for_height(height).unwrap());
            assert!(image.is_nonempty());
        }
        assert_eq!(Wordmark::width_for_height(64), Some(167));
        assert_eq!(Wordmark::width_for_height(32), Some(84));
    }
}
