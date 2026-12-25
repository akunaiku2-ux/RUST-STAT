//! Small, pure-Rust vector and deterministic image primitives for Nalar.
//!
//! The SVG loader intentionally supports only the audited Fluent asset profile. It is not a general
//! SVG implementation. Raster images use straight-alpha, top-to-bottom, row-major RGBA bytes.

pub mod cache;
pub mod color;
pub mod encode;
pub mod raster;
pub mod svg;

pub use color::Rgba;
pub use raster::{
    DpiScale, RasterImage, RenderOptions, render_vector, render_vector_layers, snap_logical_origin,
};
pub use svg::{SvgError, VectorGraphic};
