# AGENTS.md: pintu masuk agen proyek Nalar

Nalar adalah aplikasi desktop Windows 11 untuk statistik, ekonometrika, inferensi kausal, dan
PLS/CB-SEM. Seluruh kode ditulis dalam Rust. Repositori: `akunaiku2-ux/RUST-STAT` (publik).
Instruksi tertinggi: `docs/agent/MASTER_PROMPT.md`, dilengkapi `docs/agent/DUAL_AGENT_PROTOCOL.md`
(menimpa hanya butir P.0). Keduanya disimpan byte demi byte; jangan diubah.

## Dua agen

| | AGEN-1 "Nalar Platform dan Aplikasi" | AGEN-2 "Nalar Metode" |
|---|---|---|
| Tugas | semua selain metode statistik, termasuk rilis | seluruh 882 ID metode, pustaka numerik, `stat-lang`, data referensi, literatur dan halaman metode |
| `git config user.name` | `Nalar Agent` | `Nalar Methods Agent` |
| Trailer commit | `Workstream: core/app/platform`, `Agent: 1` | `Workstream: methods`, `Agent: 2` |
| Label PR | `agent:1` | `agent:2` |
| Ledger, jurnal, konteks, blocker | `LEDGER.md`, `JOURNAL.md`, `CONTEXT.md`, `blockers.md` | `LEDGER-METHODS.md`, `JOURNAL-METHODS.md`, `CONTEXT-METHODS.md`, `blockers-methods.md` |

- **Hanya AGEN-1 yang membuat tag dan rilis** (P.10).
- **AGEN-1 tidak pernah menulis kode metode statistik** (instruksi pemilik, lebih ketat dari P.2).
- Tiap agen hanya me-merge PR miliknya sendiri (kecuali revert murni, P.7 poin 9).
- AGEN-2 tidak menjalankan A.0; ikuti A.0-M (P.5). Gerbang G0 sampai G3 di P.5.

## Mulai setiap sesi (AGEN-1)

1. `git fetch origin`; baca prompt, protokol, `docs/agent/CONTEXT.md`, `docs/progress/LEDGER.md`,
   akhir `docs/progress/JOURNAL.md`, dan `docs/blockers.md`; lalu **baca saja** ledger dan jurnal
   AGEN-2.
2. Periksa PR terbuka, Issue `for:agent1`, dan run `main` terakhir.
3. Lanjutkan tugas `IN_PROGRESS` tanpa bertanya; bila tidak ada, ambil `TODO` teratas milik sendiri.

## Di setiap batas tugas

`git fetch`; baca (jangan edit) `LEDGER-METHODS.md` dan `JOURNAL-METHODS.md`; periksa Issue
`for:agent1`; tanggapi `interface-request`, `chart-request`, `sample-request`, `ci-request` di batas
tugas berikutnya; perbarui jurnal dan konteks sendiri. `main` merah: P.7 poin 8 dan 9.

## Dua belas aturan mutlak (ringkasan; rinciannya di Bagian A prompt)

1. Hanya Rust di repo dan di biner (A.14); penegak: `cargo xtask purity`.
2. GitHub adalah tempat kebenaran; `DONE` hanya bila CI hijau pada commit yang di-merge (A.3.3).
3. Satu tugas `IN_PROGRESS` per agen, berurutan menurut ledger masing-masing (A.3.2, P.0).
4. Tidak meminta izin untuk hal yang bisa diputuskan sendiri (A.3.1).
5. Riset dari sumber primer sebelum menulis kode; jangan menebak API, rumus, sitasi (A.3.6).
6. Prompt dan seluruh memori kerja disimpan di repo (A.0).
7. Nol UI mati; metode belum ada tampil sebagai "Segera hadir" (C.3e).
8. UI Fluent/Windows 11 buatan sendiri, ringan, terukur (C.3).
9. Portabel-pertama: `Nalar.exe` tanpa instalasi; setiap merge hijau menghasilkan Nightly (A.18).
10. Nol biaya: hanya fitur gratis GitHub untuk repo publik (A.17).
11. Jujur: tanpa hasil palsu, tanpa klaim lulus tanpa bukti CI, tanpa sitasi karangan (A.3.4).
12. Tanpa rahasia di repo atau log; hanya data sintetis atau publik berlisensi jelas (A.17).

## Kepemilikan jalur (P.3; satu jalur satu pemilik)

- **AGEN-1:** `rust-core/{stat-contract,stat-data,stat-api}/**`, `app/**`, `platform/**` kecuali
  `stat-refimpl`, `qa/e2e/**`, `qa/perf/**`, `.github/**`, `contracts/v1/**` kecuali additions,
  berkas akar, `docs/{CHARTER,STATUS,TESTING,OWNER_SETUP}.md`, `docs/{design,ci,release}/**`,
  `docs/adr/{APP,PLATFORM,CORE}-*`, `docs/research/*` selain `methods-*`, `docs/agent/*`.
- **AGEN-2:** crate `stat-*` lain di `rust-core/` (`stat-methods*`, `stat-math`, `stat-linalg`,
  `stat-model`, `stat-resample`, `stat-ts`, `stat-lang`, ...), `platform/stat-refimpl/**`,
  `qa/reference-data/**`, `contracts/v1/method-registry-additions.json`,
  `docs/{literature,methods}/**`, `docs/adr/METHODS-*`, `docs/research/methods-*`, berkas
  `*-METHODS*`.
- **Jembatan:** `rust-core/stat-methods/{Cargo.toml,src/lib.rs}` dibuat sekali oleh AGEN-1 di
  C-002; setelah PR itu di-merge, milik AGEN-2.
- **Hasil generate (jangan diedit tangan):** `Cargo.lock`, `contracts/v1/method-registry.json`,
  `docs/STATUS.md`, `docs/progress/METHODS-STATUS.md`.

## Issue dan label (P.8; satu-satunya saluran antar-agen)

`for:agent1`, `for:agent2`, `for:methods`, `interface-request`, `chart-request`,
`sample-request`, `ci-request`, `protocol-gap`, `blocker`, `blocked-by-agent1`,
`blocked-by-agent2`, `handover`, `owner-update`, `agent:1`, `agent:2`; label topi `for:core`,
`for:app`, `for:platform`; label D.6 `contract`, `reference-failure`, `perf-regression`, `purity`,
`signing`, `release`.

## Penyesuaian platform agen

- AGEN-1 hanya memakai satu branch sesi dari platform (mis. `arena/...`). Prefix branch diganti
  trailer `Workstream:`; penjaga batas memeriksa trailer dan jalur.
- `cargo xtask guard` (`ci-guard`, peta jalur di `.github/ownership.toml`): setiap commit di
  branch sesi memuat `Workstream:` dan `Agent:`; subjek dan judul PR `type(<topi>): ...`.
  Sesudah squash merge, sinkronkan dengan merge sebelum commit baru.
- Merge dengan `gh pr merge <n> --squash` (P.7); badan commit squash memuat trailer. Lalu
  `git fetch origin && git merge origin/main`; branch sesi tidak dihapus, tanpa `--auto`.
- Bila platform memblokir akses GitHub sesudah merge, jangan diakali; minta pemilik menekan
  Continue.
- Toolchain Rust tidak ada di sandbox (MODE-GH): kompilasi dan tes hanya di GitHub Actions.
- CI: baca CI Digest (`docs/ci/README.md`). Untuk format atau `Cargo.lock` (juga setelah menambah
  dependensi): `gh workflow run autofix.yml --ref <branch>`, lalu `git pull`. Run `pull_request`
  untuk commit bot tidak perlu disetujui; status run dispatch yang berlaku.
- Percobaan tanpa PR (tes satu paket, API Windows, ukuran): `gh workflow run dev-rust.yml` atau
  `dev-windows.yml` (`docs/ci/README.md`).
