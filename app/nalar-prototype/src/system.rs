//! Plain system-service data shared by the pure reducer and the native host.
//!
//! These types contain no OS calls. In particular, the DPI conversion tests below are arithmetic
//! tests only; they are not PerMonitorV2, mixed-monitor, or 100–300% acceptance evidence.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 255)
    }

    pub const fn channels(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    /// Microsoft's documented quick Light/Dark classifier for Win32 apps. The comparison is
    /// deliberately strict: a value exactly at 8 * 128 is not classified as light.
    pub fn is_light(self) -> bool {
        (5 * u32::from(self.g) + 2 * u32::from(self.r) + u32::from(self.b)) > 8 * 128
    }
}

pub const FALLBACK_ACCENT: Rgba = Rgba::rgb(35, 118, 171);
pub const DARK_FOREGROUND: Rgba = Rgba::rgb(16, 22, 28);
pub const LIGHT_FOREGROUND: Rgba = Rgba::rgb(255, 255, 255);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HighContrastColors {
    pub scheme: String,
    pub window: Rgba,
    pub window_text: Rgba,
    pub button_face: Rgba,
    pub button_text: Rgba,
    pub gray_text: Rgba,
    pub highlight: Rgba,
    pub highlight_text: Rgba,
    pub hotlight: Rgba,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SystemTheme {
    Light,
    Dark,
    HighContrast(HighContrastColors),
}

impl SystemTheme {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::HighContrast(_) => "high-contrast",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowId(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccentSource {
    System,
    Manual,
}

impl AccentSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Manual => "manual",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccentFallbackReason {
    ContrastTheme,
    InvalidAlpha,
    InsufficientContrast,
    MultipleChecks,
}

impl AccentFallbackReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ContrastTheme => "contrast-theme",
            Self::InvalidAlpha => "invalid-alpha",
            Self::InsufficientContrast => "insufficient-contrast",
            Self::MultipleChecks => "multiple-checks",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccentFallback {
    pub reason: AccentFallbackReason,
    pub details: String,
}

/// Structured result returned only after the host has applied an accent. The reducer uses this to
/// keep model colours consistent with validated host colours instead of assuming the candidate was
/// accepted. Full design-system role/state validation remains outside this prototype probe.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccentApplication {
    pub source: AccentSource,
    pub selection_background: Rgba,
    pub selection_foreground: Rgba,
    pub hyperlink: Rgba,
    pub model_accent: Rgba,
    pub candidate_used: bool,
    pub contrast_theme: bool,
    /// `None` means the candidate passed the explicitly implemented probe. Every fallback carries
    /// a stable reason and human-readable measurements; it is not an unexplained boolean.
    pub fallback: Option<AccentFallback>,
    pub message: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WidgetRoleSnapshot {
    pub background: Rgba,
    pub weak_background: Rgba,
    pub foreground: Rgba,
    pub border: Rgba,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StyleRoleSnapshot {
    pub noninteractive: WidgetRoleSnapshot,
    pub inactive: WidgetRoleSnapshot,
    pub hovered: WidgetRoleSnapshot,
    pub active: WidgetRoleSnapshot,
    pub open: WidgetRoleSnapshot,
    pub code_background: Rgba,
    pub code_foreground: Rgba,
    pub grid_stripe: Rgba,
    pub table_stripe: Rgba,
    pub table_header: Rgba,
    pub table_hovered: Rgba,
    pub table_selected: Rgba,
    pub text_cursor: Rgba,
    pub window_shadow_none: bool,
    pub popup_shadow_none: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SystemEvidence {
    pub revision: u64,
    /// These flags describe verified host/readback agreement, not merely a queued request.
    pub theme_applied: bool,
    pub accent_applied: bool,
    pub theme: SystemTheme,
    pub accent: Rgba,
    pub dpi_scale: f32,
    pub native_pixels_per_point: f32,
    pub pixels_per_point: f32,
    pub zoom_factor: f32,
    pub font_scale: f32,
    pub application: AccentApplication,
    pub model_accent: Rgba,
    pub observed_selection_background: Rgba,
    pub observed_selection_foreground: Rgba,
    pub observed_hyperlink: Rgba,
    pub observed_panel_fill: Rgba,
    pub observed_text: Rgba,
    pub observed_roles: StyleRoleSnapshot,
    /// The inactive dark/light style must receive the same accent decision as the active style.
    pub alternate_style_accent_applied: bool,
}

pub fn scale_from_dpi(dpi: u32) -> Result<f32, String> {
    if dpi == 0 {
        return Err("GetDpiForWindow returned zero for a validated live HWND".to_owned());
    }
    let scale = dpi as f32 / 96.0;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(format!("invalid native DPI scale from {dpi} DPI"));
    }
    Ok(scale)
}

fn linear_channel(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(color: Rgba) -> f64 {
    0.2126 * linear_channel(color.r)
        + 0.7152 * linear_channel(color.g)
        + 0.0722 * linear_channel(color.b)
}

pub fn contrast_ratio(first: Rgba, second: Rgba) -> f64 {
    let first = luminance(first);
    let second = luminance(second);
    let lighter = first.max(second);
    let darker = first.min(second);
    (lighter + 0.05) / (darker + 0.05)
}

pub fn best_foreground(background: Rgba) -> Rgba {
    if contrast_ratio(background, DARK_FOREGROUND) >= contrast_ratio(background, LIGHT_FOREGROUND) {
        DARK_FOREGROUND
    } else {
        LIGHT_FOREGROUND
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microsoft_light_classifier_has_an_explicit_boundary() {
        assert!(!Rgba::rgb(128, 128, 128).is_light());
        assert!(Rgba::rgb(129, 129, 129).is_light());
        assert!(LIGHT_FOREGROUND.is_light());
        assert!(!DARK_FOREGROUND.is_light());
    }

    #[test]
    fn dpi_conversion_is_checked_arithmetic_not_g10_evidence() {
        assert_eq!(scale_from_dpi(96), Ok(1.0));
        assert_eq!(scale_from_dpi(120), Ok(1.25));
        assert_eq!(scale_from_dpi(144), Ok(1.5));
        assert_eq!(scale_from_dpi(192), Ok(2.0));
        assert_eq!(scale_from_dpi(288), Ok(3.0));
        assert!(scale_from_dpi(0).is_err());
    }

    #[test]
    fn contrast_and_foreground_choice_are_deterministic() {
        assert!((contrast_ratio(LIGHT_FOREGROUND, DARK_FOREGROUND) - 18.20).abs() < 0.02);
        assert_eq!(contrast_ratio(LIGHT_FOREGROUND, LIGHT_FOREGROUND), 1.0);
        assert_eq!(best_foreground(LIGHT_FOREGROUND), DARK_FOREGROUND);
        assert_eq!(best_foreground(DARK_FOREGROUND), LIGHT_FOREGROUND);
    }
}
