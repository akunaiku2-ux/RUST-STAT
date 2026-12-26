use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex, MutexGuard};

use nalar_graphics::cache::{CacheStats, RasterCache};
use nalar_graphics::raster::RasterError;
use nalar_graphics::{
    DpiScale, RasterImage, RenderOptions, Rgba, SvgError, VectorGraphic, render_vector,
    snap_logical_origin,
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IconId {
    Add,
    ArrowLeft,
    ArrowRedo,
    ArrowUndo,
    Calculator,
    Checkmark,
    ChevronDown,
    ChevronRight,
    Copy,
    Cube,
    Delete,
    Dismiss,
    DocumentAdd,
    DocumentData,
    Edit,
    ErrorCircle,
    Filter,
    FolderOpen,
    Info,
    MoreHorizontal,
    PanelLeft,
    Play,
    Save,
    Search,
    Settings,
    Stop,
    Table,
    Warning,
    ZoomIn,
    ZoomOut,
}

impl IconId {
    pub const ALL: [Self; 30] = [
        Self::Add,
        Self::ArrowLeft,
        Self::ArrowRedo,
        Self::ArrowUndo,
        Self::Calculator,
        Self::Checkmark,
        Self::ChevronDown,
        Self::ChevronRight,
        Self::Copy,
        Self::Cube,
        Self::Delete,
        Self::Dismiss,
        Self::DocumentAdd,
        Self::DocumentData,
        Self::Edit,
        Self::ErrorCircle,
        Self::Filter,
        Self::FolderOpen,
        Self::Info,
        Self::MoreHorizontal,
        Self::PanelLeft,
        Self::Play,
        Self::Save,
        Self::Search,
        Self::Settings,
        Self::Stop,
        Self::Table,
        Self::Warning,
        Self::ZoomIn,
        Self::ZoomOut,
    ];

    pub const fn semantic_name(self) -> &'static str {
        match self {
            Self::Add => "Add",
            Self::ArrowLeft => "Arrow Left",
            Self::ArrowRedo => "Arrow Redo",
            Self::ArrowUndo => "Arrow Undo",
            Self::Calculator => "Calculator",
            Self::Checkmark => "Checkmark",
            Self::ChevronDown => "Chevron Down",
            Self::ChevronRight => "Chevron Right",
            Self::Copy => "Copy",
            Self::Cube => "Cube",
            Self::Delete => "Delete",
            Self::Dismiss => "Dismiss",
            Self::DocumentAdd => "Document Add",
            Self::DocumentData => "Document Data",
            Self::Edit => "Edit",
            Self::ErrorCircle => "Error Circle",
            Self::Filter => "Filter",
            Self::FolderOpen => "Folder Open",
            Self::Info => "Info",
            Self::MoreHorizontal => "More Horizontal",
            Self::PanelLeft => "Panel Left",
            Self::Play => "Play",
            Self::Save => "Save",
            Self::Search => "Search",
            Self::Settings => "Settings",
            Self::Stop => "Stop",
            Self::Table => "Table",
            Self::Warning => "Warning",
            Self::ZoomIn => "Zoom In",
            Self::ZoomOut => "Zoom Out",
        }
    }

    pub const fn asset_stem(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::ArrowLeft => "arrow_left",
            Self::ArrowRedo => "arrow_redo",
            Self::ArrowUndo => "arrow_undo",
            Self::Calculator => "calculator",
            Self::Checkmark => "checkmark",
            Self::ChevronDown => "chevron_down",
            Self::ChevronRight => "chevron_right",
            Self::Copy => "copy",
            Self::Cube => "cube",
            Self::Delete => "delete",
            Self::Dismiss => "dismiss",
            Self::DocumentAdd => "document_add",
            Self::DocumentData => "document_data",
            Self::Edit => "edit",
            Self::ErrorCircle => "error_circle",
            Self::Filter => "filter",
            Self::FolderOpen => "folder_open",
            Self::Info => "info",
            Self::MoreHorizontal => "more_horizontal",
            Self::PanelLeft => "panel_left",
            Self::Play => "play",
            Self::Save => "save",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Stop => "stop",
            Self::Table => "table",
            Self::Warning => "warning",
            Self::ZoomIn => "zoom_in",
            Self::ZoomOut => "zoom_out",
        }
    }

    pub const fn rtl_metadata(self) -> RtlMetadata {
        match self {
            Self::FolderOpen | Self::ArrowUndo | Self::ArrowRedo => RtlMetadata::Mirror,
            _ => RtlMetadata::Unspecified,
        }
    }

    pub fn asset_path(self, size: IconSize, style: IconStyle) -> String {
        format!(
            "ic_fluent_{}_{}_{}.svg",
            self.asset_stem(),
            size.pixels(),
            style.as_str()
        )
    }

    pub fn asset_data(self, size: IconSize, style: IconStyle) -> &'static [u8] {
        crate::icon_assets::asset_data(self, size, style)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RtlMetadata {
    Mirror,
    Unspecified,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IconSize {
    Dense,
    Button,
    Navigation,
}

impl IconSize {
    pub const ALL: [Self; 3] = [Self::Dense, Self::Button, Self::Navigation];

    pub const fn pixels(self) -> u32 {
        match self {
            Self::Dense => 16,
            Self::Button => 20,
            Self::Navigation => 24,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IconStyle {
    Regular,
    Filled,
}

impl IconStyle {
    pub const ALL: [Self; 2] = [Self::Regular, Self::Filled];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Regular => "regular",
            Self::Filled => "filled",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IconState {
    Normal,
    Hover,
    Pressed,
    Disabled,
    Selected,
}

impl IconState {
    pub const ALL: [Self; 5] = [
        Self::Normal,
        Self::Hover,
        Self::Pressed,
        Self::Disabled,
        Self::Selected,
    ];

    pub const fn recommended_style(self) -> IconStyle {
        match self {
            Self::Selected => IconStyle::Filled,
            _ => IconStyle::Regular,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IconTheme {
    Light,
    Dark,
    HighContrast,
}

impl IconTheme {
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::HighContrast];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AccentPalette {
    pub rest: Rgba,
    pub hover: Rgba,
    pub pressed: Rgba,
}

impl AccentPalette {
    pub const LIGHT: Self = Self::new(
        Rgba::opaque(0x07, 0x5e, 0x9c),
        Rgba::opaque(0x07, 0x4e, 0x82),
        Rgba::opaque(0x06, 0x3d, 0x66),
    );
    pub const DARK: Self = Self::new(
        Rgba::opaque(0x7c, 0xc4, 0xff),
        Rgba::opaque(0x0e, 0x6b, 0x9f),
        Rgba::opaque(0x08, 0x4a, 0x73),
    );

    pub const fn new(rest: Rgba, hover: Rgba, pressed: Rgba) -> Self {
        Self {
            rest,
            hover,
            pressed,
        }
    }

    const fn fallback(theme: IconTheme) -> Option<Self> {
        match theme {
            IconTheme::Light => Some(Self::LIGHT),
            IconTheme::Dark => Some(Self::DARK),
            IconTheme::HighContrast => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ContrastColors {
    pub canvas_text: Rgba,
    pub highlight: Rgba,
    pub disabled: Rgba,
}

#[derive(Clone, Copy, Debug)]
pub struct IconRequest {
    id: IconId,
    size: IconSize,
    style: IconStyle,
    dpi: DpiScale,
    theme: IconTheme,
    state: IconState,
    accent: Option<AccentPalette>,
    contrast: Option<ContrastColors>,
    mirror: bool,
    origin_logical: (f64, f64),
}

impl IconRequest {
    pub fn new(id: IconId, size: IconSize, state: IconState) -> Self {
        Self {
            id,
            size,
            style: state.recommended_style(),
            dpi: DpiScale::new(100).expect("100 percent is valid"),
            theme: IconTheme::Light,
            state,
            accent: None,
            contrast: None,
            mirror: false,
            origin_logical: (0.0, 0.0),
        }
    }

    pub const fn with_style(mut self, style: IconStyle) -> Self {
        self.style = style;
        self
    }

    pub const fn with_dpi(mut self, dpi: DpiScale) -> Self {
        self.dpi = dpi;
        self
    }

    pub const fn with_theme(mut self, theme: IconTheme) -> Self {
        self.theme = theme;
        self
    }

    pub const fn with_accent(mut self, accent: AccentPalette) -> Self {
        self.accent = Some(accent);
        self
    }

    pub const fn with_contrast(mut self, contrast: ContrastColors) -> Self {
        self.contrast = Some(contrast);
        self
    }

    pub const fn with_mirror(mut self, mirror: bool) -> Self {
        self.mirror = mirror;
        self
    }

    pub const fn at_logical_origin(mut self, x: f64, y: f64) -> Self {
        self.origin_logical = (x, y);
        self
    }

    pub const fn id(&self) -> IconId {
        self.id
    }

    pub const fn size(&self) -> IconSize {
        self.size
    }

    pub const fn style(&self) -> IconStyle {
        self.style
    }

    pub const fn dpi(&self) -> DpiScale {
        self.dpi
    }

    pub const fn theme(&self) -> IconTheme {
        self.theme
    }

    pub const fn state(&self) -> IconState {
        self.state
    }

    pub fn tint(&self) -> Result<Rgba, IconError> {
        if self.theme == IconTheme::HighContrast {
            let contrast = self.contrast.ok_or(IconError::MissingContrastColors)?;
            return Ok(match self.state {
                IconState::Normal => contrast.canvas_text,
                IconState::Disabled => contrast.disabled,
                IconState::Hover | IconState::Pressed | IconState::Selected => contrast.highlight,
            });
        }
        let accent = self
            .accent
            .or_else(|| AccentPalette::fallback(self.theme))
            .ok_or(IconError::MissingContrastColors)?;
        Ok(match self.state {
            IconState::Normal => match self.theme {
                IconTheme::Light => Rgba::opaque(0x17, 0x24, 0x2e),
                IconTheme::Dark => Rgba::opaque(0xf3, 0xf7, 0xfa),
                IconTheme::HighContrast => unreachable!(),
            },
            IconState::Disabled => match self.theme {
                IconTheme::Light => Rgba::opaque(0x52, 0x61, 0x6c).with_alpha(128),
                IconTheme::Dark => Rgba::opaque(0xad, 0xbe, 0xc9).with_alpha(128),
                IconTheme::HighContrast => unreachable!(),
            },
            IconState::Hover => accent.hover,
            IconState::Pressed => accent.pressed,
            IconState::Selected => accent.rest,
        })
    }
}

#[derive(Debug)]
pub enum IconError {
    Utf8(std::str::Utf8Error),
    Svg(SvgError),
    Raster(RasterError),
    MissingContrastColors,
    InvalidGeometry,
}

impl Display for IconError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Utf8(error) => write!(formatter, "icon SVG is not UTF-8: {error}"),
            Self::Svg(error) => write!(formatter, "icon SVG: {error}"),
            Self::Raster(error) => write!(formatter, "icon raster: {error}"),
            Self::MissingContrastColors => {
                formatter.write_str("high-contrast colours are required for this theme")
            }
            Self::InvalidGeometry => formatter.write_str("invalid icon DPI or logical origin"),
        }
    }
}

impl Error for IconError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Utf8(error) => Some(error),
            Self::Svg(error) => Some(error),
            Self::Raster(error) => Some(error),
            Self::MissingContrastColors | Self::InvalidGeometry => None,
        }
    }
}

impl From<std::str::Utf8Error> for IconError {
    fn from(error: std::str::Utf8Error) -> Self {
        Self::Utf8(error)
    }
}

impl From<SvgError> for IconError {
    fn from(error: SvgError) -> Self {
        Self::Svg(error)
    }
}

impl From<RasterError> for IconError {
    fn from(error: RasterError) -> Self {
        Self::Raster(error)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct IconVariant {
    id: IconId,
    size: IconSize,
    style: IconStyle,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct RasterKey {
    variant: IconVariant,
    width: u32,
    height: u32,
    tint: Rgba,
    mirror: bool,
}

pub struct RenderedIcon {
    image: Arc<RasterImage>,
    physical_origin: (i32, i32),
    tint: Rgba,
    logical_size: IconSize,
    dpi: DpiScale,
}

impl RenderedIcon {
    pub fn image(&self) -> &Arc<RasterImage> {
        &self.image
    }

    pub const fn physical_origin(&self) -> (i32, i32) {
        self.physical_origin
    }

    pub const fn tint(&self) -> Rgba {
        self.tint
    }

    pub const fn logical_size(&self) -> IconSize {
        self.logical_size
    }

    pub const fn dpi(&self) -> DpiScale {
        self.dpi
    }
}

/// Typed vector and bounded raster caches for all Fluent variants.
pub struct IconRenderer {
    vectors: Mutex<HashMap<IconVariant, Arc<VectorGraphic>>>,
    rasters: RasterCache<RasterKey>,
}

impl IconRenderer {
    pub fn new(cache_capacity_bytes: usize) -> Self {
        Self {
            vectors: Mutex::new(HashMap::new()),
            rasters: RasterCache::new(cache_capacity_bytes),
        }
    }

    pub fn render(&self, request: IconRequest) -> Result<RenderedIcon, IconError> {
        let tint = request.tint()?;
        let width = request
            .dpi
            .pixel_size(request.size.pixels())
            .ok_or(IconError::InvalidGeometry)?;
        let physical_origin = snap_logical_origin(
            request.origin_logical.0,
            request.origin_logical.1,
            request.dpi,
        )
        .ok_or(IconError::InvalidGeometry)?;
        let variant = IconVariant {
            id: request.id,
            size: request.size,
            style: request.style,
        };
        let key = RasterKey {
            variant,
            width,
            height: width,
            tint,
            mirror: request.mirror,
        };
        let image = if let Some(image) = self.rasters.get(&key) {
            image
        } else {
            let vector = self.vector(variant)?;
            let rendered = render_vector(
                &vector,
                RenderOptions::new(width, width, tint).mirrored(request.mirror),
            )?;
            self.rasters.insert(key, rendered)
        };
        Ok(RenderedIcon {
            image,
            physical_origin,
            tint,
            logical_size: request.size,
            dpi: request.dpi,
        })
    }

    pub fn cache_stats(&self) -> CacheStats {
        self.rasters.stats()
    }

    pub fn clear(&self) {
        self.rasters.clear();
        self.vector_lock().clear();
    }

    fn vector(&self, variant: IconVariant) -> Result<Arc<VectorGraphic>, IconError> {
        if let Some(vector) = self.vector_lock().get(&variant).cloned() {
            return Ok(vector);
        }
        let data = variant.id.asset_data(variant.size, variant.style);
        let text = std::str::from_utf8(data)?;
        let parsed = VectorGraphic::parse_svg(text)?;
        let mut vectors = self.vector_lock();
        Ok(Arc::clone(
            vectors.entry(variant).or_insert_with(|| Arc::new(parsed)),
        ))
    }

    fn vector_lock(&self) -> MutexGuard<'_, HashMap<IconVariant, Arc<VectorGraphic>>> {
        self.vectors
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}

impl Default for IconRenderer {
    fn default() -> Self {
        Self::new(8 * 1024 * 1024)
    }
}
