//! Host boundary and fail-closed worker for prototype I/O and artifacts.
//!
//! `EframeHost` intentionally reports emulated and unavailable capabilities separately. In
//! particular, egui's non-Windows text clipboard is not an HTML clipboard, and `set_zoom_factor`
//! is not a PerMonitorV2 implementation.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

#[cfg(not(target_os = "windows"))]
use egui::OutputCommand;
use egui::{Color32, Stroke, Theme, ThemePreference, ViewportId};
use nalar_graphics::RasterImage;
use nalar_graphics::encode::{decode_nalar_png, encode_png};
use sha2::{Digest, Sha256};

#[cfg(target_os = "windows")]
use crate::model::Locale;
use crate::model::{
    AdapterRecord, CaptureRequest, ClipboardPayload, DocumentInput, MAX_DOCUMENT_BYTES, ThemeChoice,
};
use crate::system::{
    AccentApplication, AccentFallback, AccentFallbackReason, AccentSource, FALLBACK_ACCENT, Rgba,
    StyleRoleSnapshot, SystemEvidence, SystemTheme, WidgetRoleSnapshot, WindowId, best_foreground,
    contrast_ratio,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostError {
    pub message: String,
}

impl HostError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostCapability {
    Native,
    Emulated,
    Partial,
    Unavailable,
    Requested,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostReport {
    pub capability: HostCapability,
    pub message: String,
}

impl HostReport {
    fn new(capability: HostCapability, message: impl Into<String>) -> Self {
        Self {
            capability,
            message: message.into(),
        }
    }
}

/// Operations which must not be hidden inside the pure reducer or widget code.
pub trait HostServices {
    fn copy_clipboard(
        &mut self,
        payload: ClipboardPayload,
        revision: u64,
    ) -> Result<HostReport, HostError>;
    fn open_file_dialog(&mut self) -> Result<Option<PathBuf>, HostError>;
    /// Queues file I/O and returns its result later through `HostEvent::DocumentRead`.
    fn read_file(&mut self, path: &Path) -> Result<HostReport, HostError>;
    fn system_theme(&mut self) -> Result<SystemTheme, HostError>;
    fn accent_color(&mut self) -> Result<Rgba, HostError>;
    fn dpi_scale_for(&mut self, window: WindowId) -> Result<f32, HostError>;
    fn apply_theme(&mut self, theme: ThemeChoice) -> Result<HostReport, HostError>;
    fn apply_system_theme(&mut self, theme: SystemTheme) -> Result<HostReport, HostError>;
    /// Returns the actual application decision so the reducer never assumes a candidate was used.
    fn apply_accent(&mut self, accent: [u8; 3]) -> Result<AccentApplication, HostError>;
    fn apply_system_accent(&mut self, accent: Rgba) -> Result<AccentApplication, HostError>;
    fn apply_font_scale(&mut self, scale: f32) -> Result<HostReport, HostError>;
    fn export_svg(&mut self, svg: String, revision: u64) -> Result<HostReport, HostError>;
    fn capture(&mut self, request: CaptureRequest) -> Result<HostReport, HostError>;
}

#[derive(Debug)]
enum HostJob {
    Svg {
        svg: String,
        revision: u64,
    },
    Adapter {
        records: Vec<AdapterRecord>,
    },
    Png {
        image: Arc<egui::ColorImage>,
        request: CaptureRequest,
    },
    ReadDocument {
        path: PathBuf,
    },
    #[cfg(target_os = "windows")]
    ClipboardEvidence {
        evidence: crate::native_clipboard::ClipboardEvidence,
        payload: ClipboardPayload,
        revision: u64,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostEvent {
    ArtifactWritten {
        kind: String,
        path: PathBuf,
        sha256: String,
        revision: u64,
    },
    /// Emitted only after the PNG, its metadata, and the optional system snapshot are all written.
    CaptureWritten {
        revision: u64,
        png_path: PathBuf,
        png_sha256: String,
        metadata_path: PathBuf,
        system_path: Option<PathBuf>,
        system_sha256: Option<String>,
    },
    ArtifactFailed {
        revision: u64,
        error: String,
    },
    DocumentRead {
        result: Result<DocumentInput, String>,
    },
    SecondWindowOpened {
        generation: u64,
        hwnd: usize,
        process_id: u32,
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
}

/// The native host delegates windowing and rendering to eframe. Windows file dialog and clipboard
/// publication have small native adapters; other targets retain explicitly unavailable/partial paths.
pub struct EframeHost {
    ctx: egui::Context,
    job_tx: Sender<HostJob>,
    event_tx: Sender<HostEvent>,
    #[cfg(target_os = "windows")]
    native_owner: Option<Result<usize, String>>,
    #[cfg(target_os = "windows")]
    record_clipboard_evidence: bool,
    #[cfg(target_os = "windows")]
    second_window: Option<crate::native_second_window::NativeSecondWindow>,
    active_system_theme: Option<SystemTheme>,
    pub second_viewport_id: ViewportId,
}

impl EframeHost {
    pub fn new(
        ctx: egui::Context,
        output_dir: PathBuf,
    ) -> Result<(Self, Receiver<HostEvent>), HostError> {
        let (job_tx, job_rx) = channel::<HostJob>();
        let (event_tx, event_rx) = channel::<HostEvent>();
        let worker_events = event_tx.clone();
        let worker_ctx = ctx.clone();
        thread::Builder::new()
            .name("nalar-host-worker".to_owned())
            .spawn(move || host_worker(output_dir, job_rx, worker_events, worker_ctx))
            .map_err(|error| HostError::new(format!("cannot start host worker: {error}")))?;
        Ok((
            Self {
                ctx,
                job_tx,
                event_tx,
                #[cfg(target_os = "windows")]
                native_owner: None,
                #[cfg(target_os = "windows")]
                record_clipboard_evidence: false,
                #[cfg(target_os = "windows")]
                second_window: None,
                active_system_theme: None,
                second_viewport_id: ViewportId::from_hash_of("nalar-prototype-second-window"),
            },
            event_rx,
        ))
    }

    pub fn context(&self) -> &egui::Context {
        &self.ctx
    }

    pub fn report_adapters(&self, records: Vec<AdapterRecord>) -> Result<(), HostError> {
        self.job_tx
            .send(HostJob::Adapter { records })
            .map_err(|_| HostError::new("host worker is not running"))
    }

    #[cfg(target_os = "windows")]
    pub fn set_native_owner(&mut self, owner: Result<usize, String>) {
        self.native_owner = Some(owner);
    }

    #[cfg(target_os = "windows")]
    fn require_native_owner(&self) -> Result<usize, HostError> {
        match self.native_owner.as_ref() {
            Some(Ok(owner)) => Ok(*owner),
            Some(Err(error)) => Err(HostError::new(error.clone())),
            None => Err(HostError::new("native owner HWND is unavailable")),
        }
    }

    #[cfg(target_os = "windows")]
    pub fn set_clipboard_evidence(&mut self, enabled: bool) {
        self.record_clipboard_evidence = enabled;
    }

    #[cfg(target_os = "windows")]
    pub fn open_second_window(
        &mut self,
        locale: Locale,
        generation: u64,
    ) -> Result<HostReport, HostError> {
        if generation == 0 {
            return Err(HostError::new(
                "native second-window generation zero is invalid",
            ));
        }
        if let Some(current) = self.second_window.as_ref() {
            if current.generation() == generation {
                return Ok(HostReport::new(
                    HostCapability::Requested,
                    "native second window was already requested; no duplicate worker was started",
                ));
            }
            let previous = current.generation();
            current.close().map_err(|error| {
                HostError::new(format!(
                    "cannot replace native second-window generation {previous} with {generation}: {error}"
                ))
            })?;
            self.second_window = None;
        }
        let window = crate::native_second_window::NativeSecondWindow::spawn(
            self.event_tx.clone(),
            locale,
            self.ctx.clone(),
            generation,
        )
        .map_err(HostError::new)?;
        self.second_window = Some(window);
        Ok(HostReport::new(
            HostCapability::Requested,
            format!(
                "native Win32 second-window generation {generation} requested in this process; Opened event and UIA readback are still required"
            ),
        ))
    }

    #[cfg(target_os = "windows")]
    pub fn close_second_window(&mut self, generation: u64) -> Result<HostReport, HostError> {
        let Some(current) = self.second_window.as_ref() else {
            return Ok(HostReport::new(
                HostCapability::Requested,
                "native second-window close had no registered worker; no-op",
            ));
        };
        if current.generation() != generation {
            return Ok(HostReport::new(
                HostCapability::Requested,
                format!(
                    "stale native second-window close generation {generation} ignored; registered generation {} was not changed",
                    current.generation()
                ),
            ));
        }
        let result = current.close();
        if result.is_ok() {
            self.second_window = None;
        }
        result.map_err(HostError::new)?;
        Ok(HostReport::new(
            HostCapability::Requested,
            format!(
                "native second-window generation {generation} close requested; Closed event and HWND destruction are still required"
            ),
        ))
    }

    #[cfg(target_os = "windows")]
    fn note_second_window_finished(&mut self, generation: u64) {
        if self
            .second_window
            .as_ref()
            .is_some_and(|window| window.generation() == generation)
        {
            // Dropping the matching handle requests cleanup but cannot detach a newer worker.
            self.second_window = None;
        }
    }

    #[cfg(target_os = "windows")]
    pub fn note_second_window_closed(&mut self, generation: u64) {
        self.note_second_window_finished(generation);
    }

    #[cfg(target_os = "windows")]
    pub fn note_second_window_failed(&mut self, generation: u64) {
        self.note_second_window_finished(generation);
    }

    fn accent_application(&self, candidate: Rgba, source: AccentSource) -> AccentApplication {
        let source_name = source.as_str();
        let visuals = self.ctx.global_style().visuals.clone();
        if let Some(SystemTheme::HighContrast(colors)) = &self.active_system_theme {
            return AccentApplication {
                source,
                selection_background: colors.highlight,
                selection_foreground: colors.highlight_text,
                hyperlink: colors.hotlight,
                model_accent: colors.highlight,
                candidate_used: false,
                contrast_theme: true,
                fallback: Some(AccentFallback {
                    reason: AccentFallbackReason::ContrastTheme,
                    details:
                        "Windows highlight/highlight-text and hotlight roles were retained as complete pairs; the candidate was not mixed into a contrast theme. Realized state-matrix validation has not run."
                            .to_owned(),
                }),
                message: format!(
                    "{source_name} accent candidate was not mixed into Windows contrast-theme pairs; full contrast-state validation and live delivery remain unverified"
                ),
            };
        }

        let fallback_visuals = if visuals.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let panel = color32_to_rgba(visuals.panel_fill);
        let foreground = best_foreground(candidate);
        let text_contrast = contrast_ratio(candidate, foreground);
        let surface_contrast = contrast_ratio(candidate, panel);
        // The surface check is deliberately 4.5:1 because the same candidate is also used for
        // hyperlink text. This conservative probe does not claim the complete design-system ramp.
        let alpha_valid = candidate.a == 255;
        let text_valid = text_contrast >= 4.5;
        let surface_valid = surface_contrast >= 4.5;
        let candidate_used = alpha_valid && text_valid && surface_valid;
        let fallback = if candidate_used {
            None
        } else {
            let failure_count = [!alpha_valid, !text_valid, !surface_valid]
                .into_iter()
                .filter(|failed| *failed)
                .count();
            let reason = if failure_count > 1 {
                AccentFallbackReason::MultipleChecks
            } else if !alpha_valid {
                AccentFallbackReason::InvalidAlpha
            } else {
                AccentFallbackReason::InsufficientContrast
            };
            Some(AccentFallback {
                reason,
                details: format!(
                    "candidate alpha={} (required 255), text contrast={text_contrast:.6}:1 (required 4.5), panel-surface contrast={surface_contrast:.6}:1 (required 4.5 for this probe); failed checks={failure_count}. Fallback covers only the implemented selection/hyperlink/model probe, not the complete §6.3 role/state ramp.",
                    candidate.a
                ),
            })
        };
        if candidate_used {
            AccentApplication {
                source,
                selection_background: candidate,
                selection_foreground: foreground,
                hyperlink: candidate,
                model_accent: candidate,
                candidate_used: true,
                contrast_theme: false,
                fallback: None,
                message: format!(
                    "{source_name} accent candidate applied to prototype selection/hyperlink/model roles after conservative checks (text {text_contrast:.2}:1, surface {surface_contrast:.2}:1); full role/state matrix and live delivery remain unverified"
                ),
            }
        } else {
            AccentApplication {
                source,
                selection_background: color32_to_rgba(fallback_visuals.selection.bg_fill),
                selection_foreground: color32_to_rgba(fallback_visuals.selection.stroke.color),
                hyperlink: color32_to_rgba(fallback_visuals.hyperlink_color),
                model_accent: FALLBACK_ACCENT,
                candidate_used: false,
                contrast_theme: false,
                fallback,
                message: format!(
                    "{source_name} accent candidate rejected by conservative prototype checks (alpha {}, text {text_contrast:.2}:1, surface {surface_contrast:.2}:1); egui fallback selection/hyperlink and fixed model accent used; complete fallback ramp remains unverified",
                    candidate.a
                ),
            }
        }
    }

    fn apply_accent_application(&self, application: &AccentApplication) -> Result<(), HostError> {
        for theme in [Theme::Dark, Theme::Light] {
            let mut expected = self.ctx.style_of(theme).visuals.clone();
            apply_accent_to_visuals(&mut expected, application);
            self.ctx.set_visuals_of(theme, expected.clone());
            let observed = self.ctx.style_of(theme).visuals.clone();
            if observed != expected {
                return Err(HostError::new(format!(
                    "accent readback mismatch for {theme:?}: expected {expected:?}, observed {observed:?}"
                )));
            }
        }
        Ok(())
    }
}

impl HostServices for EframeHost {
    fn copy_clipboard(
        &mut self,
        payload: ClipboardPayload,
        revision: u64,
    ) -> Result<HostReport, HostError> {
        #[cfg(target_os = "windows")]
        {
            let owner = self.require_native_owner()?;
            let evidence =
                crate::native_clipboard::copy(owner, &payload).map_err(HostError::new)?;
            if self.record_clipboard_evidence {
                self.job_tx
                    .send(HostJob::ClipboardEvidence {
                        evidence: evidence.clone(),
                        payload,
                        revision,
                    })
                    .map_err(|_| HostError::new("host worker is not running"))?;
            }
            Ok(HostReport::new(
                HostCapability::Native,
                format!(
                    "Win32 CF_UNICODETEXT ({} bytes) and CF_HTML ({} bytes, format {}) published and read back exactly",
                    evidence.text_bytes, evidence.html_bytes, evidence.html_format
                ),
            ))
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = revision;
            // egui 0.38.1 has CopyText and CopyImage commands, but no HTML clipboard command.
            self.ctx.output_mut(|output| {
                output.commands.push(OutputCommand::CopyText(payload.text));
            });
            Ok(HostReport::new(
                HostCapability::Partial,
                "text clipboard requested through egui; HTML clipboard is unavailable in eframe 0.38.1",
            ))
        }
    }

    fn open_file_dialog(&mut self) -> Result<Option<PathBuf>, HostError> {
        #[cfg(target_os = "windows")]
        {
            let owner = self.require_native_owner()?;
            crate::native_dialog::open_file(owner).map_err(HostError::new)
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(HostError::new(
                "native file dialog is not implemented by this eframe-only host",
            ))
        }
    }

    fn read_file(&mut self, path: &Path) -> Result<HostReport, HostError> {
        let path = path.to_path_buf();
        self.job_tx
            .send(HostJob::ReadDocument { path: path.clone() })
            .map_err(|_| HostError::new("host worker is not running"))?;
        Ok(HostReport::new(
            HostCapability::Requested,
            format!(
                "document read queued to the host worker: {}",
                path.display()
            ),
        ))
    }

    fn system_theme(&mut self) -> Result<SystemTheme, HostError> {
        #[cfg(target_os = "windows")]
        {
            crate::native_system::query_system_theme().map_err(HostError::new)
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(HostError::new(
                "native system theme query is unavailable on this non-Windows host",
            ))
        }
    }

    fn accent_color(&mut self) -> Result<Rgba, HostError> {
        #[cfg(target_os = "windows")]
        {
            crate::native_system::query_accent_color().map_err(HostError::new)
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(HostError::new(
                "native system accent query is unavailable on this non-Windows host",
            ))
        }
    }

    fn dpi_scale_for(&mut self, window: WindowId) -> Result<f32, HostError> {
        #[cfg(target_os = "windows")]
        {
            crate::native_system::query_dpi_scale(window).map_err(HostError::new)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = window;
            Err(HostError::new(
                "native per-window DPI query is unavailable on this non-Windows host",
            ))
        }
    }

    fn apply_theme(&mut self, theme: ThemeChoice) -> Result<HostReport, HostError> {
        self.active_system_theme = None;
        match theme {
            ThemeChoice::System => self.ctx.set_theme(ThemePreference::System),
            ThemeChoice::Light | ThemeChoice::Dark => {
                let (theme, visuals) = if theme == ThemeChoice::Light {
                    (Theme::Light, egui::Visuals::light())
                } else {
                    (Theme::Dark, egui::Visuals::dark())
                };
                self.ctx.set_theme(theme);
                self.ctx.set_visuals_of(theme, visuals.clone());
                let observed = self.ctx.style_of(theme).visuals.clone();
                if observed != visuals {
                    return Err(HostError::new(format!(
                        "manual theme readback mismatch for {theme:?}"
                    )));
                }
            }
        }
        Ok(HostReport::new(
            HostCapability::Emulated,
            "egui theme preference changed as a fallback/manual choice with explicit style readback; native system query and live propagation are separate",
        ))
    }

    fn apply_system_theme(&mut self, theme: SystemTheme) -> Result<HostReport, HostError> {
        let visuals = system_visuals(&theme);
        let style_theme = if visuals.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        };
        self.ctx.set_theme(style_theme);
        self.ctx.set_visuals_of(style_theme, visuals.clone());
        let observed = self.ctx.style_of(style_theme).visuals.clone();
        if observed != visuals {
            return Err(HostError::new(format!(
                "system theme readback mismatch for {style_theme:?}: expected {visuals:?}, observed {observed:?}"
            )));
        }
        self.active_system_theme = Some(theme.clone());
        let message = match &theme {
            SystemTheme::Light => "Windows UISettings Light theme queried and applied to egui; live change delivery remains unverified".to_owned(),
            SystemTheme::Dark => "Windows UISettings Dark theme queried and applied to egui; live change delivery remains unverified".to_owned(),
            SystemTheme::HighContrast(colors) => format!(
                "Windows high-contrast scheme {:?} queried and basic system colour pairs applied; full contrast-state validation and live delivery remain unverified",
                colors.scheme
            ),
        };
        Ok(HostReport::new(HostCapability::Partial, message))
    }

    fn apply_accent(&mut self, accent: [u8; 3]) -> Result<AccentApplication, HostError> {
        let candidate = Rgba::rgb(accent[0], accent[1], accent[2]);
        let application = self.accent_application(candidate, AccentSource::Manual);
        self.apply_accent_application(&application)?;
        Ok(application)
    }

    fn apply_system_accent(&mut self, accent: Rgba) -> Result<AccentApplication, HostError> {
        let application = self.accent_application(accent, AccentSource::System);
        self.apply_accent_application(&application)?;
        Ok(application)
    }

    fn apply_font_scale(&mut self, scale: f32) -> Result<HostReport, HostError> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err(HostError::new("font scale must be finite and positive"));
        }
        self.ctx.set_zoom_factor(scale);
        Ok(HostReport::new(
            HostCapability::Emulated,
            "egui zoom factor changed; native PerMonitorV2/DPI awareness is unverified",
        ))
    }

    fn export_svg(&mut self, svg: String, revision: u64) -> Result<HostReport, HostError> {
        self.job_tx
            .send(HostJob::Svg { svg, revision })
            .map_err(|_| HostError::new("host worker is not running"))?;
        Ok(HostReport::new(
            HostCapability::Requested,
            "SVG write queued to the artifact worker",
        ))
    }

    fn capture(&mut self, request: CaptureRequest) -> Result<HostReport, HostError> {
        let job_tx = self.job_tx.clone();
        let event_tx = self.event_tx.clone();
        let ctx = self.ctx.clone();
        let revision = request.revision;
        self.ctx.request_screenshot(move |image| {
            if let Err(error) = job_tx.send(HostJob::Png { image, request }) {
                let _ = event_tx.send(HostEvent::ArtifactFailed {
                    revision,
                    error: format!("host worker is not running: {error}"),
                });
            }
            // The screenshot callback is one-shot and does not itself schedule another frame.
            ctx.request_repaint();
        });
        Ok(HostReport::new(
            HostCapability::Requested,
            "real eframe rendered-pixel readback requested; PNG write is asynchronous",
        ))
    }
}

fn color32(color: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a)
}

pub(crate) fn color32_to_rgba(color: Color32) -> Rgba {
    let [r, g, b, a] = color.to_array();
    Rgba::new(r, g, b, a)
}

fn apply_accent_to_visuals(visuals: &mut egui::Visuals, application: &AccentApplication) {
    visuals.selection.bg_fill = color32(application.selection_background);
    let stroke_width = if application.contrast_theme {
        visuals.selection.stroke.width.max(2.0)
    } else {
        1.0
    };
    visuals.selection.stroke = Stroke::new(stroke_width, color32(application.selection_foreground));
    visuals.hyperlink_color = color32(application.hyperlink);
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn accent_colors_match(
    visuals: &egui::Visuals,
    application: &AccentApplication,
) -> bool {
    color32_to_rgba(visuals.selection.bg_fill) == application.selection_background
        && color32_to_rgba(visuals.selection.stroke.color) == application.selection_foreground
        && color32_to_rgba(visuals.hyperlink_color) == application.hyperlink
}

pub(crate) fn expected_system_visuals(
    theme: &SystemTheme,
    application: &AccentApplication,
) -> egui::Visuals {
    let mut visuals = system_visuals(theme);
    apply_accent_to_visuals(&mut visuals, application);
    visuals
}

fn widget_role_snapshot(widget: &egui::style::WidgetVisuals) -> WidgetRoleSnapshot {
    WidgetRoleSnapshot {
        background: color32_to_rgba(widget.bg_fill),
        weak_background: color32_to_rgba(widget.weak_bg_fill),
        foreground: color32_to_rgba(widget.fg_stroke.color),
        border: color32_to_rgba(widget.bg_stroke.color),
    }
}

pub(crate) fn style_role_snapshot(visuals: &egui::Visuals) -> StyleRoleSnapshot {
    StyleRoleSnapshot {
        noninteractive: widget_role_snapshot(&visuals.widgets.noninteractive),
        inactive: widget_role_snapshot(&visuals.widgets.inactive),
        hovered: widget_role_snapshot(&visuals.widgets.hovered),
        active: widget_role_snapshot(&visuals.widgets.active),
        open: widget_role_snapshot(&visuals.widgets.open),
        code_background: color32_to_rgba(visuals.code.bg_color),
        code_foreground: color32_to_rgba(
            visuals
                .code
                .text_color
                .unwrap_or_else(|| visuals.text_color()),
        ),
        grid_stripe: color32_to_rgba(visuals.grid_stripe_fill()),
        table_stripe: color32_to_rgba(visuals.table_stripe_fill()),
        table_header: color32_to_rgba(visuals.table.header_fill),
        table_hovered: color32_to_rgba(visuals.table_hovered_row_fill()),
        table_selected: color32_to_rgba(visuals.table_selected_row_fill()),
        text_cursor: color32_to_rgba(visuals.text_cursor.stroke.color),
        window_shadow_none: visuals.window_shadow == egui::Shadow::NONE,
        popup_shadow_none: visuals.popup_shadow == egui::Shadow::NONE,
    }
}

fn set_contrast_widget(
    widget: &mut egui::style::WidgetVisuals,
    background: Rgba,
    foreground: Rgba,
    border: Rgba,
) {
    widget.bg_fill = color32(background);
    widget.weak_bg_fill = color32(background);
    widget.bg_stroke = Stroke::new(1.0, color32(border));
    widget.fg_stroke = Stroke::new(1.0, color32(foreground));
}

fn system_visuals(theme: &SystemTheme) -> egui::Visuals {
    match theme {
        SystemTheme::Light => egui::Visuals::light(),
        SystemTheme::Dark => egui::Visuals::dark(),
        SystemTheme::HighContrast(colors) => {
            let dark_mode = !colors.window.is_light();
            let mut visuals = if dark_mode {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            };
            // This is a role mapping, not a hard-coded contrast palette. Default egui colours,
            // translucent materials, and decorative shadows must not leak into this mode.
            visuals.dark_mode = dark_mode;
            visuals.override_text_color = None;
            visuals.panel_fill = color32(colors.window);
            visuals.window_fill = color32(colors.window);
            visuals.extreme_bg_color = color32(colors.window);
            visuals.faint_bg_color = color32(colors.button_face);
            visuals.text_edit_bg_color = Some(color32(colors.window));
            visuals.weak_text_color = Some(color32(colors.gray_text));
            visuals.hyperlink_color = color32(colors.hotlight);
            visuals.warn_fg_color = color32(colors.window_text);
            visuals.error_fg_color = color32(colors.window_text);
            visuals.window_shadow = egui::Shadow::NONE;
            visuals.popup_shadow = egui::Shadow::NONE;
            visuals.window_stroke = Stroke::new(2.0, color32(colors.window_text));
            visuals.selection.bg_fill = color32(colors.highlight);
            visuals.selection.stroke = Stroke::new(2.0, color32(colors.highlight_text));
            visuals.text_cursor.stroke = Stroke::new(2.0, color32(colors.window_text));
            visuals.code.bg_color = color32(colors.window);
            visuals.code.stroke = Stroke::new(1.0, color32(colors.window_text));
            visuals.code.text_color = Some(color32(colors.window_text));
            visuals.grid.stripe_fill = Some(color32(colors.button_face));
            visuals.table.stripe_fill = Some(color32(colors.button_face));
            visuals.table.header_fill = color32(colors.button_face);
            visuals.table.hovered_row_fill = Some(color32(colors.highlight));
            visuals.table.selected_row_fill = Some(color32(colors.highlight));
            visuals.table.outer_stroke = Stroke::new(2.0, color32(colors.window_text));
            visuals.table.header_stroke = Stroke::new(1.0, color32(colors.window_text));
            visuals.table.row_stroke = Stroke::new(1.0, color32(colors.window_text));
            visuals.table.column_stroke = Stroke::new(1.0, color32(colors.window_text));
            visuals.table.resize_stroke = Some(Stroke::new(2.0, color32(colors.window_text)));
            set_contrast_widget(
                &mut visuals.widgets.noninteractive,
                colors.window,
                colors.window_text,
                colors.window_text,
            );
            set_contrast_widget(
                &mut visuals.widgets.inactive,
                colors.button_face,
                colors.button_text,
                colors.window_text,
            );
            // Hover, pressed/active, open, and focused custom rows retain the complete system
            // highlight pair rather than combining a custom foreground with a system background.
            for widget in [
                &mut visuals.widgets.hovered,
                &mut visuals.widgets.active,
                &mut visuals.widgets.open,
            ] {
                set_contrast_widget(
                    widget,
                    colors.highlight,
                    colors.highlight_text,
                    colors.highlight_text,
                );
            }
            visuals
        }
    }
}

fn read_document(path: &Path) -> Result<DocumentInput, HostError> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| HostError::new(format!("cannot inspect {}: {error}", path.display())))?;
    if metadata.len() > MAX_DOCUMENT_BYTES as u64 {
        return Err(HostError::new(format!(
            "document exceeds {MAX_DOCUMENT_BYTES} bytes"
        )));
    }
    let bytes = std::fs::read(path)
        .map_err(|error| HostError::new(format!("cannot read {}: {error}", path.display())))?;
    if bytes.len() > MAX_DOCUMENT_BYTES {
        return Err(HostError::new(format!(
            "document exceeds {MAX_DOCUMENT_BYTES} bytes"
        )));
    }
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("dropped-file")
        .to_owned();
    Ok(DocumentInput { name, bytes })
}

fn artifact_event(revision: u64, result: Result<(String, PathBuf, String), String>) -> HostEvent {
    match result {
        Ok((kind, path, sha256)) => HostEvent::ArtifactWritten {
            kind,
            path,
            sha256,
            revision,
        },
        Err(error) => HostEvent::ArtifactFailed { revision, error },
    }
}

fn emit_event(ctx: &egui::Context, events: &Sender<HostEvent>, event: HostEvent) -> bool {
    if events.send(event).is_err() {
        return false;
    }
    // Channel delivery alone does not wake winit when the UI is idle. Request the repaint after
    // sending so the next frame observes the event, including during normal non-smoke operation.
    ctx.request_repaint();
    true
}

fn host_worker(
    output_dir: PathBuf,
    jobs: Receiver<HostJob>,
    events: Sender<HostEvent>,
    ctx: egui::Context,
) {
    while let Ok(job) = jobs.recv() {
        let event = match job {
            HostJob::Svg { svg, revision } => {
                artifact_event(revision, write_svg(&output_dir, svg, revision))
            }
            HostJob::Adapter { records } => {
                artifact_event(0, write_adapter_log(&output_dir, &records))
            }
            HostJob::Png { image, request } => {
                let revision = request.revision;
                match write_png(&output_dir, image, &request) {
                    Ok(artifact) => HostEvent::CaptureWritten {
                        revision,
                        png_path: artifact.png_path,
                        png_sha256: artifact.png_sha256,
                        metadata_path: artifact.metadata_path,
                        system_path: artifact.system_path,
                        system_sha256: artifact.system_sha256,
                    },
                    Err(error) => HostEvent::ArtifactFailed { revision, error },
                }
            }
            HostJob::ReadDocument { path } => HostEvent::DocumentRead {
                result: read_document(&path).map_err(|error| error.message),
            },
            #[cfg(target_os = "windows")]
            HostJob::ClipboardEvidence {
                evidence,
                payload,
                revision,
            } => artifact_event(
                revision,
                write_clipboard_evidence(&output_dir, &evidence, &payload, revision),
            ),
        };
        if !emit_event(&ctx, &events, event) {
            break;
        }
    }
}

fn write_svg(
    output_dir: &Path,
    svg: String,
    revision: u64,
) -> Result<(String, PathBuf, String), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let bytes = svg.into_bytes();
    let path = output_dir.join(format!("prototype-{revision}.svg"));
    write_and_describe("SVG", &path, &bytes, revision)
}

#[cfg(target_os = "windows")]
fn write_clipboard_evidence(
    output_dir: &Path,
    evidence: &crate::native_clipboard::ClipboardEvidence,
    payload: &ClipboardPayload,
    revision: u64,
) -> Result<(String, PathBuf, String), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let metadata = format!(
        "{{\"kind\":\"native-clipboard-round-trip\",\"revision\":{},\"text_bytes\":{},\"html_bytes\":{},\"html_format\":{},\"text_sha256\":\"{}\",\"html_sha256\":\"{}\",\"text\":{},\"html\":{},\"note\":\"exact Win32 readback; not an Office interoperability or performance claim\"}}\n",
        revision,
        evidence.text_bytes,
        evidence.html_bytes,
        evidence.html_format,
        evidence.text_sha256,
        evidence.html_sha256,
        json_string(&payload.text),
        json_string(&payload.html),
    );
    let path = output_dir.join(format!("clipboard-{revision}.json"));
    write_and_describe("Clipboard", &path, metadata.as_bytes(), revision)
}

fn rgba_json(color: Rgba) -> String {
    format!(
        "{{\"r\":{},\"g\":{},\"b\":{},\"a\":{}}}",
        color.r, color.g, color.b, color.a
    )
}

fn system_theme_json(theme: &SystemTheme) -> String {
    match theme {
        SystemTheme::Light => "{\"kind\":\"light\"}".to_owned(),
        SystemTheme::Dark => "{\"kind\":\"dark\"}".to_owned(),
        SystemTheme::HighContrast(colors) => format!(
            "{{\"kind\":\"high-contrast\",\"scheme\":{},\"window\":{},\"window_text\":{},\"button_face\":{},\"button_text\":{},\"gray_text\":{},\"highlight\":{},\"highlight_text\":{},\"hotlight\":{}}}",
            json_string(&colors.scheme),
            rgba_json(colors.window),
            rgba_json(colors.window_text),
            rgba_json(colors.button_face),
            rgba_json(colors.button_text),
            rgba_json(colors.gray_text),
            rgba_json(colors.highlight),
            rgba_json(colors.highlight_text),
            rgba_json(colors.hotlight),
        ),
    }
}

fn accent_fallback_json(fallback: &Option<AccentFallback>) -> String {
    fallback.as_ref().map_or_else(
        || "null".to_owned(),
        |fallback| {
            format!(
                "{{\"reason\":{},\"details\":{}}}",
                json_string(fallback.reason.as_str()),
                json_string(&fallback.details),
            )
        },
    )
}

fn widget_role_json(role: &WidgetRoleSnapshot) -> String {
    format!(
        "{{\"background\":{},\"weak_background\":{},\"foreground\":{},\"border\":{}}}",
        rgba_json(role.background),
        rgba_json(role.weak_background),
        rgba_json(role.foreground),
        rgba_json(role.border),
    )
}

fn style_role_json(roles: &StyleRoleSnapshot) -> String {
    format!(
        "{{\"noninteractive\":{},\"inactive\":{},\"hovered\":{},\"active\":{},\"open\":{},\"code_background\":{},\"code_foreground\":{},\"grid_stripe\":{},\"table_stripe\":{},\"table_header\":{},\"table_hovered\":{},\"table_selected\":{},\"text_cursor\":{},\"window_shadow_none\":{},\"popup_shadow_none\":{}}}",
        widget_role_json(&roles.noninteractive),
        widget_role_json(&roles.inactive),
        widget_role_json(&roles.hovered),
        widget_role_json(&roles.active),
        widget_role_json(&roles.open),
        rgba_json(roles.code_background),
        rgba_json(roles.code_foreground),
        rgba_json(roles.grid_stripe),
        rgba_json(roles.table_stripe),
        rgba_json(roles.table_header),
        rgba_json(roles.table_hovered),
        rgba_json(roles.table_selected),
        rgba_json(roles.text_cursor),
        roles.window_shadow_none,
        roles.popup_shadow_none,
    )
}

fn system_evidence_json(evidence: &SystemEvidence) -> Result<String, String> {
    for (name, value) in [
        ("dpi_scale", evidence.dpi_scale),
        ("native_pixels_per_point", evidence.native_pixels_per_point),
        ("pixels_per_point", evidence.pixels_per_point),
        ("zoom_factor", evidence.zoom_factor),
        ("font_scale", evidence.font_scale),
    ] {
        if !value.is_finite() || value <= 0.0 {
            return Err(format!("invalid system evidence {name}: {value}"));
        }
    }
    if !evidence.theme_applied || !evidence.accent_applied {
        return Err("system evidence readback flags are not verified".to_owned());
    }
    let application = &evidence.application;
    if application.candidate_used == application.fallback.is_some() {
        return Err("accent candidate/fallback decision is contradictory".to_owned());
    }
    if application.contrast_theme
        && application
            .fallback
            .as_ref()
            .map(|fallback| fallback.reason)
            != Some(AccentFallbackReason::ContrastTheme)
    {
        return Err("contrast-theme decision lacks its system-pair fallback reason".to_owned());
    }
    if application.source != AccentSource::System {
        return Err("system evidence contains a non-system accent decision".to_owned());
    }
    let contrast_query = matches!(&evidence.theme, SystemTheme::HighContrast(_));
    if application.contrast_theme != contrast_query {
        return Err("contrast query and accent decision disagree".to_owned());
    }
    if evidence.model_accent != application.model_accent {
        return Err("model accent differs from the host decision".to_owned());
    }
    if !evidence.alternate_style_accent_applied {
        return Err("alternate dark/light style did not retain the accent decision".to_owned());
    }
    let expected = expected_system_visuals(&evidence.theme, application);
    if evidence.observed_roles != style_role_snapshot(&expected) {
        return Err("observed nested style roles differ from the host decision".to_owned());
    }
    for (name, observed, expected) in [
        (
            "selection background",
            evidence.observed_selection_background,
            color32_to_rgba(expected.selection.bg_fill),
        ),
        (
            "selection foreground",
            evidence.observed_selection_foreground,
            color32_to_rgba(expected.selection.stroke.color),
        ),
        (
            "hyperlink",
            evidence.observed_hyperlink,
            color32_to_rgba(expected.hyperlink_color),
        ),
        (
            "panel fill",
            evidence.observed_panel_fill,
            color32_to_rgba(expected.panel_fill),
        ),
        (
            "text",
            evidence.observed_text,
            color32_to_rgba(expected.widgets.noninteractive.fg_stroke.color),
        ),
    ] {
        if observed != expected {
            return Err(format!("observed {name} differs from the host decision"));
        }
    }
    Ok(format!(
        "{{\"kind\":\"native-system-snapshot\",\"revision\":{},\"theme_applied\":{},\"accent_applied\":{},\"theme\":{},\"accent\":{},\"dpi_scale\":{},\"native_pixels_per_point\":{},\"pixels_per_point\":{},\"zoom_factor\":{},\"font_scale\":{},\"model_accent\":{},\"application\":{{\"source\":{},\"candidate_used\":{},\"contrast_theme\":{},\"selection_background\":{},\"selection_foreground\":{},\"hyperlink\":{},\"model_accent\":{},\"fallback\":{},\"message\":{}}},\"observed\":{{\"selection_background\":{},\"selection_foreground\":{},\"hyperlink\":{},\"panel_fill\":{},\"text\":{},\"roles\":{},\"alternate_style_accent_applied\":{}}},\"note\":\"one-shot native query with full active-Visuals and dark/light accent readback plus nested role snapshot; not live theme delivery, PerMonitorV2, mixed-DPI, realized-state matrix, or contrast-conformance evidence\"}}\n",
        evidence.revision,
        evidence.theme_applied,
        evidence.accent_applied,
        system_theme_json(&evidence.theme),
        rgba_json(evidence.accent),
        evidence.dpi_scale,
        evidence.native_pixels_per_point,
        evidence.pixels_per_point,
        evidence.zoom_factor,
        evidence.font_scale,
        rgba_json(evidence.model_accent),
        json_string(application.source.as_str()),
        application.candidate_used,
        application.contrast_theme,
        rgba_json(application.selection_background),
        rgba_json(application.selection_foreground),
        rgba_json(application.hyperlink),
        rgba_json(application.model_accent),
        accent_fallback_json(&application.fallback),
        json_string(&application.message),
        rgba_json(evidence.observed_selection_background),
        rgba_json(evidence.observed_selection_foreground),
        rgba_json(evidence.observed_hyperlink),
        rgba_json(evidence.observed_panel_fill),
        rgba_json(evidence.observed_text),
        style_role_json(&evidence.observed_roles),
        evidence.alternate_style_accent_applied,
    ))
}

#[cfg(test)]
fn write_system_evidence(
    output_dir: &Path,
    evidence: &SystemEvidence,
) -> Result<(String, PathBuf, String), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let metadata = system_evidence_json(evidence)?;
    let path = output_dir.join("system.json");
    write_and_describe("System", &path, metadata.as_bytes(), evidence.revision)
}

struct CaptureArtifact {
    png_path: PathBuf,
    png_sha256: String,
    metadata_path: PathBuf,
    system_path: Option<PathBuf>,
    system_sha256: Option<String>,
}

fn write_png(
    output_dir: &Path,
    image: Arc<egui::ColorImage>,
    request: &CaptureRequest,
) -> Result<CaptureArtifact, String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let system = request
        .system
        .as_ref()
        .map(|evidence| {
            if evidence.revision != request.revision {
                return Err(format!(
                    "system/PNG revision mismatch: system={} png={}",
                    evidence.revision, request.revision
                ));
            }
            let json = system_evidence_json(evidence)?;
            let hash = Sha256::digest(json.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            Ok((json, hash))
        })
        .transpose()?;
    let width = u32::try_from(image.width()).map_err(|_| "image width exceeds u32".to_owned())?;
    let height =
        u32::try_from(image.height()).map_err(|_| "image height exceeds u32".to_owned())?;
    // eframe enables egui/bytemuck, so this is the actual readback RGBA byte slice.
    let raster = RasterImage::new(width, height, image.as_raw().to_vec())
        .ok_or_else(|| "readback dimensions exceed the raster budget".to_owned())?;
    let bytes = encode_png(&raster).map_err(|error| format!("PNG encode failed: {error}"))?;
    // Fail closed if our deterministic encoder produced a profile we cannot read back exactly.
    let decoded =
        decode_nalar_png(&bytes).map_err(|error| format!("PNG verify failed: {error}"))?;
    if decoded != raster {
        return Err("PNG verify failed: decoded pixels differ".to_owned());
    }
    let path = output_dir.join(format!("prototype-{}.png", request.revision));
    let (_, png_path, png_sha256) = write_and_describe("PNG", &path, &bytes, request.revision)?;
    let document = request.document.as_ref().map_or_else(
        || "null".to_owned(),
        |document| {
            let document_hash = Sha256::digest(document.text.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            format!(
                "{{\"name\":{},\"bytes\":{},\"sha256\":\"{}\"}}",
                json_string(&document.name),
                document.text.len(),
                document_hash,
            )
        },
    );
    let system_json = system
        .as_ref()
        .map_or_else(|| "null".to_owned(), |(json, _)| json.trim_end().to_owned());
    let system_hash_json = system
        .as_ref()
        .map_or_else(|| "null".to_owned(), |(_, hash)| format!("\"{hash}\""));
    let metadata = format!(
        "{{\"kind\":\"rendered-png\",\"revision\":{},\"renderer\":\"{}\",\"adapter\":{},\"locale\":\"{}\",\"font_scale\":{},\"width\":{},\"height\":{},\"sha256\":\"{}\",\"document\":{},\"system\":{},\"system_sha256\":{},\"note\":\"real eframe readback; not a hardware performance claim\"}}\n",
        request.revision,
        request.renderer.as_str(),
        json_string(&request.adapter),
        match request.locale {
            crate::model::Locale::Id => "id",
            crate::model::Locale::En => "en",
        },
        request.font_scale,
        width,
        height,
        png_sha256,
        document,
        system_json,
        system_hash_json,
    );
    let metadata_path = output_dir.join(format!("prototype-{}.json", request.revision));
    std::fs::write(&metadata_path, metadata.as_bytes())
        .map_err(|error| format!("cannot write {}: {error}", metadata_path.display()))?;
    let (system_path, system_sha256) = if let Some((json, hash)) = system {
        let path = output_dir.join("system.json");
        std::fs::write(&path, json.as_bytes())
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        (Some(path), Some(hash))
    } else {
        (None, None)
    };
    Ok(CaptureArtifact {
        png_path,
        png_sha256,
        metadata_path,
        system_path,
        system_sha256,
    })
}

fn json_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '\"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('\"');
    output
}

fn write_adapter_log(
    output_dir: &Path,
    records: &[AdapterRecord],
) -> Result<(String, PathBuf, String), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let mut json = String::from("[\n");
    for (index, record) in records.iter().enumerate() {
        json.push_str(&format!(
            "  {{\"name\":{},\"backend\":{},\"device_type\":{},\"driver\":{},\"driver_info\":{},\"vendor\":{},\"device\":{},\"surface_compatible\":{},\"selected\":{},\"rank\":{}}}{}\n",
            json_string(&record.name),
            json_string(&record.backend),
            json_string(&record.device_type),
            json_string(&record.driver),
            json_string(&record.driver_info),
            record.vendor,
            record.device,
            record.surface_compatible,
            record.selected,
            record.rank,
            if index + 1 == records.len() { "" } else { "," },
        ));
    }
    json.push_str("]\n");
    let path = output_dir.join("adapters.json");
    write_and_describe("AdapterLog", &path, json.as_bytes(), 0)
}

fn write_and_describe(
    kind: &str,
    path: &Path,
    bytes: &[u8],
    _revision: u64,
) -> Result<(String, PathBuf, String), String> {
    std::fs::write(path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    let hash = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    Ok((kind.to_owned(), path.to_path_buf(), hash))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{GridViewport, Locale, RendererPreference};
    use std::time::Duration;

    fn fixture_system_evidence(revision: u64) -> SystemEvidence {
        let color = Rgba::rgb(1, 2, 3);
        let theme = SystemTheme::Dark;
        let application = AccentApplication {
            source: AccentSource::System,
            selection_background: color,
            selection_foreground: color,
            hyperlink: color,
            model_accent: color,
            candidate_used: false,
            contrast_theme: false,
            fallback: Some(AccentFallback {
                reason: AccentFallbackReason::InsufficientContrast,
                details: "fixture fallback reason".to_owned(),
            }),
            message: "fixture fallback reason".to_owned(),
        };
        let expected = expected_system_visuals(&theme, &application);
        SystemEvidence {
            revision,
            theme_applied: true,
            accent_applied: true,
            theme,
            accent: color,
            dpi_scale: 1.0,
            native_pixels_per_point: 1.0,
            pixels_per_point: 1.0,
            zoom_factor: 1.0,
            font_scale: 1.0,
            application,
            model_accent: color,
            observed_selection_background: color32_to_rgba(expected.selection.bg_fill),
            observed_selection_foreground: color32_to_rgba(expected.selection.stroke.color),
            observed_hyperlink: color32_to_rgba(expected.hyperlink_color),
            observed_panel_fill: color32_to_rgba(expected.panel_fill),
            observed_text: color32_to_rgba(expected.widgets.noninteractive.fg_stroke.color),
            observed_roles: style_role_snapshot(&expected),
            alternate_style_accent_applied: true,
        }
    }

    fn fixture_capture_request(revision: u64) -> CaptureRequest {
        CaptureRequest {
            revision,
            locale: Locale::Id,
            selected: None,
            renderer: RendererPreference::Software,
            font_scale: 1.0,
            viewport: GridViewport::default(),
            adapter: "test-adapter".to_owned(),
            document: None,
            system: None,
        }
    }

    #[test]
    fn host_events_wake_the_ui_context() {
        let ctx = egui::Context::default();
        let (events, received) = channel();
        let event = HostEvent::DocumentRead {
            result: Err("missing document".to_owned()),
        };
        assert!(emit_event(&ctx, &events, event.clone()));
        assert_eq!(
            received.try_recv().expect("receive emitted host event"),
            event
        );
        assert!(ctx.has_requested_repaint());
    }

    #[test]
    fn document_reads_are_deferred_to_the_host_worker() {
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-worker-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("create worker test directory");
        let path = directory.join("input.txt");
        std::fs::write(&path, b"hello").expect("write worker test document");
        let (mut host, events) = EframeHost::new(egui::Context::default(), directory.clone())
            .expect("start host worker");

        let report = host.read_file(&path).expect("queue valid document");
        assert_eq!(report.capability, HostCapability::Requested);
        let event = events
            .recv_timeout(Duration::from_secs(5))
            .expect("receive valid document event");
        assert_eq!(
            event,
            HostEvent::DocumentRead {
                result: Ok(DocumentInput {
                    name: "input.txt".to_owned(),
                    bytes: b"hello".to_vec(),
                }),
            }
        );

        let missing = directory.join("missing.txt");
        let report = host.read_file(&missing).expect("queue missing document");
        assert_eq!(report.capability, HostCapability::Requested);
        let event = events
            .recv_timeout(Duration::from_secs(5))
            .expect("receive missing document event");
        let HostEvent::DocumentRead { result } = event else {
            panic!("expected document event");
        };
        assert!(
            result
                .expect_err("missing document must fail")
                .contains("cannot inspect")
        );

        let oversized = directory.join("oversized.txt");
        std::fs::write(&oversized, vec![b'x'; MAX_DOCUMENT_BYTES + 1])
            .expect("write oversized document");
        host.read_file(&oversized)
            .expect("queue oversized document");
        let event = events
            .recv_timeout(Duration::from_secs(5))
            .expect("receive oversized document event");
        let HostEvent::DocumentRead { result } = event else {
            panic!("expected document event");
        };
        assert!(
            result
                .expect_err("oversized document must fail")
                .contains("exceeds")
        );
        drop(host);
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn system_accent_readback_matches_accept_and_fallback_decisions() {
        let context = egui::Context::default();
        context.set_theme(ThemePreference::Light);
        context.set_visuals(egui::Visuals::light());
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-accent-test-{}",
            std::process::id()
        ));
        let (mut host, _events) = EframeHost::new(context, directory).expect("start host worker");

        let accepted = host
            .apply_system_accent(Rgba::rgb(0, 0, 0))
            .expect("apply acceptable contrast candidate");
        assert!(accepted.candidate_used);
        assert!(accepted.fallback.is_none());
        assert_eq!(accepted.source, AccentSource::System);
        for theme in [Theme::Dark, Theme::Light] {
            assert!(accent_colors_match(
                &host.context().style_of(theme).visuals,
                &accepted
            ));
        }
        let visuals = host.context().global_style().visuals.clone();
        assert_eq!(
            color32_to_rgba(visuals.selection.bg_fill),
            accepted.selection_background
        );
        assert_eq!(
            color32_to_rgba(visuals.selection.stroke.color),
            accepted.selection_foreground
        );
        assert_eq!(color32_to_rgba(visuals.hyperlink_color), accepted.hyperlink);

        let rejected = host
            .apply_system_accent(Rgba::rgb(255, 255, 255))
            .expect("apply rejected contrast candidate");
        assert!(!rejected.candidate_used);
        assert_eq!(rejected.source, AccentSource::System);
        assert_eq!(rejected.model_accent, FALLBACK_ACCENT);
        for theme in [Theme::Dark, Theme::Light] {
            assert!(accent_colors_match(
                &host.context().style_of(theme).visuals,
                &rejected
            ));
        }
        let fallback = rejected
            .fallback
            .as_ref()
            .expect("rejected candidate reason");
        assert_eq!(fallback.reason, AccentFallbackReason::InsufficientContrast);
        assert!(fallback.details.contains("surface contrast"));
        let defaults = egui::Visuals::light();
        assert_eq!(
            rejected.selection_background,
            color32_to_rgba(defaults.selection.bg_fill)
        );
        assert_eq!(
            rejected.hyperlink,
            color32_to_rgba(defaults.hyperlink_color)
        );

        let transparent = host
            .apply_system_accent(Rgba::new(0, 0, 0, 0))
            .expect("reject transparent candidate without losing the reason");
        assert!(!transparent.candidate_used);
        let fallback = transparent
            .fallback
            .as_ref()
            .expect("transparent candidate reason");
        assert_eq!(fallback.reason, AccentFallbackReason::InvalidAlpha);
        assert!(fallback.details.contains("alpha=0"));
    }

    #[test]
    fn high_contrast_application_preserves_system_pairs() {
        let colors = crate::system::HighContrastColors {
            scheme: "Test Contrast".to_owned(),
            window: Rgba::rgb(1, 2, 3),
            window_text: Rgba::rgb(250, 251, 252),
            button_face: Rgba::rgb(4, 5, 6),
            button_text: Rgba::rgb(253, 254, 255),
            gray_text: Rgba::rgb(100, 110, 120),
            highlight: Rgba::rgb(10, 20, 30),
            highlight_text: Rgba::rgb(240, 241, 242),
            hotlight: Rgba::rgb(200, 210, 220),
        };
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-contrast-test-{}",
            std::process::id()
        ));
        let (mut host, _events) =
            EframeHost::new(egui::Context::default(), directory).expect("start host worker");
        host.apply_system_theme(SystemTheme::HighContrast(colors.clone()))
            .expect("apply synthetic contrast theme unit fixture");
        let application = host
            .apply_system_accent(Rgba::rgb(255, 0, 255))
            .expect("query candidate against contrast theme");
        assert!(application.contrast_theme);
        assert!(!application.candidate_used);
        assert_eq!(application.model_accent, colors.highlight);
        assert_eq!(
            application
                .fallback
                .as_ref()
                .map(|fallback| fallback.reason),
            Some(AccentFallbackReason::ContrastTheme)
        );
        let visuals = host.context().global_style().visuals.clone();
        assert_eq!(color32_to_rgba(visuals.panel_fill), colors.window);
        assert_eq!(color32_to_rgba(visuals.selection.bg_fill), colors.highlight);
        assert_eq!(
            color32_to_rgba(visuals.selection.stroke.color),
            colors.highlight_text
        );
        assert_eq!(
            color32_to_rgba(visuals.widgets.noninteractive.fg_stroke.color),
            colors.window_text
        );
        assert_eq!(visuals.window_shadow, egui::Shadow::NONE);
        assert_eq!(visuals.popup_shadow, egui::Shadow::NONE);
        assert_eq!(
            color32_to_rgba(visuals.widgets.hovered.bg_fill),
            colors.highlight
        );
        assert_eq!(
            color32_to_rgba(visuals.widgets.hovered.fg_stroke.color),
            colors.highlight_text
        );
        assert_eq!(
            color32_to_rgba(visuals.widgets.active.bg_fill),
            colors.highlight
        );
        assert_eq!(
            color32_to_rgba(visuals.widgets.active.fg_stroke.color),
            colors.highlight_text
        );
        assert_eq!(color32_to_rgba(visuals.code.bg_color), colors.window);
        assert_eq!(
            color32_to_rgba(visuals.code.text_color.expect("system code foreground")),
            colors.window_text
        );
        assert_eq!(visuals.selection.stroke.width, 2.0);
        let theme = SystemTheme::HighContrast(colors);
        let expected = expected_system_visuals(&theme, &application);
        assert_eq!(visuals, expected);
        assert_eq!(
            style_role_snapshot(&visuals),
            style_role_snapshot(&expected)
        );
        let alternate = if expected.dark_mode {
            Theme::Light
        } else {
            Theme::Dark
        };
        assert!(accent_colors_match(
            &host.context().style_of(alternate).visuals,
            &application
        ));
    }

    #[test]
    fn system_evidence_json_is_parseable_and_escapes_scheme_names() {
        let color = Rgba::rgb(1, 2, 3);
        let colors = crate::system::HighContrastColors {
            scheme: "Test \"Contrast\"".to_owned(),
            window: color,
            window_text: color,
            button_face: color,
            button_text: color,
            gray_text: color,
            highlight: color,
            highlight_text: color,
            hotlight: color,
        };
        let application = AccentApplication {
            source: AccentSource::System,
            selection_background: color,
            selection_foreground: color,
            hyperlink: color,
            model_accent: color,
            candidate_used: false,
            contrast_theme: true,
            fallback: Some(AccentFallback {
                reason: AccentFallbackReason::ContrastTheme,
                details: "unit fixture".to_owned(),
            }),
            message: "unit fixture".to_owned(),
        };
        let theme = SystemTheme::HighContrast(colors);
        let expected = expected_system_visuals(&theme, &application);
        let evidence = SystemEvidence {
            revision: 7,
            theme_applied: true,
            accent_applied: true,
            theme,
            accent: color,
            dpi_scale: 1.25,
            native_pixels_per_point: 1.25,
            pixels_per_point: 1.25,
            zoom_factor: 1.0,
            font_scale: 1.0,
            application,
            model_accent: color,
            observed_selection_background: color,
            observed_selection_foreground: color,
            observed_hyperlink: color,
            observed_panel_fill: color,
            observed_text: color,
            observed_roles: style_role_snapshot(&expected),
            alternate_style_accent_applied: true,
        };
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-system-json-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        write_system_evidence(&directory, &evidence).expect("write system evidence fixture");
        let value: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.join("system.json")).expect("read system evidence fixture"),
        )
        .expect("parse system evidence JSON");
        assert_eq!(value["kind"].as_str(), Some("native-system-snapshot"));
        assert_eq!(value["revision"].as_u64(), Some(7));
        assert_eq!(value["theme"]["scheme"].as_str(), Some("Test \"Contrast\""));
        assert_eq!(value["application"]["source"].as_str(), Some("system"));
        assert_eq!(value["application"]["contrast_theme"].as_bool(), Some(true));
        assert_eq!(
            value["observed"]["alternate_style_accent_applied"].as_bool(),
            Some(true)
        );
        assert!(value["observed"]["roles"]["hovered"]["background"].is_object());
        assert_eq!(
            value["observed"]["roles"]["window_shadow_none"].as_bool(),
            Some(true)
        );
        assert_eq!(
            value["application"]["fallback"]["reason"].as_str(),
            Some("contrast-theme")
        );
        assert_eq!(
            value["application"]["fallback"]["details"].as_str(),
            Some("unit fixture")
        );
        assert_eq!(value["observed"]["panel_fill"]["r"].as_u64(), Some(1));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn system_evidence_rejects_stale_or_contradictory_readback() {
        let mut wrong_role = fixture_system_evidence(20);
        wrong_role.observed_roles.hovered.foreground = Rgba::rgb(255, 0, 255);
        assert!(system_evidence_json(&wrong_role).is_err());

        let mut missing_alternate = fixture_system_evidence(21);
        missing_alternate.alternate_style_accent_applied = false;
        assert!(system_evidence_json(&missing_alternate).is_err());

        let mut wrong_source = fixture_system_evidence(22);
        wrong_source.application.source = AccentSource::Manual;
        assert!(system_evidence_json(&wrong_source).is_err());

        let mut unverified = fixture_system_evidence(23);
        unverified.accent_applied = false;
        assert!(system_evidence_json(&unverified).is_err());
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn non_windows_system_queries_are_explicitly_unavailable() {
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-unavailable-test-{}",
            std::process::id()
        ));
        let (mut host, _events) =
            EframeHost::new(egui::Context::default(), directory).expect("start host worker");
        assert!(host.system_theme().is_err());
        assert!(host.accent_color().is_err());
        assert!(host.dpi_scale_for(WindowId(1)).is_err());
    }

    #[test]
    fn png_adapter_binds_document_metadata_to_rendered_evidence() {
        let image = Arc::new(egui::ColorImage::new([1, 1], vec![Color32::WHITE]));
        let request = CaptureRequest {
            revision: 1,
            locale: Locale::Id,
            selected: None,
            renderer: RendererPreference::Software,
            font_scale: 1.0,
            viewport: GridViewport::default(),
            adapter: "test-adapter".to_owned(),
            document: Some(crate::model::Document {
                name: "dialog-Ā.txt".to_owned(),
                text: "hello".to_owned(),
            }),
            system: None,
        };
        let directory =
            std::env::temp_dir().join(format!("nalar-prototype-host-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        write_png(&directory, image, &request).expect("write PNG and document metadata");
        let metadata: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.join("prototype-1.json")).expect("read PNG metadata"),
        )
        .expect("parse PNG metadata");
        let expected_hash = Sha256::digest(b"hello")
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(metadata["document"]["name"].as_str(), Some("dialog-Ā.txt"));
        assert_eq!(metadata["document"]["bytes"].as_u64(), Some(5));
        assert_eq!(
            metadata["document"]["sha256"].as_str(),
            Some(expected_hash.as_str())
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn png_metadata_binds_the_exact_system_snapshot() {
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-capture-binding-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        let mut request = fixture_capture_request(12);
        request.system = Some(Box::new(fixture_system_evidence(12)));
        let image = Arc::new(egui::ColorImage::new([1, 1], vec![Color32::WHITE]));
        let artifact = write_png(&directory, image, &request).expect("write bound capture");
        let metadata: serde_json::Value = serde_json::from_slice(
            &std::fs::read(&artifact.metadata_path).expect("read capture metadata"),
        )
        .expect("parse capture metadata");
        let system_bytes = std::fs::read(directory.join("system.json")).expect("read system JSON");
        let system: serde_json::Value =
            serde_json::from_slice(&system_bytes).expect("parse system JSON");
        let hash = Sha256::digest(&system_bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(metadata["system"], system);
        assert_eq!(metadata["system_sha256"].as_str(), Some(hash.as_str()));
        assert_eq!(artifact.system_sha256.as_deref(), Some(hash.as_str()));
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn png_rejects_a_stale_system_snapshot_before_writing() {
        let directory = std::env::temp_dir().join(format!(
            "nalar-prototype-capture-stale-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&directory);
        let mut request = fixture_capture_request(12);
        request.system = Some(Box::new(fixture_system_evidence(11)));
        let image = Arc::new(egui::ColorImage::new([1, 1], vec![Color32::WHITE]));
        let error = match write_png(&directory, image, &request) {
            Ok(_) => panic!("stale system snapshot must not be acknowledged"),
            Err(error) => error,
        };
        assert!(error.contains("revision mismatch"));
        assert!(!directory.join("prototype-12.png").exists());
        assert!(!directory.join("system.json").exists());
        let _ = std::fs::remove_dir_all(directory);
    }
}
