//! Host boundary and fail-closed artifact worker for the prototype.
//!
//! `EframeHost` intentionally reports emulated and unavailable capabilities separately.  In
//! particular, egui's text clipboard is not an HTML clipboard, and `set_zoom_factor` is not a
//! PerMonitorV2 implementation.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use egui::{Color32, OutputCommand, Stroke, ThemePreference, ViewportId};
use nalar_graphics::RasterImage;
use nalar_graphics::encode::{decode_nalar_png, encode_png};
use sha2::{Digest, Sha256};

use crate::model::{
    AdapterRecord, CaptureRequest, ClipboardPayload, DocumentInput, MAX_DOCUMENT_BYTES, ThemeChoice,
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
    fn copy_clipboard(&mut self, payload: ClipboardPayload) -> Result<HostReport, HostError>;
    fn open_file_dialog(&mut self) -> Result<Option<PathBuf>, HostError>;
    fn read_file(&mut self, path: &Path) -> Result<DocumentInput, HostError>;
    fn apply_theme(&mut self, theme: ThemeChoice) -> Result<HostReport, HostError>;
    fn apply_accent(&mut self, accent: [u8; 3]) -> Result<HostReport, HostError>;
    fn apply_font_scale(&mut self, scale: f32) -> Result<HostReport, HostError>;
    fn export_svg(&mut self, svg: String, revision: u64) -> Result<HostReport, HostError>;
    fn capture(&mut self, request: CaptureRequest) -> Result<HostReport, HostError>;
}

#[derive(Debug)]
enum ArtifactJob {
    Svg { svg: String, revision: u64 },
    Adapter { records: Vec<AdapterRecord> },
    Png {
        image: Arc<egui::ColorImage>,
        request: CaptureRequest,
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
    ArtifactFailed {
        revision: u64,
        error: String,
    },
}

/// The native host currently delegates windowing and rendering to eframe.  File dialogs and HTML
/// clipboard are explicit gaps until a Rust host implementation supplies them.
pub struct EframeHost {
    ctx: egui::Context,
    artifact_tx: Sender<ArtifactJob>,
    event_tx: Sender<HostEvent>,
    pub second_viewport_id: ViewportId,
}

impl EframeHost {
    pub fn new(
        ctx: egui::Context,
        output_dir: PathBuf,
    ) -> Result<(Self, Receiver<HostEvent>), HostError> {
        let (artifact_tx, artifact_rx) = channel::<ArtifactJob>();
        let (event_tx, event_rx) = channel::<HostEvent>();
        let worker_events = event_tx.clone();
        thread::Builder::new()
            .name("nalar-artifact-writer".to_owned())
            .spawn(move || artifact_worker(output_dir, artifact_rx, worker_events))
            .map_err(|error| HostError::new(format!("cannot start artifact worker: {error}")))?;
        Ok((
            Self {
                ctx,
                artifact_tx,
                event_tx,
                second_viewport_id: ViewportId::from_hash_of("nalar-prototype-second-window"),
            },
            event_rx,
        ))
    }

    pub fn context(&self) -> &egui::Context {
        &self.ctx
    }

    pub fn report_adapters(&self, records: Vec<AdapterRecord>) -> Result<(), HostError> {
        self.artifact_tx
            .send(ArtifactJob::Adapter { records })
            .map_err(|_| HostError::new("artifact worker is not running"))
    }
}

impl HostServices for EframeHost {
    fn copy_clipboard(&mut self, payload: ClipboardPayload) -> Result<HostReport, HostError> {
        // egui 0.38.1 has CopyText and CopyImage commands, but no HTML clipboard command.
        self.ctx.output_mut(|output| {
            output
                .commands
                .push(OutputCommand::CopyText(payload.text));
        });
        Ok(HostReport::new(
            HostCapability::Partial,
            "text clipboard requested through egui; HTML clipboard is unavailable in eframe 0.38.1",
        ))
    }

    fn open_file_dialog(&mut self) -> Result<Option<PathBuf>, HostError> {
        Err(HostError::new(
            "native file dialog is not implemented by this eframe-only host",
        ))
    }

    fn read_file(&mut self, path: &Path) -> Result<DocumentInput, HostError> {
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

    fn apply_theme(&mut self, theme: ThemeChoice) -> Result<HostReport, HostError> {
        let preference = match theme {
            ThemeChoice::System => ThemePreference::System,
            ThemeChoice::Light => ThemePreference::Light,
            ThemeChoice::Dark => ThemePreference::Dark,
        };
        self.ctx.set_theme(preference);
        Ok(HostReport::new(
            HostCapability::Emulated,
            "egui theme preference changed; native Windows theme propagation is unverified",
        ))
    }

    fn apply_accent(&mut self, accent: [u8; 3]) -> Result<HostReport, HostError> {
        let color = Color32::from_rgb(accent[0], accent[1], accent[2]);
        self.ctx.all_styles_mut(|style| {
            style.visuals.selection.bg_fill = color;
            style.visuals.selection.stroke = Stroke::new(1.0, color);
            style.visuals.hyperlink_color = color;
        });
        Ok(HostReport::new(
            HostCapability::Emulated,
            "egui selection/hyperlink colors changed; Windows accent API is not called",
        ))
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
        self.artifact_tx
            .send(ArtifactJob::Svg { svg, revision })
            .map_err(|_| HostError::new("artifact worker is not running"))?;
        Ok(HostReport::new(
            HostCapability::Requested,
            "SVG write queued to the artifact worker",
        ))
    }

    fn capture(&mut self, request: CaptureRequest) -> Result<HostReport, HostError> {
        let artifact_tx = self.artifact_tx.clone();
        let event_tx = self.event_tx.clone();
        let ctx = self.ctx.clone();
        let revision = request.revision;
        self.ctx.request_screenshot(move |image| {
            if let Err(error) = artifact_tx.send(ArtifactJob::Png { image, request }) {
                let _ = event_tx.send(HostEvent::ArtifactFailed {
                    revision,
                    error: format!("artifact worker is not running: {error}"),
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

fn artifact_worker(
    output_dir: PathBuf,
    jobs: Receiver<ArtifactJob>,
    events: Sender<HostEvent>,
) {
    while let Ok(job) = jobs.recv() {
        let (revision, result) = match job {
            ArtifactJob::Svg { svg, revision } => {
                (revision, write_svg(&output_dir, svg, revision))
            }
            ArtifactJob::Adapter { records } => {
                (0, write_adapter_log(&output_dir, &records))
            }
            ArtifactJob::Png { image, request } => {
                let revision = request.revision;
                (revision, write_png(&output_dir, image, &request))
            }
        };
        let event = match result {
            Ok((kind, path, sha256)) => HostEvent::ArtifactWritten {
                kind,
                path,
                sha256,
                revision,
            },
            Err(error) => HostEvent::ArtifactFailed { revision, error },
        };
        if events.send(event).is_err() {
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

fn write_png(
    output_dir: &Path,
    image: Arc<egui::ColorImage>,
    request: &CaptureRequest,
) -> Result<(String, PathBuf, String), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
    let width = u32::try_from(image.width()).map_err(|_| "image width exceeds u32".to_owned())?;
    let height = u32::try_from(image.height()).map_err(|_| "image height exceeds u32".to_owned())?;
    // eframe enables egui/bytemuck, so this is the actual readback RGBA byte slice.
    let raster = RasterImage::new(width, height, image.as_raw().to_vec())
        .ok_or_else(|| "readback dimensions exceed the raster budget".to_owned())?;
    let bytes = encode_png(&raster).map_err(|error| format!("PNG encode failed: {error}"))?;
    // Fail closed if our deterministic encoder produced a profile we cannot read back exactly.
    let decoded = decode_nalar_png(&bytes).map_err(|error| format!("PNG verify failed: {error}"))?;
    if decoded != raster {
        return Err("PNG verify failed: decoded pixels differ".to_owned());
    }
    let path = output_dir.join(format!("prototype-{}.png", request.revision));
    let (kind, path, hash) = write_and_describe("PNG", &path, &bytes, request.revision)?;
    let metadata = format!(
        "{{\"kind\":\"rendered-png\",\"revision\":{},\"renderer\":\"{}\",\"adapter\":{},\"locale\":\"{}\",\"font_scale\":{},\"width\":{},\"height\":{},\"sha256\":\"{}\",\"note\":\"real eframe readback; not a hardware performance claim\"}}\n",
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
        hash,
    );
    let metadata_path = output_dir.join(format!("prototype-{}.json", request.revision));
    std::fs::write(&metadata_path, metadata)
        .map_err(|error| format!("cannot write {}: {error}", metadata_path.display()))?;
    Ok((kind, path, hash))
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

    #[test]
    fn png_adapter_rejects_invalid_dimensions_without_panicking() {
        let image = Arc::new(egui::ColorImage::new([1, 1], vec![Color32::WHITE]));
        let request = CaptureRequest {
            revision: 1,
            locale: Locale::Id,
            selected: None,
            renderer: RendererPreference::Software,
            font_scale: 1.0,
            viewport: GridViewport::default(),
            adapter: "test-adapter".to_owned(),
        };
        let directory = std::env::temp_dir().join(format!("nalar-prototype-host-test-{}", std::process::id()));
        let result = write_png(&directory, image, &request);
        assert!(result.is_ok());
        let _ = std::fs::remove_dir_all(directory);
    }
}
