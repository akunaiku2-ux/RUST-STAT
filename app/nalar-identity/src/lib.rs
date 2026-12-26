//! Nalar application mark, Inter-derived wordmark, and build-time ICO generation.
//!
//! All artwork is vector source in Rust. No TTF, PNG, or ICO binary is required in the repository.

mod mark;
mod wordmark;

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::path::Path;

use nalar_graphics::encode::{EncodeError, encode_ico};
use nalar_graphics::raster::RasterError;
use nalar_graphics::{RasterImage, SvgError};

pub use mark::{BrandTokens, MarkGeometry, MarkPalette};
pub use wordmark::{PATH_SHA256, Wordmark};

pub const ICO_SIZES: [u32; 9] = [16, 20, 24, 32, 40, 48, 64, 128, 256];

#[derive(Debug)]
pub enum IdentityError {
    Vector(SvgError),
    Raster(RasterError),
    Encode(EncodeError),
    Io(std::io::Error),
}

impl Display for IdentityError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Vector(error) => write!(formatter, "identity vector: {error}"),
            Self::Raster(error) => write!(formatter, "identity raster: {error}"),
            Self::Encode(error) => write!(formatter, "identity encoding: {error}"),
            Self::Io(error) => write!(formatter, "identity I/O: {error}"),
        }
    }
}

impl Error for IdentityError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Vector(error) => Some(error),
            Self::Raster(error) => Some(error),
            Self::Encode(error) => Some(error),
            Self::Io(error) => Some(error),
        }
    }
}

impl From<SvgError> for IdentityError {
    fn from(error: SvgError) -> Self {
        Self::Vector(error)
    }
}

impl From<RasterError> for IdentityError {
    fn from(error: RasterError) -> Self {
        Self::Raster(error)
    }
}

impl From<EncodeError> for IdentityError {
    fn from(error: EncodeError) -> Self {
        Self::Encode(error)
    }
}

impl From<std::io::Error> for IdentityError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Renders the standard nine PNG-backed images and encodes them as one ICO.
pub fn generate_ico(
    geometry: &MarkGeometry,
    palette: MarkPalette,
) -> Result<Vec<u8>, IdentityError> {
    let images: Vec<RasterImage> = ICO_SIZES
        .iter()
        .map(|size| geometry.render(*size, palette))
        .collect::<Result<_, _>>()?;
    Ok(encode_ico(&images)?)
}

/// Writes a generated ICO to a caller-selected build/artifact directory.
pub fn write_ico(
    path: &Path,
    geometry: &MarkGeometry,
    palette: MarkPalette,
) -> Result<(), IdentityError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, generate_ico(geometry, palette)?)?;
    Ok(())
}
