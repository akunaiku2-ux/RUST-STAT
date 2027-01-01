# AGENTS.md: pintu masuk agen proyek Nalar

Aplikasi desktop Windows 11 (statistik, ekonometrika, kausal, PLS/CB-SEM) seluruhnya Rust, repo
publik `akunaiku2-ux/RUST-STAT`. Instruksi tertinggi: `docs/agent/MASTER_PROMPT.md` dan
`docs/agent/DUAL_AGENT_PROTOCOL.md` (menimpa hanya butir P.0); keduanya beku.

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

1. `git fetch origin`; baca prompt, protokol, `docs/agent/CONTEXT.md`, `docs/STATUS.md`,
   `docs/progress/LEDGER.md`, akhir `docs/progress/JOURNAL.md`, dan `docs/blockers.md`; lalu
   **baca saja** ledger dan jurnal AGEN-2.
2. Periksa PR terbuka, Issue `for:agent1`, dan run `main` terakhir.
3. Lanjutkan tugas `IN_PROGRESS` tanpa bertanya; bila tidak ada, ambil `TODO` teratas milik sendiri.

## Di setiap batas tugas

`git fetch`; baca (jangan edit) `LEDGER-METHODS.md` dan `JOURNAL-METHODS.md`; periksa Issue
`for:agent1`; tanggapi `interface-request`, `chart-request`, `sample-request`, `ci-request` di batas
tugas berikutnya; perbarui jurnal dan konteks sendiri, lalu jalankan `autofix` agar
`docs/STATUS.md` dan blok status `CONTEXT.md` diperbarui. `main` merah: P.7 poin 8 dan 9.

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
  `docs/CHARTER.md`, `docs/STATUS.md`, `docs/progress/METHODS-STATUS.md`, blok `status` di
  `CONTEXT.md` (`cargo xtask status`).

## Issue dan label (P.8; satu-satunya saluran antar-agen)

`for:{agent1,agent2,methods,core,app,platform}`, `{interface,chart,sample,ci}-request`,
`protocol-gap`, `blocker`, `blocked-by-agent{1,2}`, `handover`, `owner-update`, `agent:{1,2}`;
label D.6: `contract`, `reference-failure`, `perf-regression`, `purity`, `signing`, `release`.

## Penyesuaian platform agen

- AGEN-1 hanya memakai satu branch sesi dari platform (mis. `arena/...`). Prefix branch diganti
  trailer `Workstream:` dan `Agent:`; subjek commit dan judul PR `type(<topi>): ...`
  (`cargo xtask guard`, peta jalur di `.github/ownership.toml`).
- Merge dengan `gh pr merge <n> --squash` (P.7); badan commit squash memuat trailer. Lalu
  `git fetch origin && git merge origin/main`; branch sesi tidak dihapus, tanpa `--auto`.
- Bila platform memblokir akses GitHub sesudah merge, jangan diakali; minta pemilik menekan
  Continue.
- Toolchain Rust tidak ada di sandbox (MODE-GH): kompilasi dan tes hanya di GitHub Actions; baca
  CI Digest (`docs/ci/README.md`).
- Format, `Cargo.lock`, dan dokumen turunan: `gh workflow run autofix.yml --ref <branch>`, lalu
  `git pull`. Percobaan tanpa PR: `dev-rust.yml`, `dev-windows.yml`.

## README (skill repo-readme)

Sebelum PR dianggap selesai, baca `docs/agent/skills/repo-readme/SKILL.md` (wajib). Perubahan
yang menghantam matriks pemicunya wajib meng-update README dan SVG terkait di PR yang sama;
derau kecil dilewati. `cargo xtask readme guard` dan langkah `readme-guard` di CI memeriksa
README beserta asetnya setiap PR dan push ke `main`.
