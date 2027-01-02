//! Deterministic CPU rendering for the native-control comparison.
//!
//! The reducer supplies state; this module only turns that state into pixels. Win32 presentation is
//! confined to `native`, and no file, engine, network, or host-service I/O occurs here.

use nalar_graphics::{RasterImage, Rgba, VectorGraphic, render_vector_layers};

use crate::model::Counter;

const LOGICAL_SIZE: u32 = 256;
const BACKGROUND: Rgba = Rgba::opaque(248, 250, 252);
const GRID: Rgba = Rgba::opaque(222, 227, 232);
const TRACK: Rgba = Rgba::opaque(205, 211, 217);
const CENTER: Rgba = Rgba::opaque(45, 55, 65);
const POSITIVE: Rgba = Rgba::opaque(0, 95, 184);
const NEGATIVE: Rgba = Rgba::opaque(190, 80, 0);
const ZERO: Rgba = Rgba::opaque(90, 100, 110);

fn rectangle(left: i32, top: i32, right: i32, bottom: i32) -> String {
    format!("M{left} {top} H{right} V{bottom} H{left} Z")
}

fn grid_path() -> String {
    let mut path = String::new();
    for coordinate in [16, 60, 104, 148, 192, 236] {
        path.push_str(&rectangle(coordinate, 16, coordinate + 2, 240));
        path.push_str(&rectangle(16, coordinate, 240, coordinate + 2));
    }
    path
}

/// Renders a bounded gauge whose direction and length derive only from `counter`.
///
/// Values beyond +/-5 are clamped for presentation without changing reducer state. The returned
/// image is straight-alpha, top-to-bottom RGBA and fully opaque after compositing.
pub fn render_counter_chart(
    counter: &Counter,
    width: u32,
    height: u32,
) -> Result<RasterImage, String> {
    if width == 0 || height == 0 {
        return Err("chart dimensions must be non-zero".to_owned());
    }
    let grid = VectorGraphic::from_path_data(LOGICAL_SIZE, &grid_path())
        .map_err(|error| format!("chart grid vector: {error}"))?;
    let track = VectorGraphic::from_path_data(LOGICAL_SIZE, &rectangle(24, 120, 232, 136))
        .map_err(|error| format!("chart track vector: {error}"))?;
    let center = VectorGraphic::from_path_data(LOGICAL_SIZE, &rectangle(127, 104, 129, 152))
        .map_err(|error| format!("chart center vector: {error}"))?;

    let value = counter.value().clamp(-5, 5) as i32;
    let endpoint = 128 + value * 16;
    let (left, right, colour) = match value.cmp(&0) {
        std::cmp::Ordering::Less => (endpoint, 128, NEGATIVE),
        std::cmp::Ordering::Equal => (127, 129, ZERO),
        std::cmp::Ordering::Greater => (128, endpoint, POSITIVE),
    };
    let value_path = rectangle(left, 112, right, 144);
    let value_vector = VectorGraphic::from_path_data(LOGICAL_SIZE, &value_path)
        .map_err(|error| format!("chart value vector: {error}"))?;
    let rendered = render_vector_layers(
        &[
            (&grid, GRID),
            (&track, TRACK),
            (&value_vector, colour),
            (&center, CENTER),
        ],
        width,
        height,
        false,
        true,
    )
    .map_err(|error| format!("CPU chart rendering failed: {error}"))?;
    rendered
        .composite_over(BACKGROUND)
        .ok_or_else(|| "chart background must be opaque".to_owned())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::model::{Intent, reduce};

    fn counter(intent: Intent) -> Counter {
        let mut counter = Counter::default();
        reduce(&mut counter, intent);
        counter
    }

    #[test]
    fn cpu_chart_is_deterministic_nonblank_and_state_dependent() {
        let zero = render_counter_chart(&Counter::default(), 600, 320)
            .expect("render zero counter chart");
        let zero_again = render_counter_chart(&Counter::default(), 600, 320)
            .expect("repeat zero counter chart");
        let positive = render_counter_chart(&counter(Intent::Increment), 600, 320)
            .expect("render positive counter chart");
        let negative = render_counter_chart(&counter(Intent::Decrement), 600, 320)
            .expect("render negative counter chart");

        assert_eq!(zero.width(), 600);
        assert_eq!(zero.height(), 320);
        assert_eq!(zero, zero_again);
        assert_ne!(zero.pixels(), positive.pixels());
        assert_ne!(zero.pixels(), negative.pixels());
        assert_ne!(positive.pixels(), negative.pixels());
        assert!(zero.pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        let colours = zero
            .pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .step_by(31)
            .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
            .collect::<BTreeSet<_>>();
        assert!(colours.len() > 8, "chart is nearly uniform: {colours:?}");
    }

    #[test]
    fn cpu_chart_rejects_empty_dimensions() {
        assert!(render_counter_chart(&Counter::default(), 0, 320).is_err());
        assert!(render_counter_chart(&Counter::default(), 600, 0).is_err());
    }
}
