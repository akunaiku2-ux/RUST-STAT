//! Native Windows system-theme, accent, and per-window DPI queries.
//!
//! Light/Dark classification follows Microsoft's documented `UISettings` foreground-luminance
//! algorithm. High-contrast colours come from `UIElementType`, not a hard-coded contrast palette.
//! These are point-in-time queries; event delivery and the G10 DPI matrix are separate evidence.

use windows::UI::ViewManagement::{
    AccessibilitySettings, UISettings, UIElementType, UIColorType,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;

use crate::native_window::owner_hwnd;
use crate::system::{
    HighContrastColors, Rgba, SystemTheme, WindowId, scale_from_dpi,
};

fn rgba(color: windows::UI::Color) -> Rgba {
    Rgba::new(color.R, color.G, color.B, color.A)
}

fn settings() -> Result<UISettings, String> {
    UISettings::new().map_err(|error| format!("UISettings::new failed: {error}"))
}

fn color(settings: &UISettings, kind: UIColorType) -> Result<Rgba, String> {
    settings
        .GetColorValue(kind)
        .map(rgba)
        .map_err(|error| format!("UISettings.GetColorValue({kind:?}) failed: {error}"))
}

fn element_color(settings: &UISettings, kind: UIElementType) -> Result<Rgba, String> {
    settings
        .UIElementColor(kind)
        .map(rgba)
        .map_err(|error| format!("UISettings.UIElementColor({kind:?}) failed: {error}"))
}

fn high_contrast_colors(
    accessibility: &AccessibilitySettings,
    settings: &UISettings,
) -> Result<HighContrastColors, String> {
    let scheme = accessibility
        .HighContrastScheme()
        .map_err(|error| format!("AccessibilitySettings.HighContrastScheme failed: {error}"))?
        .to_string_lossy();
    if scheme.trim().is_empty() {
        return Err("AccessibilitySettings returned an empty high-contrast scheme name".to_owned());
    }
    Ok(HighContrastColors {
        scheme,
        window: element_color(settings, UIElementType::Window)?,
        window_text: element_color(settings, UIElementType::WindowText)?,
        button_face: element_color(settings, UIElementType::ButtonFace)?,
        button_text: element_color(settings, UIElementType::ButtonText)?,
        gray_text: element_color(settings, UIElementType::GrayText)?,
        highlight: element_color(settings, UIElementType::Highlight)?,
        highlight_text: element_color(settings, UIElementType::HighlightText)?,
        hotlight: element_color(settings, UIElementType::Hotlight)?,
    })
}

pub fn query_system_theme() -> Result<SystemTheme, String> {
    let accessibility = AccessibilitySettings::new()
        .map_err(|error| format!("AccessibilitySettings::new failed: {error}"))?;
    let high_contrast = accessibility
        .HighContrast()
        .map_err(|error| format!("AccessibilitySettings.HighContrast failed: {error}"))?;
    let settings = settings()?;
    if high_contrast {
        return high_contrast_colors(&accessibility, &settings).map(SystemTheme::HighContrast);
    }

    // Microsoft's Win32 guidance classifies Dark mode from a light foreground. It explicitly does
    // not present this quick classifier as a complete colour-analysis or contrast audit.
    let foreground = color(&settings, UIColorType::Foreground)?;
    Ok(if foreground.is_light() {
        SystemTheme::Dark
    } else {
        SystemTheme::Light
    })
}

pub fn query_accent_color() -> Result<Rgba, String> {
    color(&settings()?, UIColorType::Accent)
}

pub fn query_dpi_scale(window: WindowId) -> Result<f32, String> {
    let hwnd = owner_hwnd(window.0)?;
    // SAFETY: owner_hwnd validated a live HWND owned by this process immediately before the call.
    // GetDpiForWindow accepts the HWND by value and retains no Rust pointer.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    scale_from_dpi(dpi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_system_theme_and_accent_queries_are_available() {
        // Real runner calls, not mocked values. Success proves API availability only; it does not
        // prove a theme change was delivered, a colour contrast audit, or DPI monitor movement.
        let theme = query_system_theme().expect("query real Windows system theme");
        let _accent = query_accent_color().expect("query real Windows accent");
        if let SystemTheme::HighContrast(colors) = theme {
            assert!(!colors.scheme.trim().is_empty());
        }
    }
}
