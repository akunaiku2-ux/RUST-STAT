//! Native eframe/wgpu adapter for the A-009 candidate.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc::Receiver};
use std::time::Instant;

use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew};

use crate::host::{EframeHost, HostCapability, HostEvent, HostReport, HostServices};
#[cfg(target_os = "windows")]
use crate::host::{
    accent_colors_match, color32_to_rgba, expected_system_visuals, style_role_snapshot,
};
use crate::model::{
    AdapterRecord, AppState, Effect, Intent, Notice, RendererPreference, ThemeChoice, reduce,
};
#[cfg(target_os = "windows")]
use crate::system::{AccentSource, Rgba, SystemEvidence, WindowId};
use crate::ui::{self, UiDiagnostics};

pub type AdapterLog = Arc<Mutex<Vec<AdapterRecord>>>;

fn lock_log(log: &AdapterLog) -> std::sync::MutexGuard<'_, Vec<AdapterRecord>> {
    log.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SmokeMode {
    Disabled,
    Launch,
    Dialog,
}

impl SmokeMode {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "0" => Some(Self::Disabled),
            "1" | "launch" => Some(Self::Launch),
            "dialog" => Some(Self::Dialog),
            _ => None,
        }
    }

    fn enabled(self) -> bool {
        self != Self::Disabled
    }
}

pub fn smoke_from_env() -> Result<SmokeMode, String> {
    match std::env::var("NALAR_PROTOTYPE_SMOKE") {
        Ok(value) => SmokeMode::parse(&value).ok_or_else(|| {
            format!("invalid NALAR_PROTOTYPE_SMOKE={value:?}; use 0, 1, launch, or dialog")
        }),
        Err(std::env::VarError::NotPresent) => Ok(SmokeMode::Disabled),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err("NALAR_PROTOTYPE_SMOKE is not valid Unicode".to_owned())
        }
    }
}

pub fn preference_from_env() -> Result<RendererPreference, String> {
    match std::env::var("NALAR_RENDERER") {
        Ok(value) => RendererPreference::parse(&value).ok_or_else(|| {
            format!("invalid NALAR_RENDERER={value:?}; use auto, dx12, vulkan, or software")
        }),
        Err(std::env::VarError::NotPresent) => Ok(RendererPreference::Auto),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err("NALAR_RENDERER is not valid Unicode".to_owned())
        }
    }
}

fn backends_for(preference: RendererPreference) -> wgpu::Backends {
    match preference {
        RendererPreference::Auto | RendererPreference::Software => {
            wgpu::Backends::DX12 | wgpu::Backends::VULKAN
        }
        RendererPreference::Dx12 => wgpu::Backends::DX12,
        RendererPreference::Vulkan => wgpu::Backends::VULKAN,
    }
}

fn backend_rank(backend: wgpu::Backend) -> u32 {
    match backend {
        wgpu::Backend::Dx12 => 0,
        wgpu::Backend::Vulkan => 1,
        _ => 9,
    }
}

fn device_rank(device_type: wgpu::DeviceType) -> u32 {
    match device_type {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        wgpu::DeviceType::VirtualGpu => 2,
        wgpu::DeviceType::Cpu => 3,
        wgpu::DeviceType::Other => 4,
    }
}

/// Lower ranks win.  Auto prefers hardware DX12, hardware Vulkan, then software DX12/Vulkan.
fn adapter_rank(
    info: &wgpu::AdapterInfo,
    preference: RendererPreference,
    surface_compatible: bool,
) -> Option<u32> {
    if !surface_compatible {
        return None;
    }
    let backend = backend_rank(info.backend);
    if backend == 9 {
        return None;
    }
    match preference {
        RendererPreference::Dx12 if info.backend != wgpu::Backend::Dx12 => return None,
        RendererPreference::Vulkan if info.backend != wgpu::Backend::Vulkan => return None,
        RendererPreference::Software if info.device_type != wgpu::DeviceType::Cpu => {
            return None;
        }
        _ => {}
    }
    let class = if info.device_type == wgpu::DeviceType::Cpu {
        1
    } else {
        0
    };
    Some(class * 100 + backend * 10 + device_rank(info.device_type))
}

fn select_adapter(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
    preference: RendererPreference,
    log: &AdapterLog,
) -> Result<wgpu::Adapter, String> {
    let mut records = Vec::with_capacity(adapters.len());
    let mut best: Option<(usize, u32)> = None;
    for (index, adapter) in adapters.iter().enumerate() {
        let info = adapter.get_info();
        let surface_compatible =
            surface.is_none_or(|surface| !surface.get_capabilities(adapter).formats.is_empty());
        let rank = adapter_rank(&info, preference, surface_compatible);
        if let Some(rank) = rank
            && best.is_none_or(|(_, best_rank)| rank < best_rank)
        {
            best = Some((index, rank));
        }
        records.push(AdapterRecord {
            name: info.name.clone(),
            backend: format!("{:?}", info.backend),
            device_type: format!("{:?}", info.device_type),
            driver: info.driver.clone(),
            driver_info: info.driver_info.clone(),
            vendor: info.vendor,
            device: info.device,
            surface_compatible,
            selected: false,
            rank: rank.unwrap_or(u32::MAX),
        });
    }
    let Some((selected_index, _)) = best else {
        lock_log(log).extend(records);
        return Err(format!(
            "no surface-compatible adapter for NALAR_RENDERER={}; GL is deliberately disabled",
            preference.as_str()
        ));
    };
    records[selected_index].selected = true;
    let selected = adapters[selected_index].clone();
    let info = selected.get_info();
    eprintln!(
        "NALAR_ADAPTER selected name={:?} backend={:?} device_type={:?} driver={:?}",
        info.name, info.backend, info.device_type, info.driver
    );
    lock_log(log).extend(records);
    Ok(selected)
}

pub fn wgpu_configuration(
    preference: RendererPreference,
    log: AdapterLog,
) -> eframe::WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    // Do not use WgpuSetup's default PRIMARY|GL backend set.
    setup.instance_descriptor.backends = backends_for(preference);
    setup.power_preference = wgpu::PowerPreference::None;
    let selector_log = Arc::clone(&log);
    setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
        select_adapter(adapters, surface, preference, &selector_log)
    }));
    eframe::WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(setup),
        ..eframe::WgpuConfiguration::default()
    }
}

type SmokeFailure = Arc<Mutex<Option<String>>>;

/// Tracks only acknowledgements from the worker. Requesting an artifact never marks it complete.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct SmokeProgress {
    capture_revision: Option<u64>,
    clipboard_revision: Option<u64>,
    capture_written: bool,
    clipboard_written: bool,
    failure: Option<String>,
}

impl SmokeProgress {
    fn capture_requested(&mut self, revision: u64) {
        self.capture_revision = Some(revision);
        self.capture_written = false;
    }

    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    fn clipboard_requested(&mut self, revision: u64) {
        self.clipboard_revision = Some(revision);
        self.clipboard_written = false;
    }

    fn ready(&self) -> bool {
        self.failure.is_none()
            && self.capture_written
            && self
                .clipboard_revision
                .is_none_or(|_| self.clipboard_written)
    }

    fn close_requested(&self) -> bool {
        self.failure.is_some() || self.ready()
    }

    fn capture_written(&mut self, revision: u64) -> Result<bool, String> {
        if self.capture_revision != Some(revision) {
            return Err(format!(
                "stale/unexpected capture acknowledgement: expected {:?}, got {revision}",
                self.capture_revision
            ));
        }
        self.capture_written = true;
        Ok(self.ready())
    }

    fn clipboard_written(&mut self, revision: u64) -> Result<bool, String> {
        if self.clipboard_revision != Some(revision) {
            return Err(format!(
                "stale/unexpected clipboard acknowledgement: expected {:?}, got {revision}",
                self.clipboard_revision
            ));
        }
        self.clipboard_written = true;
        Ok(self.ready())
    }

    fn fail(&mut self, error: String) {
        if self.failure.is_none() {
            self.failure = Some(error);
        }
    }
}

pub struct PrototypeApp {
    state: AppState,
    host: EframeHost,
    events: Receiver<HostEvent>,
    diagnostics: UiDiagnostics,
    adapter_log: AdapterLog,
    adapter_reported: bool,
    last_theme: ThemeChoice,
    last_font_scale: f32,
    last_renderer: RendererPreference,
    smoke: SmokeMode,
    system_query_requested: bool,
    smoke_dialog_requested: bool,
    smoke_capture_requested: bool,
    smoke_progress: SmokeProgress,
    smoke_failure: SmokeFailure,
}

impl PrototypeApp {
    pub fn new(
        ctx: egui::Context,
        output_dir: PathBuf,
        renderer: RendererPreference,
        adapter_log: AdapterLog,
        smoke: SmokeMode,
        smoke_failure: SmokeFailure,
    ) -> Result<Self, String> {
        let (mut host, events) =
            EframeHost::new(ctx.clone(), output_dir).map_err(|error| error.message)?;
        #[cfg(target_os = "windows")]
        host.set_clipboard_evidence(smoke.enabled());
        let mut state = AppState {
            renderer,
            ..AppState::default()
        };
        let mut diagnostics = UiDiagnostics::default();
        let mut reports = Vec::new();
        let theme_result = host.apply_theme(state.theme);
        let accent_result = host.apply_accent(state.accent).map(|application| {
            state.accent = application.model_accent.channels();
            state.accent_application = Some(application.clone());
            HostReport {
                capability: HostCapability::Emulated,
                message: application.message,
            }
        });
        for result in [
            theme_result,
            accent_result,
            host.apply_font_scale(state.font_scale),
        ] {
            match result {
                Ok(report) => reports.push(format!("{:?}: {}", report.capability, report.message)),
                Err(error) => reports.push(format!(
                    "{:?}: {}",
                    HostCapability::Unavailable,
                    error.message
                )),
            }
        }
        diagnostics.host_reports = reports;
        Ok(Self {
            state,
            host,
            events,
            diagnostics,
            adapter_log,
            adapter_reported: false,
            last_theme: ThemeChoice::System,
            last_font_scale: 1.0,
            last_renderer: renderer,
            smoke,
            system_query_requested: false,
            smoke_dialog_requested: false,
            smoke_capture_requested: false,
            smoke_progress: SmokeProgress::default(),
            smoke_failure,
        })
    }

    fn record_report(&mut self, report: HostReport) {
        eprintln!(
            "NALAR_HOST_REPORT {:?} {}",
            report.capability, report.message
        );
        self.diagnostics
            .host_reports
            .push(format!("{:?}: {}", report.capability, report.message));
        if self.diagnostics.host_reports.len() > 32 {
            let excess = self.diagnostics.host_reports.len() - 32;
            self.diagnostics.host_reports.drain(..excess);
        }
    }

    fn record_error(&mut self, error: crate::host::HostError) {
        eprintln!("NALAR_HOST_ERROR {}", error.message);
        self.diagnostics.host_reports.push(format!(
            "{:?}: {}",
            HostCapability::Unavailable,
            error.message
        ));
    }

    fn fail_smoke(&mut self, error: impl Into<String>) {
        if !self.smoke.enabled() {
            return;
        }
        let error = error.into();
        eprintln!("NALAR_SMOKE_ERROR {error}");
        self.smoke_progress.fail(error.clone());
        *self
            .smoke_failure
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(error);
    }

    #[cfg(target_os = "windows")]
    fn query_system(&mut self, owner: Result<usize, String>) -> Vec<Intent> {
        if self.system_query_requested {
            return Vec::new();
        }
        self.system_query_requested = true;
        let theme = self.host.system_theme().map_err(|error| error.message);
        let accent = self.host.accent_color().map_err(|error| error.message);
        let dpi = match owner {
            Ok(owner) => self
                .host
                .dpi_scale_for(WindowId(owner))
                .map_err(|error| error.message),
            Err(error) => Err(error),
        };
        vec![
            Intent::SystemThemeQueried(theme),
            Intent::SystemAccentQueried(accent),
            Intent::SystemDpiQueried(dpi),
        ]
    }

    #[cfg(not(target_os = "windows"))]
    fn query_system(&mut self) -> Vec<Intent> {
        if self.system_query_requested {
            return Vec::new();
        }
        self.system_query_requested = true;
        // The initial explicit egui fallback remains; non-Windows has no native system query claim.
        Vec::new()
    }

    #[cfg(target_os = "windows")]
    fn capture_system_evidence(
        &self,
        capture_revision: u64,
    ) -> Result<Option<SystemEvidence>, crate::host::HostError> {
        let required = self.smoke.enabled();
        if self.state.theme != ThemeChoice::System
            || self.state.accent_override
            || !self.state.system_theme_applied
        {
            return if required {
                Err(crate::host::HostError::new(
                    "smoke capture requires an applied, unoverridden system theme/accent",
                ))
            } else {
                Ok(None)
            };
        }
        let (Some(theme), Some(accent), Some(application), Some(dpi_scale)) = (
            self.state.system_theme.clone(),
            self.state.system_accent,
            self.state.accent_application.clone(),
            self.state.system_dpi_scale,
        ) else {
            return if required {
                Err(crate::host::HostError::new(
                    "smoke capture is missing theme, accent, application, or DPI query results",
                ))
            } else {
                Ok(None)
            };
        };
        if application.source != AccentSource::System {
            return if required {
                Err(crate::host::HostError::new(
                    "smoke capture requires a system-sourced accent application",
                ))
            } else {
                Ok(None)
            };
        }
        let context = self.host.context();
        let native_pixels_per_point = context.native_pixels_per_point().ok_or_else(|| {
            crate::host::HostError::new(
                "eframe did not provide native_pixels_per_point for the real owner window",
            )
        })?;
        let pixels_per_point = context.pixels_per_point();
        let zoom_factor = context.zoom_factor();
        if !dpi_scale.is_finite()
            || dpi_scale <= 0.0
            || !native_pixels_per_point.is_finite()
            || native_pixels_per_point <= 0.0
            || !pixels_per_point.is_finite()
            || pixels_per_point <= 0.0
            || !zoom_factor.is_finite()
            || zoom_factor <= 0.0
            || !self.state.font_scale.is_finite()
            || self.state.font_scale <= 0.0
        {
            return Err(crate::host::HostError::new(
                "eframe returned invalid native/zoom pixels-per-point diagnostics",
            ));
        }
        let visuals = context.global_style().visuals.clone();
        let expected_visuals = expected_system_visuals(&theme, &application);
        let expected_style_theme = if expected_visuals.dark_mode {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        let active_style_theme = context.theme();
        let active_slot_matches = context.style_of(active_style_theme).visuals == visuals;
        let mut observed_theme_only = visuals.clone();
        observed_theme_only.selection = expected_visuals.selection;
        observed_theme_only.hyperlink_color = expected_visuals.hyperlink_color;
        let theme_applied = active_style_theme == expected_style_theme
            && active_slot_matches
            && observed_theme_only == expected_visuals;
        let observed_roles = style_role_snapshot(&visuals);
        let observed_selection_background = color32_to_rgba(visuals.selection.bg_fill);
        let observed_selection_foreground = color32_to_rgba(visuals.selection.stroke.color);
        let observed_hyperlink = color32_to_rgba(visuals.hyperlink_color);
        let observed_panel_fill = color32_to_rgba(visuals.panel_fill);
        let observed_text = color32_to_rgba(visuals.widgets.noninteractive.fg_stroke.color);
        let model_accent = Rgba::rgb(
            self.state.accent[0],
            self.state.accent[1],
            self.state.accent[2],
        );
        let dark_style = context.style_of(egui::Theme::Dark);
        let light_style = context.style_of(egui::Theme::Light);
        let dark_accent_applied = accent_colors_match(&dark_style.visuals, &application);
        let light_accent_applied = accent_colors_match(&light_style.visuals, &application);
        let alternate_style_accent_applied = match expected_style_theme {
            egui::Theme::Dark => light_accent_applied,
            egui::Theme::Light => dark_accent_applied,
        };
        let accent_applied = accent_colors_match(&visuals, &application)
            && visuals.selection.stroke.width == expected_visuals.selection.stroke.width
            && dark_accent_applied
            && light_accent_applied
            && model_accent == application.model_accent;
        if required && (!theme_applied || !accent_applied) {
            return Err(crate::host::HostError::new(format!(
                "system readback does not match the host decision (theme={theme_applied}, accent={accent_applied})"
            )));
        }
        Ok(Some(SystemEvidence {
            // This exact value travels in CaptureRequest and is checked again by the worker.
            revision: capture_revision,
            theme_applied,
            accent_applied,
            theme,
            accent,
            dpi_scale,
            native_pixels_per_point,
            pixels_per_point,
            zoom_factor,
            font_scale: self.state.font_scale,
            application,
            model_accent,
            observed_selection_background,
            observed_selection_foreground,
            observed_hyperlink,
            observed_panel_fill,
            observed_text,
            observed_roles,
            alternate_style_accent_applied,
        }))
    }

    fn adapter_summary(&self) -> String {
        let records = lock_log(&self.adapter_log);
        records
            .iter()
            .find(|record| record.selected)
            .or_else(|| records.last())
            .map_or_else(
                || "pending".to_owned(),
                |record| {
                    format!(
                        "{} · {} · {} · {}",
                        record.name, record.backend, record.device_type, record.driver
                    )
                },
            )
    }

    fn report_adapters(&mut self) {
        let records = lock_log(&self.adapter_log).clone();
        if records.is_empty() {
            return;
        }
        self.diagnostics.adapter = self.adapter_summary();
        if !self.adapter_reported {
            match self.host.report_adapters(records) {
                Ok(()) => self.adapter_reported = true,
                Err(error) => self.record_error(error),
            }
        }
    }

    fn poll_events(&mut self) -> Vec<Intent> {
        let mut intents = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            match event {
                HostEvent::ArtifactWritten {
                    kind,
                    path,
                    sha256,
                    revision,
                } => {
                    let message = format!(
                        "{kind} rev={revision} path={} sha256={sha256}",
                        path.display()
                    );
                    self.state.notice = Notice::Artifact(message.clone());
                    self.diagnostics.host_reports.push(message);
                    if self.smoke.enabled() && kind == "Clipboard" {
                        match self.smoke_progress.clipboard_written(revision) {
                            Ok(_) => {}
                            Err(error) => self.fail_smoke(error),
                        }
                    }
                }
                HostEvent::CaptureWritten {
                    revision,
                    png_path,
                    png_sha256,
                    metadata_path,
                    system_path,
                    system_sha256,
                } => {
                    let message = format!(
                        "Capture rev={revision} png={} sha256={png_sha256} metadata={} system={:?} system_sha256={:?}",
                        png_path.display(),
                        metadata_path.display(),
                        system_path,
                        system_sha256,
                    );
                    self.state.notice = Notice::Artifact(message.clone());
                    self.diagnostics.host_reports.push(message);
                    if self.smoke.enabled() {
                        #[cfg(target_os = "windows")]
                        if system_path.is_none() || system_sha256.is_none() {
                            self.fail_smoke(format!(
                                "capture rev={revision} acknowledged without system evidence"
                            ));
                        }
                        match self.smoke_progress.capture_written(revision) {
                            Ok(_) => {}
                            Err(error) => self.fail_smoke(error),
                        }
                    }
                }
                HostEvent::ArtifactFailed { revision, error } => {
                    let message = format!("artifact rev={revision} failed: {error}");
                    self.state.notice = Notice::Error(message.clone());
                    self.diagnostics.host_reports.push(message.clone());
                    self.fail_smoke(message);
                }
                HostEvent::DocumentRead { result } => match result {
                    Ok(document) => intents.push(Intent::DropDocument(document)),
                    Err(error) => {
                        eprintln!("NALAR_DOCUMENT_ERROR {error}");
                        self.fail_smoke(format!("document read failed: {error}"));
                        intents.push(Intent::DocumentError(error));
                    }
                },
                HostEvent::SecondWindowOpened {
                    generation,
                    hwnd,
                    process_id,
                } => {
                    if generation == 0 || hwnd == 0 || process_id != std::process::id() {
                        let error = format!(
                            "invalid native second-window Opened identity: generation={generation} hwnd={hwnd} process={process_id} current={}",
                            std::process::id()
                        );
                        self.record_error(crate::host::HostError::new(error.clone()));
                        intents.push(Intent::SecondWindowFailed {
                            generation,
                            hwnd,
                            error,
                        });
                    } else {
                        intents.push(Intent::SecondWindowOpened { generation, hwnd });
                        self.record_report(HostReport {
                            capability: HostCapability::Native,
                            message: format!(
                                "native second-window generation {generation} Opened acknowledged for HWND {hwnd} in this process; UIA and lifecycle readback remain separate"
                            ),
                        });
                    }
                }
                HostEvent::SecondWindowClosed { generation, hwnd } => {
                    if generation == 0 || hwnd == 0 {
                        let error = format!(
                            "invalid native second-window Closed identity: generation={generation} hwnd={hwnd}"
                        );
                        self.record_error(crate::host::HostError::new(error.clone()));
                        intents.push(Intent::SecondWindowFailed {
                            generation,
                            hwnd,
                            error,
                        });
                    } else {
                        #[cfg(target_os = "windows")]
                        self.host.note_second_window_closed(generation);
                        intents.push(Intent::SecondWindowClosed { generation, hwnd });
                        self.record_report(HostReport {
                            capability: HostCapability::Native,
                            message: format!(
                                "native second-window generation {generation} WM_DESTROY observed for HWND {hwnd}; main-window survival is verified separately"
                            ),
                        });
                    }
                }
                HostEvent::SecondWindowFailed {
                    generation,
                    hwnd,
                    error,
                } => {
                    #[cfg(target_os = "windows")]
                    self.host.note_second_window_failed(generation);
                    self.record_error(crate::host::HostError::new(error.clone()));
                    intents.push(Intent::SecondWindowFailed {
                        generation,
                        hwnd,
                        error,
                    });
                }
            }
        }
        intents
    }

    fn sync_host(&mut self, pending: &mut Vec<Intent>) {
        if self.last_theme != self.state.theme {
            if cfg!(target_os = "windows") && self.state.theme == ThemeChoice::System {
                match self.host.system_theme() {
                    Ok(theme) => pending.push(Intent::SystemThemeQueried(Ok(theme))),
                    Err(error) => {
                        self.record_error(error.clone());
                        pending.push(Intent::SystemThemeQueried(Err(error.message)));
                    }
                }
            } else {
                match self.host.apply_theme(self.state.theme) {
                    Ok(report) => self.record_report(report),
                    Err(error) => {
                        self.record_error(error.clone());
                        pending.push(Intent::HostError(error.message));
                    }
                }
            }
            self.last_theme = self.state.theme;
        }
        if self.last_font_scale != self.state.font_scale {
            match self.host.apply_font_scale(self.state.font_scale) {
                Ok(report) => self.record_report(report),
                Err(error) => {
                    self.record_error(error.clone());
                    pending.push(Intent::HostError(error.message));
                }
            }
            self.last_font_scale = self.state.font_scale;
        }
        if self.last_renderer != self.state.renderer {
            self.record_report(HostReport {
                capability: HostCapability::Requested,
                message: format!(
                    "renderer preference {} saved; restart with NALAR_RENDERER={} to change the actual backend",
                    self.state.renderer.as_str(),
                    self.state.renderer.as_str()
                ),
            });
            self.last_renderer = self.state.renderer;
        }
    }

    fn execute_effect(&mut self, effect: Effect, pending: &mut Vec<Intent>) {
        match effect {
            Effect::None => {}
            Effect::Copy(payload, cell_count) => {
                #[cfg(target_os = "windows")]
                if self.smoke.enabled() {
                    self.smoke_progress.clipboard_requested(self.state.revision);
                }
                match self.host.copy_clipboard(payload, self.state.revision) {
                    Ok(report) => {
                        if report.capability == HostCapability::Native {
                            pending.push(Intent::CopySucceeded(cell_count));
                        }
                        self.record_report(report);
                    }
                    Err(error) => {
                        self.record_error(error.clone());
                        pending.push(Intent::HostError(error.message));
                    }
                }
            }
            Effect::OpenFileDialog => match self.host.open_file_dialog() {
                Ok(path) => {
                    eprintln!("NALAR_DIALOG_RESULT {path:?}");
                    pending.push(Intent::FileDialogResult(Ok(path)));
                }
                Err(error) => {
                    self.record_error(error.clone());
                    pending.push(Intent::HostError(error.message));
                }
            },
            Effect::ReadFile(path) => match self.host.read_file(&path) {
                Ok(report) => self.record_report(report),
                Err(error) => {
                    self.record_error(error.clone());
                    pending.push(Intent::DocumentError(error.message));
                }
            },
            Effect::ApplyAccent(accent) => match self.host.apply_accent(accent) {
                Ok(application) => {
                    self.record_report(HostReport {
                        capability: HostCapability::Emulated,
                        message: application.message.clone(),
                    });
                    pending.push(Intent::AccentApplied(Ok(application)));
                }
                Err(error) => {
                    self.record_error(error.clone());
                    pending.push(Intent::AccentApplied(Err(error.message)));
                }
            },
            Effect::ApplySystemTheme(theme) => match self.host.apply_system_theme(theme) {
                Ok(report) => {
                    self.record_report(report);
                    pending.push(Intent::SystemThemeApplied(Ok(())));
                }
                Err(error) => {
                    self.record_error(error.clone());
                    pending.push(Intent::SystemThemeApplied(Err(error.message)));
                }
            },
            Effect::ApplySystemAccent(accent) => match self.host.apply_system_accent(accent) {
                Ok(application) => {
                    self.record_report(HostReport {
                        capability: HostCapability::Partial,
                        message: application.message.clone(),
                    });
                    pending.push(Intent::SystemAccentApplied(Ok(application)));
                }
                Err(error) => {
                    self.record_error(error.clone());
                    pending.push(Intent::SystemAccentApplied(Err(error.message)));
                }
            },
            Effect::ExportSvg(svg) => {
                let revision = self.state.revision;
                match self.host.export_svg(svg, revision) {
                    Ok(report) => self.record_report(report),
                    Err(error) => {
                        self.record_error(error.clone());
                        pending.push(Intent::HostError(error.message));
                    }
                }
            }
            Effect::Capture(mut request) => {
                request.adapter = self.adapter_summary();
                #[cfg(target_os = "windows")]
                match self.capture_system_evidence(request.revision) {
                    Ok(system) => request.system = system.map(Box::new),
                    Err(error) => {
                        self.record_error(error.clone());
                        self.fail_smoke(error.message.clone());
                        pending.push(Intent::HostError(error.message));
                        return;
                    }
                }
                if self.smoke.enabled() {
                    self.smoke_progress.capture_requested(request.revision);
                }
                match self.host.capture(request) {
                    Ok(report) => self.record_report(report),
                    Err(error) => {
                        self.record_error(error.clone());
                        self.fail_smoke(error.message.clone());
                        pending.push(Intent::HostError(error.message));
                    }
                }
            }
            Effect::OpenSecondWindow(generation) => {
                #[cfg(target_os = "windows")]
                match self
                    .host
                    .open_second_window(self.state.locale, generation)
                {
                    Ok(report) => self.record_report(report),
                    Err(error) => {
                        let message = error.message.clone();
                        self.record_error(error);
                        pending.push(Intent::SecondWindowFailed {
                            generation,
                            hwnd: 0,
                            error: message,
                        });
                    }
                }
                #[cfg(not(target_os = "windows"))]
                self.record_report(HostReport {
                    capability: HostCapability::Requested,
                    message: format!(
                        "second viewport generation {generation} requested through egui; native Snap Layouts is unverified"
                    ),
                });
            }
            Effect::CloseSecondWindow(generation) => {
                #[cfg(target_os = "windows")]
                match self.host.close_second_window(generation) {
                    Ok(report) => self.record_report(report),
                    Err(error) => {
                        self.record_error(error.clone());
                        pending.push(Intent::HostError(error.message));
                    }
                }
                #[cfg(not(target_os = "windows"))]
                let _ = generation;
            }
        }
    }

    fn process_intents(&mut self, intents: Vec<Intent>) {
        let mut pending = intents;
        let mut index = 0;
        while index < pending.len() {
            let intent = pending[index].clone();
            index += 1;
            let effects = reduce(&mut self.state, intent);
            for effect in effects {
                self.execute_effect(effect, &mut pending);
            }
            self.sync_host(&mut pending);
        }
    }
}

impl eframe::App for PrototypeApp {
    fn ui(&mut self, root: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        let started = Instant::now();
        #[cfg(target_os = "windows")]
        {
            let owner = crate::native_window::owner_from_frame(frame);
            self.host.set_native_owner(owner.clone());
            let intents = self.query_system(owner);
            self.process_intents(intents);
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = frame;
            let intents = self.query_system();
            self.process_intents(intents);
        }
        // Apply worker events before painting so a loaded document is visible in the captured frame.
        let pending = self.poll_events();
        self.process_intents(pending);
        self.report_adapters();
        let mut intents = Vec::new();
        self.diagnostics.visible_cells =
            ui::show(root, &self.state, &self.diagnostics, &mut intents);
        if self.smoke == SmokeMode::Dialog && !self.smoke_dialog_requested {
            self.smoke_dialog_requested = true;
            intents.push(Intent::OpenFileDialog);
        }
        let capture_ready = self.smoke != SmokeMode::Dialog || self.state.document.is_some();
        if self.smoke.enabled() && capture_ready && !self.smoke_capture_requested {
            self.smoke_capture_requested = true;
            #[cfg(target_os = "windows")]
            intents.push(Intent::CopyVisible);
            intents.push(Intent::ExportPng);
        }
        self.process_intents(intents);
        let pending = self.poll_events();
        self.process_intents(pending);
        if self.smoke.enabled() && self.smoke_progress.close_requested() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        self.diagnostics.frame_count = self.diagnostics.frame_count.saturating_add(1);
        self.diagnostics.last_callback_ms = started.elapsed().as_secs_f64() * 1000.0;
        self.diagnostics.repaint_causes = format!("{:?}", ctx.repaint_causes());
        let idle = self.diagnostics.frame_count > 2
            && ctx.input(|input| input.events.is_empty())
            && !ctx.has_requested_repaint();
        if idle {
            self.diagnostics.idle_frame_count = self.diagnostics.idle_frame_count.saturating_add(1);
        }
    }
}

pub fn run() -> Result<(), String> {
    let renderer = preference_from_env()?;
    let smoke = smoke_from_env()?;
    let output_dir = std::env::var_os("NALAR_EVIDENCE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/a009-prototype"));
    let adapter_log = AdapterLog::default();
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default()
            .with_title("Nalar — A-009 eframe candidate")
            .with_decorations(true)
            .with_drag_and_drop(true)
            .with_inner_size(egui::vec2(1280.0, 800.0))
            .with_min_inner_size(egui::vec2(640.0, 480.0)),
        wgpu_options: wgpu_configuration(renderer, Arc::clone(&adapter_log)),
        system_font_fallback: false,
        ..eframe::NativeOptions::default()
    };
    let app_log = Arc::clone(&adapter_log);
    let smoke_failure = SmokeFailure::default();
    let app_smoke_failure = Arc::clone(&smoke_failure);
    eframe::run_native(
        "Nalar A-009",
        options,
        Box::new(move |creation| {
            let app = PrototypeApp::new(
                creation.egui_ctx.clone(),
                output_dir,
                renderer,
                app_log,
                smoke,
                app_smoke_failure,
            )
            .map_err(std::io::Error::other)?;
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| error.to_string())?;
    if let Some(error) = smoke_failure
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
    {
        return Err(format!("smoke evidence failed: {error}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_rank_prefers_hardware_then_software_and_dx12_then_vulkan() {
        let dx12_cpu = wgpu::AdapterInfo::new(wgpu::DeviceType::Cpu, wgpu::Backend::Dx12);
        let vulkan_cpu = wgpu::AdapterInfo::new(wgpu::DeviceType::Cpu, wgpu::Backend::Vulkan);
        let dx12_gpu = wgpu::AdapterInfo::new(wgpu::DeviceType::DiscreteGpu, wgpu::Backend::Dx12);
        let vulkan_gpu =
            wgpu::AdapterInfo::new(wgpu::DeviceType::DiscreteGpu, wgpu::Backend::Vulkan);
        let rank = |info: &wgpu::AdapterInfo| adapter_rank(info, RendererPreference::Auto, true);
        assert!(rank(&dx12_gpu) < rank(&vulkan_gpu));
        assert!(rank(&vulkan_gpu) < rank(&dx12_cpu));
        assert!(rank(&dx12_cpu) < rank(&vulkan_cpu));
        assert_eq!(
            adapter_rank(&dx12_gpu, RendererPreference::Software, true),
            None
        );
        assert!(adapter_rank(&dx12_cpu, RendererPreference::Software, true).is_some());
        assert_eq!(
            adapter_rank(&dx12_gpu, RendererPreference::Vulkan, true),
            None
        );
    }

    #[test]
    fn smoke_mode_parser_is_explicit_and_fail_closed() {
        assert_eq!(SmokeMode::parse("0"), Some(SmokeMode::Disabled));
        assert_eq!(SmokeMode::parse("1"), Some(SmokeMode::Launch));
        assert_eq!(SmokeMode::parse("launch"), Some(SmokeMode::Launch));
        assert_eq!(SmokeMode::parse("dialog"), Some(SmokeMode::Dialog));
        assert_eq!(SmokeMode::parse("true"), None);
        assert_eq!(SmokeMode::parse(""), None);
        assert!(!SmokeMode::Disabled.enabled());
        assert!(SmokeMode::Launch.enabled());
        assert!(SmokeMode::Dialog.enabled());
    }

    #[test]
    fn invalid_renderer_environment_is_fail_closed() {
        // Parsing itself is tested without mutating the process environment in parallel tests.
        assert_eq!(
            RendererPreference::parse("warp"),
            Some(RendererPreference::Software)
        );
        assert_eq!(RendererPreference::parse("gl"), None);
    }

    #[test]
    fn smoke_waits_for_both_worker_acknowledgements() {
        let mut progress = SmokeProgress::default();
        progress.clipboard_requested(4);
        progress.capture_requested(5);
        assert!(!progress.close_requested());
        assert!(
            !progress
                .capture_written(5)
                .expect("matching capture revision")
        );
        assert!(!progress.close_requested());
        assert!(
            progress
                .clipboard_written(4)
                .expect("matching clipboard revision")
        );
        assert!(progress.close_requested());
    }

    #[test]
    fn smoke_rejects_stale_and_mismatched_acknowledgements() {
        let mut progress = SmokeProgress::default();
        progress.capture_requested(9);
        assert!(progress.capture_written(8).is_err());
        assert!(!progress.close_requested());
        progress.clipboard_requested(10);
        assert!(progress.clipboard_written(11).is_err());
        progress.fail("write failed".to_owned());
        assert!(progress.close_requested());
        assert!(!progress.ready());
    }
}
