#![cfg(target_os = "windows")]

//! Launches the real prototype binary and verifies fresh renderer-readback evidence on the runner.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use nalar_graphics::encode::decode_nalar_png;
use nalar_prototype::clipboard::encode_payload;
use nalar_prototype::model::ClipboardPayload;
use nalar_prototype::system::{FALLBACK_ACCENT, Rgba, SystemTheme, contrast_ratio};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[path = "support/native_dialog_driver.rs"]
mod native_dialog_driver;
#[path = "support/native_uia_driver.rs"]
mod native_uia_driver;

const SMOKE_TIMEOUT: Duration = Duration::from_secs(120);
const DIALOG_TIMEOUT: Duration = Duration::from_secs(45);
static OS_SMOKE_LOCK: Mutex<()> = Mutex::new(());

fn os_smoke_lock() -> MutexGuard<'static, ()> {
    OS_SMOKE_LOCK
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn target_triple() -> &'static str {
    match std::env::consts::ARCH {
        "x86_64" => "x86_64-pc-windows-msvc",
        "aarch64" => "aarch64-pc-windows-msvc",
        other => panic!("unsupported Windows prototype architecture: {other}"),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn rgba_value(value: &Value) -> Rgba {
    let channel = |name: &str| {
        u8::try_from(
            value[name]
                .as_u64()
                .unwrap_or_else(|| panic!("system colour channel {name} is missing: {value}")),
        )
        .expect("system colour channel fits u8")
    };
    Rgba::new(channel("r"), channel("g"), channel("b"), channel("a"))
}

fn assert_rgba(value: &Value, expected: Rgba) {
    assert_eq!(
        rgba_value(value),
        expected,
        "system colour mismatch: {value}"
    );
}

fn assert_widget_role(
    value: &Value,
    background: Rgba,
    weak_background: Rgba,
    foreground: Rgba,
    border: Rgba,
) {
    assert_rgba(&value["background"], background);
    assert_rgba(&value["weak_background"], weak_background);
    assert_rgba(&value["foreground"], foreground);
    assert_rgba(&value["border"], border);
}

fn assert_theme(value: &Value, expected: &SystemTheme) {
    assert_eq!(value["kind"].as_str(), Some(expected.kind()));
    if let SystemTheme::HighContrast(colors) = expected {
        assert_eq!(value["scheme"].as_str(), Some(colors.scheme.as_str()));
        assert_rgba(&value["window"], colors.window);
        assert_rgba(&value["window_text"], colors.window_text);
        assert_rgba(&value["button_face"], colors.button_face);
        assert_rgba(&value["button_text"], colors.button_text);
        assert_rgba(&value["gray_text"], colors.gray_text);
        assert_rgba(&value["highlight"], colors.highlight);
        assert_rgba(&value["highlight_text"], colors.highlight_text);
        assert_rgba(&value["hotlight"], colors.hotlight);
    }
}

fn finite_number(value: &Value, field: &str) -> f64 {
    let number = value
        .as_f64()
        .unwrap_or_else(|| panic!("system evidence field {field} is not a number: {value}"));
    assert!(number.is_finite(), "system evidence {field} is not finite");
    number
}

fn verify_system_evidence(
    evidence_dir: &Path,
    triple: &str,
    lane: &str,
    capture_revision: u64,
    metadata: &Value,
) {
    let path = evidence_dir.join("system.json");
    let bytes = std::fs::read(&path).expect("read fresh native system evidence");
    let system: Value = serde_json::from_slice(&bytes).expect("parse native system evidence");
    let system_hash = sha256_hex(&bytes);
    assert_eq!(
        metadata["revision"].as_u64(),
        Some(capture_revision),
        "PNG metadata revision must identify the capture"
    );
    assert_eq!(
        metadata["system"], system,
        "PNG metadata and system.json must contain the same explicit snapshot"
    );
    assert_eq!(
        metadata["system_sha256"].as_str(),
        Some(system_hash.as_str()),
        "PNG metadata must bind the exact system.json bytes"
    );
    assert_eq!(system["kind"].as_str(), Some("native-system-snapshot"));
    assert_eq!(system["theme_applied"].as_bool(), Some(true));
    assert_eq!(system["accent_applied"].as_bool(), Some(true));
    assert_eq!(
        system["revision"].as_u64(),
        Some(capture_revision),
        "system snapshot and PNG must belong to the same capture revision"
    );

    // Independent read-only OS queries after application exit. A missing/stale/fabricated child
    // report therefore cannot substitute for the real system services.
    let expected_theme =
        nalar_prototype::native_system::query_system_theme().expect("independent theme query");
    let expected_accent =
        nalar_prototype::native_system::query_accent_color().expect("independent accent query");
    assert_theme(&system["theme"], &expected_theme);
    assert_rgba(&system["accent"], expected_accent);

    let dpi_scale = finite_number(&system["dpi_scale"], "dpi_scale");
    let native_ppp = finite_number(
        &system["native_pixels_per_point"],
        "native_pixels_per_point",
    );
    let pixels_per_point = finite_number(&system["pixels_per_point"], "pixels_per_point");
    let zoom = finite_number(&system["zoom_factor"], "zoom_factor");
    let font_scale = finite_number(&system["font_scale"], "font_scale");
    assert!(dpi_scale > 0.0 && native_ppp > 0.0 && pixels_per_point > 0.0 && zoom > 0.0);
    let native_dpi = dpi_scale * 96.0;
    assert!(
        (native_dpi - native_dpi.round()).abs() < 0.02,
        "DPI scale does not map to an integer Windows DPI: {native_dpi}"
    );
    assert!(
        (dpi_scale - native_ppp).abs() <= 0.0001 * dpi_scale.max(1.0),
        "native DPI {dpi_scale} differs from eframe native pixels-per-point {native_ppp}"
    );
    assert!(
        (pixels_per_point - native_ppp * zoom).abs() <= 0.0001 * pixels_per_point.max(1.0),
        "egui zoom relation is inconsistent: pixels={pixels_per_point}, native={native_ppp}, zoom={zoom}"
    );
    assert!(
        (font_scale - zoom).abs() <= 0.0001,
        "font scale and egui zoom diverged: font={font_scale}, zoom={zoom}"
    );

    let application = &system["application"];
    let observed = &system["observed"];
    assert_eq!(application["source"].as_str(), Some("system"));
    assert_eq!(
        observed["alternate_style_accent_applied"].as_bool(),
        Some(true),
        "the inactive dark/light style did not retain the accent decision"
    );
    assert!(observed["roles"].is_object());
    let candidate_used = application["candidate_used"]
        .as_bool()
        .expect("accent candidate decision");
    let contrast_theme = application["contrast_theme"]
        .as_bool()
        .expect("contrast-theme decision");
    let fallback = &application["fallback"];
    if candidate_used {
        assert!(
            fallback.is_null(),
            "an accepted candidate cannot have a fallback"
        );
    } else {
        let reason = fallback["reason"]
            .as_str()
            .expect("fallback reason must be explicit");
        assert!(!reason.is_empty());
        assert!(
            fallback["details"]
                .as_str()
                .is_some_and(|details| !details.is_empty()),
            "fallback measurements/details must be auditable"
        );
        if contrast_theme {
            assert_eq!(reason, "contrast-theme");
        } else {
            assert!(matches!(
                reason,
                "invalid-alpha" | "insufficient-contrast" | "multiple-checks"
            ));
        }
    }
    assert!(
        application["message"]
            .as_str()
            .is_some_and(|message| !message.is_empty()),
        "host decision must retain its diagnostic message"
    );
    for field in ["selection_background", "selection_foreground", "hyperlink"] {
        assert_eq!(
            rgba_value(&application[field]),
            rgba_value(&observed[field]),
            "host decision and egui readback differ for {field}"
        );
    }
    assert_rgba(
        &application["model_accent"],
        rgba_value(&system["model_accent"]),
    );

    if contrast_theme {
        let SystemTheme::HighContrast(colors) = &expected_theme else {
            panic!("contrast-theme application without a high-contrast query");
        };
        assert!(!candidate_used);
        assert_rgba(&application["selection_background"], colors.highlight);
        assert_rgba(&application["selection_foreground"], colors.highlight_text);
        assert_rgba(&application["hyperlink"], colors.hotlight);
        assert_rgba(&application["model_accent"], colors.highlight);
        assert_rgba(&observed["panel_fill"], colors.window);
        assert_rgba(&observed["text"], colors.window_text);
        let roles = &observed["roles"];
        assert_widget_role(
            &roles["noninteractive"],
            colors.window,
            colors.window,
            colors.window_text,
            colors.window_text,
        );
        assert_widget_role(
            &roles["inactive"],
            colors.button_face,
            colors.button_face,
            colors.button_text,
            colors.window_text,
        );
        for state in ["hovered", "active", "open"] {
            assert_widget_role(
                &roles[state],
                colors.highlight,
                colors.highlight,
                colors.highlight_text,
                colors.highlight_text,
            );
        }
        assert_rgba(&roles["code_background"], colors.window);
        assert_rgba(&roles["code_foreground"], colors.window_text);
        assert_rgba(&roles["grid_stripe"], colors.button_face);
        assert_rgba(&roles["table_stripe"], colors.button_face);
        assert_rgba(&roles["table_header"], colors.button_face);
        assert_rgba(&roles["table_hovered"], colors.highlight);
        assert_rgba(&roles["table_selected"], colors.highlight);
        assert_rgba(&roles["text_cursor"], colors.window_text);
        assert_eq!(roles["window_shadow_none"].as_bool(), Some(true));
        assert_eq!(roles["popup_shadow_none"].as_bool(), Some(true));
    } else if candidate_used {
        assert_rgba(&application["selection_background"], expected_accent);
        assert_rgba(&application["hyperlink"], expected_accent);
        assert_rgba(&application["model_accent"], expected_accent);
        let foreground = rgba_value(&application["selection_foreground"]);
        let panel = rgba_value(&observed["panel_fill"]);
        assert!(contrast_ratio(expected_accent, foreground) >= 4.5);
        assert!(contrast_ratio(expected_accent, panel) >= 4.5);
    } else {
        assert_rgba(&application["model_accent"], FALLBACK_ACCENT);
    }

    println!(
        "A009_SYSTEM target={triple} lane={lane} theme={} accent={:02x}{:02x}{:02x} dpi_scale={dpi_scale:.5} native_ppp={native_ppp:.5} pixels_per_point={pixels_per_point:.5} zoom={zoom:.5} candidate_used={candidate_used} contrast_theme={contrast_theme} bytes={} sha256={} evidence={}",
        expected_theme.kind(),
        expected_accent.r,
        expected_accent.g,
        expected_accent.b,
        bytes.len(),
        sha256_hex(&bytes),
        path.display(),
    );
    println!(
        "A009_SYSTEM one-shot evidence is not live theme delivery, PerMonitorV2, mixed-DPI, realized-state matrix, scale-matrix, or contrast-conformance proof"
    );
}

fn only_png(directory: &Path) -> PathBuf {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .expect("read prototype evidence directory")
        .map(|entry| entry.expect("read prototype evidence entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    paths.sort();
    assert_eq!(
        paths.len(),
        1,
        "expected exactly one fresh prototype PNG in {}",
        directory.display()
    );
    paths.remove(0)
}

#[test]
fn real_binary_verifies_native_services_and_rendering() {
    // Smoke modes publish/read the process-wide clipboard. Keep them serial with the UIA child,
    // which uses the same window title, while allowing each lane to be filtered independently.
    let _guard = os_smoke_lock();
    verify_real_binary("launch", "1");
    verify_real_binary("dialog", "dialog");
}

#[test]
fn real_binary_verifies_native_uia() {
    let _guard = os_smoke_lock();
    native_uia_driver::verify_real_binary()
        .unwrap_or_else(|error| panic!("native UIA verification failed: {error}"));
}

fn verify_real_binary(lane: &str, smoke: &str) {
    let triple = target_triple();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize workspace root");
    let evidence_dir = root
        .join("target/dist")
        .join(triple)
        .join("a009-prototype")
        .join(lane);
    if evidence_dir.exists() {
        std::fs::remove_dir_all(&evidence_dir).expect("remove stale prototype evidence");
    }
    std::fs::create_dir_all(&evidence_dir).expect("create prototype evidence directory");
    let fixture_path = evidence_dir.join("dialog-Ā.txt");
    let fixture_bytes = "name\tvalue\nĀ\t42\n".as_bytes();
    if smoke == "dialog" {
        std::fs::write(&fixture_path, fixture_bytes).expect("write native dialog fixture");
    }

    let started = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_nalar-prototype"))
        .current_dir(&root)
        .env("NALAR_PROTOTYPE_SMOKE", smoke)
        .env("NALAR_RENDERER", "software")
        .env("NALAR_EVIDENCE_DIR", &evidence_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch the real nalar-prototype binary");
    let dialog_result = (smoke == "dialog")
        .then(|| native_dialog_driver::open_file(&mut child, &fixture_path, DIALOG_TIMEOUT));
    if let Some(Err(error)) = &dialog_result {
        println!("A009_DIALOG_ERROR target={triple} lane={lane} error={error}");
    }
    let dialog_failed = dialog_result.as_ref().is_some_and(|result| result.is_err());
    let exited = if dialog_failed {
        false
    } else {
        loop {
            if child
                .try_wait()
                .expect("poll nalar-prototype process")
                .is_some()
            {
                break true;
            }
            if started.elapsed() >= SMOKE_TIMEOUT {
                break false;
            }
            thread::sleep(Duration::from_millis(100));
        }
    };
    if (!exited || dialog_failed)
        && child
            .try_wait()
            .expect("poll nalar-prototype before cleanup")
            .is_none()
    {
        child
            .kill()
            .expect("kill failed or timed-out nalar-prototype");
    }
    let process = child
        .wait_with_output()
        .expect("collect nalar-prototype process output");
    let stdout = String::from_utf8_lossy(&process.stdout);
    let stderr = String::from_utf8_lossy(&process.stderr);
    let dialog_evidence = dialog_result.transpose().unwrap_or_else(|error| {
        panic!("native dialog automation failed: {error}; stdout:\n{stdout}\nstderr:\n{stderr}")
    });
    if let Some(evidence) = &dialog_evidence {
        println!(
            "A009_DIALOG target={triple} pid={} hwnd={} path={}",
            evidence.process_id,
            evidence.hwnd,
            evidence.path.display(),
        );
    }
    if !exited {
        println!(
            "A009_SMOKE_TIMEOUT target={triple} elapsed_ms={} stdout:\n{stdout}\nstderr:\n{stderr}",
            started.elapsed().as_millis()
        );
        if let Ok(entries) = std::fs::read_dir(&evidence_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                let bytes = entry.metadata().map_or(0, |metadata| metadata.len());
                println!("A009_SMOKE_EVIDENCE file={} bytes={bytes}", path.display());
                if path
                    .extension()
                    .is_some_and(|extension| extension == "json")
                    && let Ok(text) = std::fs::read_to_string(&path)
                {
                    println!("A009_SMOKE_JSON {text}");
                }
            }
        }
    }
    assert!(
        exited,
        "nalar-prototype exceeded {SMOKE_TIMEOUT:?}; stdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        process.status.success(),
        "nalar-prototype exited with {}; stdout:\n{stdout}\nstderr:\n{stderr}",
        process.status
    );

    // The shared dev-windows collector recognizes smoke.png and verifies the uploaded bytes.
    // Package the real callback output under that name without changing either file's contents.
    let captured_png = only_png(&evidence_dir);
    let png_path = evidence_dir.join("smoke.png");
    std::fs::rename(&captured_png, &png_path).expect("package prototype PNG as smoke.png");
    let captured_metadata = captured_png.with_extension("json");
    let metadata_path = png_path.with_extension("json");
    std::fs::rename(&captured_metadata, &metadata_path)
        .expect("package prototype PNG metadata as smoke.json");
    let png_bytes = std::fs::read(&png_path).expect("read fresh prototype PNG");
    let raster = decode_nalar_png(&png_bytes).expect("decode and verify prototype PNG");
    assert!(raster.width() >= 640 && raster.height() >= 480);
    assert!(raster.is_nonempty());
    let mut colours = BTreeSet::new();
    for pixel in raster.pixels().as_chunks::<4>().0.iter().step_by(31) {
        colours.insert([pixel[0], pixel[1], pixel[2], pixel[3]]);
        if colours.len() > 16 {
            break;
        }
    }
    assert!(
        colours.len() > 4,
        "renderer readback is blank or nearly uniform: {} sampled colours",
        colours.len()
    );

    let hash = sha256_hex(&png_bytes);
    let metadata: Value = serde_json::from_slice(
        &std::fs::read(&metadata_path).expect("read prototype PNG metadata"),
    )
    .expect("parse prototype PNG metadata");
    assert_eq!(metadata["kind"].as_str(), Some("rendered-png"));
    assert_eq!(metadata["renderer"].as_str(), Some("software"));
    assert_eq!(metadata["width"].as_u64(), Some(u64::from(raster.width())));
    assert_eq!(
        metadata["height"].as_u64(),
        Some(u64::from(raster.height()))
    );
    assert_eq!(metadata["sha256"].as_str(), Some(hash.as_str()));
    if smoke == "dialog" {
        let expected_name = fixture_path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 dialog fixture name");
        assert_eq!(metadata["document"]["name"].as_str(), Some(expected_name));
        assert_eq!(
            metadata["document"]["bytes"].as_u64(),
            Some(fixture_bytes.len() as u64)
        );
        assert_eq!(
            metadata["document"]["sha256"].as_str(),
            Some(sha256_hex(fixture_bytes).as_str())
        );
        assert!(dialog_evidence.is_some());
    } else {
        assert!(metadata["document"].is_null());
        assert!(dialog_evidence.is_none());
    }
    assert!(
        metadata["adapter"]
            .as_str()
            .is_some_and(|value| !value.is_empty())
    );

    let adapter_path = evidence_dir.join("adapters.json");
    let adapters: Value =
        serde_json::from_slice(&std::fs::read(&adapter_path).expect("read prototype adapter log"))
            .expect("parse prototype adapter log");
    let records = adapters.as_array().expect("adapter log is an array");
    let selected: Vec<&Value> = records
        .iter()
        .filter(|record| record["selected"].as_bool() == Some(true))
        .collect();
    assert_eq!(selected.len(), 1, "exactly one adapter must be selected");
    let adapter = selected[0];
    assert_eq!(adapter["device_type"].as_str(), Some("Cpu"));
    assert_eq!(adapter["surface_compatible"].as_bool(), Some(true));
    assert!(matches!(
        adapter["backend"].as_str(),
        Some("Dx12" | "Vulkan")
    ));

    let mut clipboard_paths = std::fs::read_dir(&evidence_dir)
        .expect("read clipboard evidence directory")
        .map(|entry| entry.expect("read clipboard evidence entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
                && path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("clipboard-"))
        })
        .collect::<Vec<_>>();
    clipboard_paths.sort();
    assert_eq!(
        clipboard_paths.len(),
        1,
        "expected exactly one native clipboard evidence file"
    );
    let clipboard_path = clipboard_paths.remove(0);
    let clipboard: Value = serde_json::from_slice(
        &std::fs::read(&clipboard_path).expect("read native clipboard evidence"),
    )
    .expect("parse native clipboard evidence");
    assert_eq!(
        clipboard["kind"].as_str(),
        Some("native-clipboard-round-trip")
    );
    assert_eq!(
        clipboard["revision"]
            .as_u64()
            .and_then(|revision| revision.checked_add(1)),
        metadata["revision"].as_u64(),
        "clipboard and PNG must belong to the same capture cycle"
    );
    let intended = ClipboardPayload {
        text: clipboard["text"]
            .as_str()
            .expect("intended clipboard text")
            .to_owned(),
        html: clipboard["html"]
            .as_str()
            .expect("intended clipboard HTML")
            .to_owned(),
    };
    let (expected_text, expected_html) =
        encode_payload(&intended).expect("encode intended clipboard payload");
    // This is an independent read-only open after the real eframe process has exited. It does not
    // call the publication helper and compares the OS clipboard with the intended JSON payload.
    let verified = nalar_prototype::native_clipboard::verify_current_clipboard(&intended)
        .expect("read back both native clipboard formats after application exit");
    assert_eq!(verified.text_sha256, sha256_hex(&expected_text));
    assert_eq!(verified.html_sha256, sha256_hex(&expected_html));
    assert_eq!(
        clipboard["text_bytes"].as_u64(),
        Some(expected_text.len() as u64)
    );
    assert_eq!(
        clipboard["html_bytes"].as_u64(),
        Some(expected_html.len() as u64)
    );
    assert_eq!(
        clipboard["text_sha256"].as_str(),
        Some(verified.text_sha256.as_str())
    );
    assert_eq!(
        clipboard["html_sha256"].as_str(),
        Some(verified.html_sha256.as_str())
    );
    assert_eq!(
        clipboard["html_format"].as_u64(),
        Some(u64::from(verified.html_format))
    );
    println!(
        "A009_CLIPBOARD target={triple} lane={lane} text_bytes={} html_bytes={} html_format={} text_sha256={} html_sha256={} evidence={}",
        expected_text.len(),
        expected_html.len(),
        verified.html_format,
        verified.text_sha256,
        verified.html_sha256,
        clipboard_path.display(),
    );

    println!(
        "A009_SMOKE target={triple} lane={lane} launch_to_exit_ms={} png={} bytes={} sha256={} width={} height={} sampled_colours={} adapter={} backend={} device_type=Cpu document_sha256={} metadata={} adapter_log={}",
        started.elapsed().as_millis(),
        png_path.display(),
        png_bytes.len(),
        hash,
        raster.width(),
        raster.height(),
        colours.len(),
        adapter["name"].as_str().unwrap_or("unnamed"),
        adapter["backend"].as_str().unwrap_or("unknown"),
        metadata["document"]["sha256"].as_str().unwrap_or("none"),
        metadata_path.display(),
        adapter_path.display(),
    );
    println!("A009_SMOKE launch_to_exit is not a cold-start or first-pixel measurement");
    let capture_revision = metadata["revision"]
        .as_u64()
        .expect("PNG metadata revision");
    verify_system_evidence(&evidence_dir, triple, lane, capture_revision, &metadata);
}
