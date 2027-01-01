//! Pure application model for the A-009 eframe candidate.
//!
//! This module deliberately has no window, GPU, clipboard, filesystem, or clock dependency.  The
//! native adapter turns user input into [`Intent`] values and executes the returned [`Effect`]s.

use std::path::PathBuf;

use crate::system::{AccentApplication, AccentSource, Rgba, SystemEvidence, SystemTheme};

pub const GRID_ROWS: u64 = 1_000_000;
pub const GRID_COLS: u64 = 50;
pub const ROW_HEIGHT: f64 = 28.0;
pub const COLUMN_WIDTH: f64 = 140.0;
pub const MAX_VISIBLE_ROWS: u64 = 128;
pub const MAX_DOCUMENT_BYTES: usize = 1_048_576;
pub const CHART_POINTS: usize = 5_000;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Locale {
    #[default]
    Id,
    En,
}

impl Locale {
    pub const fn toggle(self) -> Self {
        match self {
            Self::Id => Self::En,
            Self::En => Self::Id,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RendererPreference {
    #[default]
    Auto,
    Dx12,
    Vulkan,
    Software,
}

impl RendererPreference {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Dx12 => "dx12",
            Self::Vulkan => "vulkan",
            Self::Software => "software",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "auto" => Some(Self::Auto),
            "dx12" => Some(Self::Dx12),
            "vulkan" => Some(Self::Vulkan),
            "software" | "warp" | "cpu" => Some(Self::Software),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Cell {
    pub row: u64,
    pub col: u64,
}

impl Cell {
    pub const fn new(row: u64, col: u64) -> Option<Self> {
        if row < GRID_ROWS && col < GRID_COLS {
            Some(Self { row, col })
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridViewport {
    pub offset_x: f64,
    pub offset_y: f64,
    pub width: f64,
    pub height: f64,
    pub zoom: f32,
}

impl Default for GridViewport {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            width: 900.0,
            height: 520.0,
            zoom: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GridRange {
    pub first_row: u64,
    pub end_row: u64,
    pub first_col: u64,
    pub end_col: u64,
    /// False means the requested viewport exceeded the prototype's deliberate node budget.
    pub complete: bool,
}

impl GridRange {
    pub const fn is_empty(self) -> bool {
        self.first_row >= self.end_row || self.first_col >= self.end_col
    }

    pub const fn cell_count(self) -> u64 {
        if self.is_empty() {
            0
        } else {
            (self.end_row - self.first_row) * (self.end_col - self.first_col)
        }
    }

    pub const fn contains(self, cell: Cell) -> bool {
        cell.row >= self.first_row
            && cell.row < self.end_row
            && cell.col >= self.first_col
            && cell.col < self.end_col
    }
}

fn finite_nonnegative(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

pub fn clamp_offset(viewport: GridViewport) -> (f64, f64) {
    let zoom = if viewport.zoom.is_finite() {
        viewport.zoom.clamp(0.75, 4.0) as f64
    } else {
        1.0
    };
    let width = finite_nonnegative(viewport.width);
    let height = finite_nonnegative(viewport.height);
    let max_x = (GRID_COLS as f64 * COLUMN_WIDTH * zoom - width).max(0.0);
    let max_y = (GRID_ROWS as f64 * ROW_HEIGHT * zoom - height).max(0.0);
    (
        finite_nonnegative(viewport.offset_x).min(max_x),
        finite_nonnegative(viewport.offset_y).min(max_y),
    )
}

/// Computes only the visible index interval; it never allocates the 50 million logical cells.
pub fn visible_range(viewport: GridViewport) -> GridRange {
    let zoom = if viewport.zoom.is_finite() {
        viewport.zoom.clamp(0.75, 4.0) as f64
    } else {
        1.0
    };
    let row_height = ROW_HEIGHT * zoom;
    let column_width = COLUMN_WIDTH * zoom;
    let (offset_x, offset_y) = clamp_offset(viewport);
    let width = finite_nonnegative(viewport.width);
    let height = finite_nonnegative(viewport.height);
    if width == 0.0 || height == 0.0 {
        return GridRange {
            first_row: 0,
            end_row: 0,
            first_col: 0,
            end_col: 0,
            complete: true,
        };
    }

    let first_row = (offset_y / row_height).floor().max(0.0) as u64;
    let first_col = (offset_x / column_width).floor().max(0.0) as u64;
    let requested_end_row = ((offset_y + height) / row_height).ceil().max(0.0) as u64 + 1;
    let requested_end_col = ((offset_x + width) / column_width).ceil().max(0.0) as u64 + 1;
    let end_row = requested_end_row.min(GRID_ROWS);
    let end_col = requested_end_col.min(GRID_COLS);
    let budgeted_end_row = end_row.min(first_row.saturating_add(MAX_VISIBLE_ROWS));
    GridRange {
        first_row: first_row.min(GRID_ROWS),
        end_row: budgeted_end_row,
        first_col: first_col.min(GRID_COLS),
        end_col,
        complete: budgeted_end_row == end_row,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentInput {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClipboardPayload {
    pub text: String,
    pub html: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub enum Notice {
    #[default]
    Ready,
    Selected(Cell),
    Copied(u64),
    DocumentLoaded(String),
    DocumentRejected(String),
    Artifact(String),
    HostUnavailable(&'static str),
    Error(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DialogKind {
    About,
    File,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AppState {
    pub locale: Locale,
    pub query: String,
    pub ime_preedit: String,
    pub document: Option<Document>,
    pub selected: Option<Cell>,
    pub viewport: GridViewport,
    pub font_scale: f32,
    pub theme: ThemeChoice,
    pub renderer: RendererPreference,
    pub accent: [u8; 3],
    pub accent_override: bool,
    pub system_theme: Option<SystemTheme>,
    pub system_theme_applied: bool,
    pub system_accent: Option<Rgba>,
    /// Last verified host decision, for either system or manual ownership; never a queued candidate.
    pub accent_application: Option<AccentApplication>,
    pub system_dpi_scale: Option<f32>,
    pub notice: Notice,
    pub dialog: Option<DialogKind>,
    pub second_window: bool,
    /// Monotonic request identity used to reject events from an earlier open/close lifecycle.
    pub second_window_generation: u64,
    /// Identity of the acknowledged native child HWND; a request alone never fills this field.
    pub second_window_hwnd: Option<usize>,
    pub revision: u64,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            locale: Locale::Id,
            query: String::new(),
            ime_preedit: String::new(),
            document: None,
            selected: None,
            viewport: GridViewport::default(),
            font_scale: 1.0,
            theme: ThemeChoice::System,
            renderer: RendererPreference::Auto,
            accent: [35, 118, 171],
            accent_override: false,
            system_theme: None,
            system_theme_applied: false,
            system_accent: None,
            accent_application: None,
            system_dpi_scale: None,
            notice: Notice::Ready,
            dialog: None,
            second_window: false,
            second_window_generation: 0,
            second_window_hwnd: None,
            revision: 0,
        }
    }
}

impl AppState {
    pub fn capture_request(&self) -> CaptureRequest {
        CaptureRequest {
            revision: self.revision,
            locale: self.locale,
            selected: self.selected,
            renderer: self.renderer,
            font_scale: self.font_scale,
            viewport: self.viewport,
            adapter: String::new(),
            document: self.document.clone(),
            // The native adapter fills this with the exact host/readback snapshot for the capture.
            // Keeping it optional lets the pure reducer remain independent of OS and egui state.
            system: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Intent {
    None,
    SetLocale(Locale),
    SetQuery(String),
    SetImePreedit(String),
    CommitIme(String),
    SelectCell(Cell),
    SetViewport(GridViewport),
    ScrollBy {
        x: f64,
        y: f64,
    },
    ZoomBy(f32),
    SetFontScale(f32),
    ToggleTheme,
    SetAccent([u8; 3]),
    AccentApplied(Result<AccentApplication, String>),
    SystemThemeQueried(Result<SystemTheme, String>),
    SystemThemeApplied(Result<(), String>),
    SystemAccentQueried(Result<Rgba, String>),
    SystemAccentApplied(Result<AccentApplication, String>),
    SystemDpiQueried(Result<f32, String>),
    SetRenderer(RendererPreference),
    CopyVisible,
    CopySucceeded(u64),
    OpenFileDialog,
    FileDialogResult(Result<Option<PathBuf>, String>),
    DropFile(PathBuf),
    DropDocument(DocumentInput),
    DocumentError(String),
    HostError(String),
    ExportSvg,
    ExportPng,
    OpenSecondWindow,
    CloseSecondWindow,
    SecondWindowOpened {
        generation: u64,
        hwnd: usize,
    },
    SecondWindowClosed {
        generation: u64,
        hwnd: usize,
    },
    SecondWindowFailed {
        generation: u64,
        hwnd: usize,
        error: String,
    },
    OpenDialog(DialogKind),
    CloseDialog,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    None,
    Copy(ClipboardPayload, u64),
    OpenFileDialog,
    ReadFile(PathBuf),
    ApplyAccent([u8; 3]),
    ApplySystemTheme(SystemTheme),
    ApplySystemAccent(Rgba),
    ExportSvg(String),
    Capture(CaptureRequest),
    OpenSecondWindow(u64),
    CloseSecondWindow(u64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CaptureRequest {
    pub revision: u64,
    pub locale: Locale,
    pub selected: Option<Cell>,
    pub renderer: RendererPreference,
    pub font_scale: f32,
    pub viewport: GridViewport,
    pub adapter: String,
    /// Bounded document state used to bind rendered evidence to the file accepted by the reducer.
    pub document: Option<Document>,
    /// The exact system/theme/DPI/style readback to write alongside this PNG. The native host
    /// populates it before requesting the screenshot; the worker rejects a revision mismatch.
    pub system: Option<Box<SystemEvidence>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdapterRecord {
    pub name: String,
    pub backend: String,
    pub device_type: String,
    pub driver: String,
    pub driver_info: String,
    pub vendor: u32,
    pub device: u32,
    pub surface_compatible: bool,
    pub selected: bool,
    pub rank: u32,
}

fn accept_document(input: DocumentInput) -> Result<Document, String> {
    if input.bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(format!("document exceeds {MAX_DOCUMENT_BYTES} bytes"));
    }
    let text = String::from_utf8(input.bytes).map_err(|_| "document is not UTF-8".to_owned())?;
    if text.contains('\0') {
        return Err("document contains a NUL byte".to_owned());
    }
    Ok(Document {
        name: input.name,
        text,
    })
}

/// Applies one intent and returns host work.  No host work is performed in this function.
pub fn reduce(state: &mut AppState, intent: Intent) -> Vec<Effect> {
    if intent == Intent::None {
        return vec![Effect::None];
    }
    state.revision = state.revision.saturating_add(1);
    match intent {
        Intent::None => unreachable!(),
        Intent::SetLocale(locale) => {
            state.locale = locale;
            state.notice = Notice::Ready;
        }
        Intent::SetQuery(query) => {
            state.query = query;
            state.notice = Notice::Ready;
        }
        Intent::SetImePreedit(preedit) => state.ime_preedit = preedit,
        Intent::CommitIme(text) => {
            state.query.push_str(&text);
            state.ime_preedit.clear();
            state.notice = Notice::Ready;
        }
        Intent::SelectCell(cell) => {
            if Cell::new(cell.row, cell.col).is_some() {
                state.selected = Some(cell);
                reveal_cell(state, cell);
                state.notice = Notice::Selected(cell);
            } else {
                state.notice = Notice::Error("cell is outside the grid".to_owned());
            }
        }
        Intent::SetViewport(viewport) => {
            state.viewport = viewport;
            let (x, y) = clamp_offset(state.viewport);
            state.viewport.offset_x = x;
            state.viewport.offset_y = y;
        }
        Intent::ScrollBy { x, y } => {
            state.viewport.offset_x += if x.is_finite() { x } else { 0.0 };
            state.viewport.offset_y += if y.is_finite() { y } else { 0.0 };
            let (x, y) = clamp_offset(state.viewport);
            state.viewport.offset_x = x;
            state.viewport.offset_y = y;
        }
        Intent::ZoomBy(delta) => {
            if delta.is_finite() {
                state.viewport.zoom = (state.viewport.zoom * delta).clamp(0.75, 4.0);
                let (x, y) = clamp_offset(state.viewport);
                state.viewport.offset_x = x;
                state.viewport.offset_y = y;
            }
        }
        Intent::SetFontScale(scale) => {
            if scale.is_finite() {
                state.font_scale = scale.clamp(0.75, 2.5);
            }
        }
        Intent::ToggleTheme => {
            state.theme = match state.theme {
                ThemeChoice::System => ThemeChoice::Light,
                ThemeChoice::Light => ThemeChoice::Dark,
                ThemeChoice::Dark => ThemeChoice::System,
            };
            state.system_theme_applied = false;
        }
        Intent::SetAccent(accent) => {
            state.accent_override = true;
            state.accent_application = None;
            return vec![Effect::ApplyAccent(accent)];
        }
        Intent::AccentApplied(Ok(application))
            if state.accent_override && application.source == AccentSource::Manual =>
        {
            state.accent = application.model_accent.channels();
            state.accent_application = Some(application);
        }
        Intent::AccentApplied(Ok(_)) => {
            // A stale/manual result must not overwrite a newer system-owned decision.
        }
        Intent::AccentApplied(Err(error)) if state.accent_override => {
            state.accent_application = None;
            state.notice = Notice::Error(error);
        }
        Intent::AccentApplied(Err(_)) => {
            // Ignore a stale manual failure after ownership returned to the system.
        }
        Intent::SystemThemeQueried(Ok(theme)) => {
            state.system_theme = Some(theme.clone());
            state.system_theme_applied = false;
            if state.theme == ThemeChoice::System {
                return vec![Effect::ApplySystemTheme(theme)];
            }
        }
        Intent::SystemThemeQueried(Err(error)) => {
            state.system_theme = None;
            state.system_theme_applied = false;
            state.notice = Notice::Error(error);
        }
        Intent::SystemThemeApplied(Ok(())) => {
            state.system_theme_applied =
                state.theme == ThemeChoice::System && state.system_theme.is_some();
        }
        Intent::SystemThemeApplied(Err(error)) => {
            state.system_theme_applied = false;
            state.notice = Notice::Error(error);
        }
        Intent::SystemAccentQueried(Ok(accent)) => {
            state.system_accent = Some(accent);
            state.accent_application = None;
            if !state.accent_override {
                return vec![Effect::ApplySystemAccent(accent)];
            }
        }
        Intent::SystemAccentQueried(Err(error)) => {
            state.system_accent = None;
            state.accent_application = None;
            state.notice = Notice::Error(error);
        }
        Intent::SystemAccentApplied(Ok(application))
            if !state.accent_override && application.source == AccentSource::System =>
        {
            state.accent = application.model_accent.channels();
            state.accent_application = Some(application);
        }
        Intent::SystemAccentApplied(Ok(_)) => {
            // Ignore a stale system result after a manual override or source mismatch.
        }
        Intent::SystemAccentApplied(Err(error)) if !state.accent_override => {
            state.accent_application = None;
            state.notice = Notice::Error(error);
        }
        Intent::SystemAccentApplied(Err(_)) => {
            // A late system failure must not erase a newer manual decision.
        }
        Intent::SystemDpiQueried(Ok(scale)) if scale.is_finite() && scale > 0.0 => {
            state.system_dpi_scale = Some(scale);
        }
        Intent::SystemDpiQueried(Ok(scale)) => {
            state.system_dpi_scale = None;
            state.notice = Notice::Error(format!("invalid native DPI scale: {scale}"));
        }
        Intent::SystemDpiQueried(Err(error)) => {
            state.system_dpi_scale = None;
            state.notice = Notice::Error(error);
        }
        Intent::SetRenderer(renderer) => state.renderer = renderer,
        Intent::CopyVisible => {
            let range = visible_range(state.viewport);
            let payload = clipboard_payload(state.locale, range);
            return vec![Effect::Copy(payload, range.cell_count())];
        }
        Intent::CopySucceeded(count) => state.notice = Notice::Copied(count),
        Intent::OpenFileDialog => {
            state.dialog = Some(DialogKind::File);
            return vec![Effect::OpenFileDialog];
        }
        Intent::FileDialogResult(Ok(Some(path))) => return vec![Effect::ReadFile(path)],
        Intent::FileDialogResult(Ok(None)) => {
            state.dialog = None;
            state.notice = Notice::Ready;
        }
        Intent::FileDialogResult(Err(error)) => {
            state.dialog = None;
            state.notice = Notice::Error(error);
        }
        Intent::DropFile(path) => return vec![Effect::ReadFile(path)],
        Intent::DropDocument(input) => match accept_document(input.clone()) {
            Ok(document) => {
                state.notice = Notice::DocumentLoaded(document.name.clone());
                state.document = Some(document);
                state.dialog = None;
            }
            Err(error) => state.notice = Notice::DocumentRejected(error),
        },
        Intent::DocumentError(error) => state.notice = Notice::DocumentRejected(error),
        Intent::HostError(error) => state.notice = Notice::Error(error),
        Intent::ExportSvg => {
            let svg = export_svg(state);
            return vec![Effect::ExportSvg(svg)];
        }
        Intent::ExportPng => {
            return vec![Effect::Capture(state.capture_request())];
        }
        Intent::OpenSecondWindow => {
            if !state.second_window {
                let Some(generation) = state.second_window_generation.checked_add(1) else {
                    state.notice =
                        Notice::Error("native second-window generation exhausted".to_owned());
                    return vec![Effect::None];
                };
                state.second_window_generation = generation;
                state.second_window = true;
                state.second_window_hwnd = None;
                return vec![Effect::OpenSecondWindow(generation)];
            }
        }
        Intent::CloseSecondWindow => {
            let generation = state.second_window_generation;
            state.second_window = false;
            state.second_window_hwnd = None;
            return vec![Effect::CloseSecondWindow(generation)];
        }
        Intent::SecondWindowOpened { generation, hwnd }
            if hwnd != 0 && state.second_window && generation == state.second_window_generation =>
        {
            match state.second_window_hwnd {
                None => state.second_window_hwnd = Some(hwnd),
                Some(current) if current == hwnd => {
                    // A duplicate acknowledgement for the same HWND is idempotent.
                }
                Some(current) => {
                    state.second_window = false;
                    state.second_window_hwnd = None;
                    state.notice = Notice::Error(format!(
                        "conflicting native second-window Opened HWND {hwnd} for generation {generation}; already acknowledged {current}"
                    ));
                    return vec![Effect::CloseSecondWindow(generation)];
                }
            }
        }
        Intent::SecondWindowOpened { .. } => {
            // A late or conflicting open acknowledgement must not resurrect or retarget a request.
        }
        Intent::SecondWindowClosed { generation, hwnd }
            if hwnd != 0
                && state.second_window
                && generation == state.second_window_generation
                && (state.second_window_hwnd.is_none()
                    || state.second_window_hwnd == Some(hwnd)) =>
        {
            state.second_window = false;
            state.second_window_hwnd = None;
        }
        Intent::SecondWindowClosed { .. } => {
            // Ignore duplicate, stale, invalid, or different-HWND close notifications.
        }
        Intent::SecondWindowFailed {
            generation,
            hwnd: _,
            error,
        } if generation != 0 && generation == state.second_window_generation => {
            // A current-generation failure remains visible after Close/Closed; only a newer
            // generation supersedes this worker, even when failure follows HWND acknowledgement.
            state.second_window = false;
            state.second_window_hwnd = None;
            state.notice = Notice::Error(error);
        }
        Intent::SecondWindowFailed { .. } => {
            // A stale or zero-generation failure must not overwrite a newer lifecycle.
        }
        Intent::OpenDialog(dialog) => state.dialog = Some(dialog),
        Intent::CloseDialog => state.dialog = None,
    }
    vec![Effect::None]
}

fn reveal_cell(state: &mut AppState, cell: Cell) {
    let range = visible_range(state.viewport);
    if range.contains(cell) {
        return;
    }
    let zoom = f64::from(state.viewport.zoom);
    state.viewport.offset_x = cell.col as f64 * COLUMN_WIDTH * zoom - state.viewport.width * 0.5;
    state.viewport.offset_y = cell.row as f64 * ROW_HEIGHT * zoom - state.viewport.height * 0.5;
    let (x, y) = clamp_offset(state.viewport);
    state.viewport.offset_x = x;
    state.viewport.offset_y = y;
}

pub fn cell_value(row: u64, col: u64) -> u64 {
    (row.saturating_mul(GRID_COLS).saturating_add(col) % 100_000) + 1
}

pub fn format_integer(value: u64, locale: Locale) -> String {
    let digits = value.to_string();
    let separator = match locale {
        Locale::Id => '.',
        Locale::En => ',',
    };
    let mut output = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, character) in digits.chars().enumerate() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            output.push(separator);
        }
        output.push(character);
    }
    output
}

pub fn cell_text(cell: Cell, locale: Locale) -> String {
    format_integer(cell_value(cell.row, cell.col), locale)
}

fn push_html_escaped(output: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(character),
        }
    }
}

fn xml_escape(value: &str) -> String {
    let mut output = String::new();
    push_html_escaped(&mut output, value);
    output
}

/// TSV and HTML represent the same bounded visible range, not the whole logical grid.
pub fn clipboard_payload(locale: Locale, range: GridRange) -> ClipboardPayload {
    let mut text = String::from("row");
    let mut html = String::from("<table><thead><tr><th>row</th>");
    for col in range.first_col..range.end_col {
        let heading = format!("C{}", col + 1);
        text.push('\t');
        text.push_str(&heading);
        html.push_str("<th>");
        html.push_str(&heading);
        html.push_str("</th>");
    }
    text.push('\n');
    html.push_str("</tr></thead><tbody>");
    for row in range.first_row..range.end_row {
        text.push_str(&(row + 1).to_string());
        html.push_str("<tr><th>");
        html.push_str(&(row + 1).to_string());
        html.push_str("</th>");
        for col in range.first_col..range.end_col {
            let value = cell_text(Cell { row, col }, locale);
            text.push('\t');
            text.push_str(&value);
            html.push_str("<td>");
            html.push_str(&value);
            html.push_str("</td>");
        }
        text.push('\n');
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table>");
    ClipboardPayload { text, html }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartPoint {
    pub x: f64,
    pub y: f64,
}

/// Deterministic normalized samples; the caller decides how many points to submit to the GPU.
pub fn chart_point(index: usize, count: usize) -> ChartPoint {
    if count == 0 {
        return ChartPoint { x: 0.0, y: 0.0 };
    }
    let x = index as f64 / count.saturating_sub(1).max(1) as f64;
    let phase = x * 18.0;
    let y = (0.5 + 0.28 * (phase).sin() + 0.12 * (phase * 2.7).cos()).clamp(0.0, 1.0);
    ChartPoint { x, y }
}

pub fn chart_points(count: usize) -> Vec<ChartPoint> {
    (0..count).map(|index| chart_point(index, count)).collect()
}

/// A small, real SVG vector artifact with a cubic Bezier and a polyline chart.
pub fn export_svg(state: &AppState) -> String {
    let range = visible_range(state.viewport);
    let mut points = String::new();
    for (index, point) in chart_points(CHART_POINTS).iter().enumerate() {
        if index != 0 {
            points.push(' ');
        }
        points.push_str(&format!(
            "{:.3},{:.3}",
            20.0 + point.x * 760.0,
            20.0 + (1.0 - point.y) * 180.0
        ));
    }
    let selected = state.selected.map_or_else(
        || "-".to_owned(),
        |cell| format!("R{}C{}", cell.row + 1, cell.col + 1),
    );
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"240\" viewBox=\"0 0 800 240\"><rect width=\"800\" height=\"240\" fill=\"white\"/><path d=\"M 20 220 C 180 20, 580 20, 780 220\" fill=\"none\" stroke=\"#2376ab\" stroke-width=\"3\"/><polyline points=\"{points}\" fill=\"none\" stroke=\"#c43d4b\" stroke-width=\"1\"/><text x=\"20\" y=\"235\" font-family=\"monospace\" font-size=\"12\">{selected} · {range:?} · {query}</text></svg>",
        points = points,
        selected = xml_escape(&selected),
        range = range,
        query = xml_escape(&state.query),
    )
}

pub fn tr(locale: Locale, key: &'static str) -> &'static str {
    match (locale, key) {
        (Locale::Id, "title") => "Nalar — prototipe A-009",
        (Locale::En, "title") => "Nalar — A-009 prototype",
        (Locale::Id, "language") => "Bahasa",
        (Locale::En, "language") => "Language",
        (Locale::Id, "search") => "Cari data",
        (Locale::En, "search") => "Search data",
        (Locale::Id, "copy") => "Salin TSV + HTML",
        (Locale::En, "copy") => "Copy TSV + HTML",
        (Locale::Id, "open") => "Buka berkas",
        (Locale::En, "open") => "Open file",
        (Locale::Id, "svg") => "Ekspor SVG",
        (Locale::En, "svg") => "Export SVG",
        (Locale::Id, "png") => "Ambil PNG",
        (Locale::En, "png") => "Capture PNG",
        (Locale::Id, "theme") => "Tampilan",
        (Locale::En, "theme") => "Theme",
        (Locale::Id, "font") => "Skala fon",
        (Locale::En, "font") => "Font scale",
        (Locale::Id, "renderer") => "Renderer",
        (Locale::En, "renderer") => "Renderer",
        (Locale::Id, "second") => "Jendela kedua",
        (Locale::En, "second") => "Second window",
        (Locale::Id, "about") => "Tentang",
        (Locale::En, "about") => "About",
        (Locale::Id, "grid") => "Grid virtual 1.000.000 × 50",
        (Locale::En, "grid") => "Virtual grid 1,000,000 × 50",
        (Locale::Id, "chart") => "Grafik 5.000 titik",
        (Locale::En, "chart") => "5,000-point chart",
        (Locale::Id, "ready") => "Siap; bukti sintetis bukan bukti perangkat keras.",
        (Locale::En, "ready") => "Ready; synthetic evidence is not hardware evidence.",
        (Locale::Id, "selected") => "Sel dipilih",
        (Locale::En, "selected") => "Selected cell",
        (Locale::Id, "copied") => "Sel disalin",
        (Locale::En, "copied") => "Cells copied",
        (Locale::Id, "loaded") => "Berkas dimuat",
        (Locale::En, "loaded") => "File loaded",
        (Locale::Id, "rejected") => "Berkas ditolak",
        (Locale::En, "rejected") => "File rejected",
        (Locale::Id, "exported") => "Artefak diminta",
        (Locale::En, "exported") => "Artifact requested",
        (Locale::Id, "unavailable") => "Layanan host belum tersedia",
        (Locale::En, "unavailable") => "Host service is not available yet",
        (Locale::Id, "error") => "Kesalahan",
        (Locale::En, "error") => "Error",
        (_, other) => other,
    }
}

pub fn notice_text(state: &AppState) -> String {
    match &state.notice {
        Notice::Ready => tr(state.locale, "ready").to_owned(),
        Notice::Selected(cell) => format!(
            "{} R{}C{}: {}",
            tr(state.locale, "selected"),
            cell.row + 1,
            cell.col + 1,
            cell_text(*cell, state.locale)
        ),
        Notice::Copied(count) => format!("{} {count}", tr(state.locale, "copied")),
        Notice::DocumentLoaded(name) => format!("{} {name}", tr(state.locale, "loaded")),
        Notice::DocumentRejected(error) => format!("{} {error}", tr(state.locale, "rejected")),
        Notice::Artifact(message) => format!("{} {message}", tr(state.locale, "exported")),
        Notice::HostUnavailable(service) => {
            format!("{} {service}", tr(state.locale, "unavailable"))
        }
        Notice::Error(error) => format!("{} {error}", tr(state.locale, "error")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_grid_is_large_but_visible_range_is_bounded() {
        let range = visible_range(GridViewport::default());
        assert_eq!(GRID_ROWS * GRID_COLS, 50_000_000);
        assert!(range.complete);
        assert!(range.cell_count() <= MAX_VISIBLE_ROWS * GRID_COLS);
        assert_eq!(range.first_row, 0);
        assert_eq!(range.first_col, 0);
    }

    #[test]
    fn last_cell_is_addressable_without_allocating_the_grid() {
        let viewport = GridViewport {
            offset_x: f64::MAX,
            offset_y: f64::MAX,
            width: 900.0,
            height: 520.0,
            zoom: 1.0,
        };
        let (x, y) = clamp_offset(viewport);
        let range = visible_range(GridViewport {
            offset_x: x,
            offset_y: y,
            ..viewport
        });
        assert!(range.end_row <= GRID_ROWS);
        assert!(range.end_col <= GRID_COLS);
        assert!(Cell::new(GRID_ROWS - 1, GRID_COLS - 1).is_some());
        assert!(Cell::new(GRID_ROWS, 0).is_none());
    }

    #[test]
    fn locale_changes_grouping_and_clipboard_has_both_formats() {
        assert_eq!(format_integer(1_234_567, Locale::Id), "1.234.567");
        assert_eq!(format_integer(1_234_567, Locale::En), "1,234,567");
        let payload = clipboard_payload(
            Locale::En,
            GridRange {
                first_row: 0,
                end_row: 2,
                first_col: 0,
                end_col: 2,
                complete: true,
            },
        );
        assert!(payload.text.contains("row\tC1\tC2\n"));
        assert!(payload.html.starts_with("<table>"));
        assert!(payload.html.contains("<td>1</td>"));
    }

    #[test]
    fn reducer_keeps_host_effects_explicit() {
        let mut state = AppState::default();
        let effects = reduce(&mut state, Intent::CopyVisible);
        assert!(matches!(effects.as_slice(), [Effect::Copy(..)]));
        assert_eq!(state.notice, Notice::Ready, "copy is only requested");
        let effects = reduce(&mut state, Intent::ExportPng);
        assert!(matches!(effects.as_slice(), [Effect::Capture(_)]));
        assert_eq!(state.notice, Notice::Ready, "PNG is only requested");
        let path = PathBuf::from("dropped.txt");
        let effects = reduce(&mut state, Intent::DropFile(path.clone()));
        assert_eq!(effects, vec![Effect::ReadFile(path)]);
        assert_eq!(state.revision, 3);
        reduce(&mut state, Intent::CopySucceeded(7));
        assert_eq!(state.notice, Notice::Copied(7));
    }

    #[test]
    fn system_queries_are_not_applied_before_host_results() {
        let mut state = AppState::default();
        let effects = reduce(
            &mut state,
            Intent::SystemThemeQueried(Ok(SystemTheme::Dark)),
        );
        assert!(matches!(
            effects.as_slice(),
            [Effect::ApplySystemTheme(SystemTheme::Dark)]
        ));
        assert!(!state.system_theme_applied);
        reduce(&mut state, Intent::SystemThemeApplied(Ok(())));
        assert!(state.system_theme_applied);

        let candidate = Rgba::rgb(1, 2, 3);
        let effects = reduce(&mut state, Intent::SystemAccentQueried(Ok(candidate)));
        assert_eq!(effects, vec![Effect::ApplySystemAccent(candidate)]);
        assert!(state.accent_application.is_none());
        let application = AccentApplication {
            source: AccentSource::System,
            selection_background: candidate,
            selection_foreground: Rgba::rgb(255, 255, 255),
            hyperlink: candidate,
            model_accent: candidate,
            candidate_used: true,
            contrast_theme: false,
            fallback: None,
            message: "test host result".to_owned(),
        };
        reduce(
            &mut state,
            Intent::SystemAccentApplied(Ok(application.clone())),
        );
        assert_eq!(state.accent, candidate.channels());
        assert_eq!(state.accent_application, Some(application));
        reduce(&mut state, Intent::SystemDpiQueried(Ok(1.25)));
        assert_eq!(state.system_dpi_scale, Some(1.25));
    }

    #[test]
    fn manual_accent_waits_for_the_verified_host_decision() {
        let mut state = AppState::default();
        let previous = state.accent;
        let candidate = [255, 255, 255];
        let effects = reduce(&mut state, Intent::SetAccent(candidate));
        assert_eq!(effects, vec![Effect::ApplyAccent(candidate)]);
        assert_eq!(state.accent, previous, "candidate is not applied early");
        assert!(state.accent_override);
        assert!(state.accent_application.is_none());

        let application = AccentApplication {
            source: AccentSource::Manual,
            selection_background: crate::system::FALLBACK_ACCENT,
            selection_foreground: Rgba::rgb(255, 255, 255),
            hyperlink: crate::system::FALLBACK_ACCENT,
            model_accent: crate::system::FALLBACK_ACCENT,
            candidate_used: false,
            contrast_theme: false,
            fallback: Some(crate::system::AccentFallback {
                reason: crate::system::AccentFallbackReason::InsufficientContrast,
                details: "manual candidate rejected".to_owned(),
            }),
            message: "manual fallback".to_owned(),
        };
        let mut wrong_source = application.clone();
        wrong_source.source = AccentSource::System;
        reduce(&mut state, Intent::AccentApplied(Ok(wrong_source)));
        assert_eq!(state.accent, previous);
        assert!(state.accent_application.is_none());

        reduce(&mut state, Intent::AccentApplied(Ok(application.clone())));
        assert_eq!(state.accent, crate::system::FALLBACK_ACCENT.channels());
        assert_eq!(state.accent_application, Some(application));

        let stale_system = AccentApplication {
            source: AccentSource::System,
            model_accent: Rgba::rgb(1, 2, 3),
            ..state.accent_application.clone().expect("manual decision")
        };
        reduce(&mut state, Intent::SystemAccentApplied(Ok(stale_system)));
        assert_eq!(state.accent, crate::system::FALLBACK_ACCENT.channels());
    }

    #[test]
    fn invalid_system_results_fail_closed() {
        let mut state = AppState::default();
        reduce(
            &mut state,
            Intent::SystemThemeQueried(Err("theme unavailable".to_owned())),
        );
        assert_eq!(state.system_theme, None);
        assert!(!state.system_theme_applied);
        reduce(&mut state, Intent::SystemDpiQueried(Ok(0.0)));
        assert_eq!(state.system_dpi_scale, None);
        assert!(matches!(state.notice, Notice::Error(_)));
    }

    #[test]
    fn document_input_is_bounded_and_utf8_checked() {
        let mut state = AppState::default();
        reduce(
            &mut state,
            Intent::DropDocument(DocumentInput {
                name: "x.txt".into(),
                bytes: b"hello".to_vec(),
            }),
        );
        assert_eq!(
            state
                .document
                .as_ref()
                .map(|document| document.text.as_str()),
            Some("hello")
        );
        assert_eq!(state.capture_request().document, state.document);
        reduce(
            &mut state,
            Intent::DropDocument(DocumentInput {
                name: "x.bin".into(),
                bytes: vec![0xff],
            }),
        );
        assert!(matches!(state.notice, Notice::DocumentRejected(_)));
    }

    #[test]
    fn second_window_events_are_bound_to_the_acknowledged_hwnd() {
        let mut state = AppState::default();
        assert_eq!(
            reduce(&mut state, Intent::OpenSecondWindow),
            vec![Effect::OpenSecondWindow(1)]
        );
        assert!(state.second_window);
        assert_eq!(state.second_window_generation, 1);
        assert_eq!(state.second_window_hwnd, None);
        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 41,
            },
        );
        assert_eq!(state.second_window_hwnd, Some(41));
        reduce(
            &mut state,
            Intent::SecondWindowClosed {
                generation: 1,
                hwnd: 99,
            },
        );
        assert!(state.second_window);
        assert_eq!(state.second_window_hwnd, Some(41));
        reduce(
            &mut state,
            Intent::SecondWindowClosed {
                generation: 1,
                hwnd: 41,
            },
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_hwnd, None);

        assert_eq!(
            reduce(&mut state, Intent::OpenSecondWindow),
            vec![Effect::OpenSecondWindow(2)]
        );
        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 2,
                hwnd: 42,
            },
        );
        assert_eq!(
            reduce(&mut state, Intent::CloseSecondWindow),
            vec![Effect::CloseSecondWindow(2)]
        );
        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 43,
            },
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_hwnd, None);
        reduce(
            &mut state,
            Intent::SecondWindowFailed {
                generation: 2,
                hwnd: 42,
                error: "late failure after close".to_owned(),
            },
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_hwnd, None);
    }

    #[test]
    fn second_window_stale_worker_events_cannot_retarget_a_reopen() {
        let mut state = AppState::default();
        reduce(&mut state, Intent::OpenSecondWindow);
        reduce(&mut state, Intent::CloseSecondWindow);
        reduce(&mut state, Intent::OpenSecondWindow);
        assert_eq!(state.second_window_generation, 2);
        assert!(state.second_window);
        assert_eq!(state.second_window_hwnd, None);

        for intent in [
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 41,
            },
            Intent::SecondWindowFailed {
                generation: 1,
                hwnd: 0,
                error: "stale pre-HWND failure".to_owned(),
            },
            Intent::SecondWindowFailed {
                generation: 1,
                hwnd: 41,
                error: "stale post-HWND failure".to_owned(),
            },
            Intent::SecondWindowClosed {
                generation: 1,
                hwnd: 41,
            },
        ] {
            reduce(&mut state, intent);
            assert!(state.second_window);
            assert_eq!(state.second_window_hwnd, None);
        }

        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 2,
                hwnd: 42,
            },
        );
        for intent in [
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 43,
            },
            Intent::SecondWindowClosed {
                generation: 1,
                hwnd: 41,
            },
            Intent::SecondWindowFailed {
                generation: 1,
                hwnd: 41,
                error: "stale acknowledged failure".to_owned(),
            },
        ] {
            reduce(&mut state, intent);
            assert!(state.second_window);
            assert_eq!(state.second_window_hwnd, Some(42));
        }
    }

    #[test]
    fn second_window_current_failure_is_accepted_before_or_after_hwnd_ack() {
        for hwnd in [0, 41] {
            let mut state = AppState::default();
            reduce(&mut state, Intent::OpenSecondWindow);
            reduce(
                &mut state,
                Intent::SecondWindowFailed {
                    generation: 1,
                    hwnd,
                    error: format!("current failure with HWND {hwnd}"),
                },
            );
            assert!(!state.second_window);
            assert_eq!(state.second_window_hwnd, None);
            assert!(matches!(state.notice, Notice::Error(_)));
        }

        let mut state = AppState::default();
        reduce(&mut state, Intent::OpenSecondWindow);
        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 41,
            },
        );
        reduce(
            &mut state,
            Intent::SecondWindowFailed {
                generation: 1,
                hwnd: 0,
                error: "current worker failed after acknowledgement".to_owned(),
            },
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_hwnd, None);
    }

    #[test]
    fn second_window_current_failure_survives_close_but_not_reopen() {
        fn assert_current_failure_visible(close: Intent) {
            let mut state = AppState::default();
            reduce(&mut state, Intent::OpenSecondWindow);
            reduce(&mut state, close);
            assert!(!state.second_window);

            reduce(
                &mut state,
                Intent::SecondWindowFailed {
                    generation: 1,
                    hwnd: 41,
                    error: "native message loop exited with 1".to_owned(),
                },
            );
            assert!(matches!(
                &state.notice,
                Notice::Error(message) if message == "native message loop exited with 1"
            ));

            reduce(&mut state, Intent::OpenSecondWindow);
            assert!(state.second_window);
            assert_eq!(state.second_window_generation, 2);
            state.notice = Notice::Ready;
            reduce(
                &mut state,
                Intent::SecondWindowFailed {
                    generation: 1,
                    hwnd: 41,
                    error: "stale failure after reopen".to_owned(),
                },
            );
            assert!(matches!(state.notice, Notice::Ready));
            assert!(state.second_window);
            assert_eq!(state.second_window_hwnd, None);
        }

        assert_current_failure_visible(Intent::CloseSecondWindow);
        assert_current_failure_visible(Intent::SecondWindowClosed {
            generation: 1,
            hwnd: 41,
        });

        let mut state = AppState::default();
        reduce(
            &mut state,
            Intent::SecondWindowFailed {
                generation: 0,
                hwnd: 0,
                error: "zero generation is invalid".to_owned(),
            },
        );
        assert!(matches!(state.notice, Notice::Ready));
        assert_eq!(state.second_window_generation, 0);
    }

    #[test]
    fn second_window_close_and_conflicting_ack_fail_closed() {
        let mut state = AppState::default();
        reduce(&mut state, Intent::OpenSecondWindow);
        reduce(
            &mut state,
            Intent::SecondWindowClosed {
                generation: 1,
                hwnd: 41,
            },
        );
        assert!(!state.second_window);
        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 41,
            },
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_hwnd, None);

        let mut state = AppState::default();
        reduce(&mut state, Intent::OpenSecondWindow);
        reduce(
            &mut state,
            Intent::SecondWindowOpened {
                generation: 1,
                hwnd: 41,
            },
        );
        assert_eq!(
            reduce(
                &mut state,
                Intent::SecondWindowOpened {
                    generation: 1,
                    hwnd: 42,
                },
            ),
            vec![Effect::CloseSecondWindow(1)]
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_hwnd, None);
        assert!(matches!(state.notice, Notice::Error(_)));
    }

    #[test]
    fn second_window_generation_exhaustion_does_not_reuse_identity() {
        let mut state = AppState {
            second_window_generation: u64::MAX,
            ..AppState::default()
        };
        assert_eq!(
            reduce(&mut state, Intent::OpenSecondWindow),
            vec![Effect::None]
        );
        assert!(!state.second_window);
        assert_eq!(state.second_window_generation, u64::MAX);
        assert_eq!(state.second_window_hwnd, None);
        assert!(matches!(state.notice, Notice::Error(_)));
    }

    #[test]
    fn chart_has_requested_sample_count_and_svg_has_vector_path() {
        assert_eq!(chart_points(CHART_POINTS).len(), 5_000);
        let svg = export_svg(&AppState::default());
        assert!(svg.contains("<path"));
        assert!(svg.contains("C 180 20"));
        assert!(svg.contains("<polyline"));
    }
}
