//! Framework-independent Nalar icon, identity, tint, and headless gallery foundations.
//!
//! This crate does not select a UI framework or claim realized UIA, About-screen, live-DPI, or
//! accessibility integration. Those remain explicit application-shell verification tasks.

pub mod about;
pub mod gallery;
mod icon;
mod icon_assets;
pub mod motion;
pub mod usage;

pub use icon::{
    AccentPalette, ContrastColors, IconError, IconId, IconRenderer, IconRequest, IconSize,
    IconState, IconStyle, IconTheme, RenderedIcon, RtlMetadata,
};
