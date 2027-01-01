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
use egui::{Color32, Stroke, ThemePreference, ViewportId};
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
    fn copy_clipboard(
        &mut self,
        payload: ClipboardPayload,
        revision: u64,
    ) -> Result<HostReport, HostError>;
    fn open_file_dialog(&mut self) -> Result<Option<PathBuf>, HostError>;
    /// Queues file I/O and returns its result later through `HostEvent::DocumentRead`.
    fn read_file(&mut self, path: &Path) -> Result<HostReport, HostError>;
    fn apply_theme(&mut self, theme: ThemeChoice) -> Result<HostReport, HostError>;
    fn apply_accent(&mut self, accent: [u8; 3]) -> Result<HostReport, HostError>;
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
    ArtifactFailed {
        revision: u64,
        error: String,
    },
    DocumentRead {
        result: Result<DocumentInput, String>,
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
                artifact_event(revision, write_png(&output_dir, image, &request))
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

fn write_png(
    output_dir: &Path,
    image: Arc<egui::ColorImage>,
    request: &CaptureRequest,
) -> Result<(String, PathBuf, String), String> {
    std::fs::create_dir_all(output_dir)
        .map_err(|error| format!("cannot create {}: {error}", output_dir.display()))?;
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
    let (kind, path, hash) = write_and_describe("PNG", &path, &bytes, request.revision)?;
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
    let metadata = format!(
        "{{\"kind\":\"rendered-png\",\"revision\":{},\"renderer\":\"{}\",\"adapter\":{},\"locale\":\"{}\",\"font_scale\":{},\"width\":{},\"height\":{},\"sha256\":\"{}\",\"document\":{},\"note\":\"real eframe readback; not a hardware performance claim\"}}\n",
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
        document,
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
    use std::time::Duration;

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
}
