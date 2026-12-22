# Matriks persyaratan ke bukti

Status: `belum`, `sebagian`, `terbukti` (hanya dengan bukti dari `main`). Diperluas pada setiap
tugas; diaudit penuh pada U-001 dan U-002.

| Persyaratan (prompt) | Berkas/modul | Bukti | Status |
|---|---|---|---|
| A.0 prompt disimpan byte demi byte | `docs/agent/MASTER_PROMPT.md` | SHA-256 di JOURNAL entri A.0 | sebagian |
| A.0 memori kerja di repo | `AGENTS.md`, `docs/agent/CONTEXT.md`, `docs/progress/*` | PR bootstrap | sebagian |
| Ringkasan 1: hanya Rust (A.14) | `platform/xtask` (purity) | belum ada | belum |
| Ringkasan 2: verifikasi hanya di GitHub (A.3.3) | `.github/workflows/*` | belum ada | belum |
| Ringkasan 3: serial satu tugas (A.3.2) | `docs/progress/LEDGER.md` | LEDGER | sebagian |
| Ringkasan 7: nol UI mati (C.3e) | `app/*` | belum ada | belum |
| Ringkasan 9: portabel-pertama (A.18) | `platform/nalar-windows`, nightly | belum ada | belum |
| A.8: 882 ID metode | `rust-core/stat-engine`, `contracts/v1` | belum ada | belum |
