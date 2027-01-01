#![cfg(target_os = "windows")]

//! Launches the real prototype binary and verifies fresh renderer-readback evidence on the runner.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nalar_graphics::encode::decode_nalar_png;
use serde_json::Value;
use sha2::{Digest, Sha256};

const SMOKE_TIMEOUT: Duration = Duration::from_secs(120);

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
fn real_binary_captures_software_rendered_pixels_and_exits() {
    let triple = target_triple();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize workspace root");
    let evidence_dir = root.join("target/dist").join(triple).join("a009-prototype");
    if evidence_dir.exists() {
        std::fs::remove_dir_all(&evidence_dir).expect("remove stale prototype evidence");
    }
    std::fs::create_dir_all(&evidence_dir).expect("create prototype evidence directory");

    let started = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_nalar-prototype"))
        .current_dir(&root)
        .env("NALAR_PROTOTYPE_SMOKE", "1")
        .env("NALAR_RENDERER", "software")
        .env("NALAR_EVIDENCE_DIR", &evidence_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch the real nalar-prototype binary");
    let exited = loop {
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
    };
    if !exited {
        child.kill().expect("kill timed-out nalar-prototype");
    }
    let process = child
        .wait_with_output()
        .expect("collect nalar-prototype process output");
    let stdout = String::from_utf8_lossy(&process.stdout);
    let stderr = String::from_utf8_lossy(&process.stderr);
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

    println!(
        "A009_SMOKE target={triple} launch_to_exit_ms={} png={} bytes={} sha256={} width={} height={} sampled_colours={} adapter={} backend={} device_type=Cpu metadata={} adapter_log={}",
        started.elapsed().as_millis(),
        png_path.display(),
        png_bytes.len(),
        hash,
        raster.width(),
        raster.height(),
        colours.len(),
        adapter["name"].as_str().unwrap_or("unnamed"),
        adapter["backend"].as_str().unwrap_or("unknown"),
        metadata_path.display(),
        adapter_path.display(),
    );
    println!("A009_SMOKE launch_to_exit is not a cold-start or first-pixel measurement");
}
