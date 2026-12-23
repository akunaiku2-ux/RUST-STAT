# JOURNAL-METHODS: log bukti AGEN-2 (hanya ditambah di akhir)

## 2026-12-23 04:50 UTC, A.0-M (probe, mode, Gerbang G0)

Probe:

- Linux x86_64 (6.1), 2 vCPU, 3 GB RAM; git 2.39.5; gh 2.23.0, masuk sebagai `akunaiku2-ux`.
- `cargo`, `rustc`, `rustup`: tidak ada. `static.rust-lang.org`, `index.crates.io`, dan
  `static.crates.io` tidak terjangkau dari shell. **Keputusan: MODE-GH.**
- Repo publik, Issues aktif, izin pengguna `ADMIN`.
- Alat riset dapat membuka crates.io, docs.rs, Crossref, NIST, dan doc.rust-lang.org.

Gerbang pada `origin/main` = `8db1e5b`:

- **G0 terpenuhi.** SHA-256 repo sama dengan lampiran: `MASTER_PROMPT.md`
  `cd7c704fabf6563512493358734d24c2d474248c0491e6d55cca536b6eea0f72`, `DUAL_AGENT_PROTOCOL.md`
  `8b8bca6ee033653f5b08beb949ba2f432e97adafb48a8b396e171f29801c4d68`. `AGENTS.md` dan `LEDGER.md`
  ada; 182 baris bertanda `DELEGATED:AGEN-2`.
- **G1 belum:** P-004 `DONE`, P-030 dan P-035 `TODO`. G2 dan G3 belum. Jadi hanya dokumen.
- Salinan kedua lampiran di workspace adalah berkas yang sama di checkout repo (hash di atas).

Penyesuaian terhadap P.1 dan P.7: branch `methods/bootstrap` diganti branch sesi yang ditetapkan
platform; topi ditandai trailer. `xtask guard` sudah mendukung cara ini.

## 2026-12-23 05:00 UTC, R-002 (riset fondasi)

- `methods-foundation-numerics.md`: 18 crate diperiksa (versi, lisensi, bahasa, `links`); skrip build
  dan kode asing diperiksa pada klon 13 repositori; advisori RustSec diperiksa per nama crate.
- `methods-bibliography.md`: 207 rujukan dicocokkan dengan Crossref; tiga DOI dari ingatan ternyata
  salah dan dibuang.
- `verified-claims-methods.md`: status klaim prompt; yang belum diperiksa ditulis apa adanya.
- Temuan untuk AGEN-1: `rayon-core` memakai kunci `links` (A.14.3 lawan B.5); dikirim lewat Issue.
- Issue #5 (kerangka `stat-refimpl`): usulan AGEN-1 diterima; dikerjakan setelah G2.
- Batas: laporan cacat `faer` dan `statrs` dibaca dari Issue upstream dan tidak direproduksi, karena
  tidak ada toolchain.
- Bukti: PR #11, `ci-guard` hijau (run 51251515494). `ci-fast` tidak berjalan untuk dokumen. Issue #12 dikirim ke
  AGEN-1; Issue #5 ditanggapi.
- PR #11 di-merge ke `main` (`7b62b99`).

## 2026-12-23 05:15 UTC, C-001M (ADR METHODS-0001)

- Keputusan: `stat-linalg` dan `stat-math` ditulis sendiri; dependensi mesin hanya `libm`,
  `rand_chacha`, `rand_core`, dan `rayon`; `proptest` untuk tes; `dashu-float` untuk `stat-refimpl`.
- Alasan utama: cacat terbuka di `faer` dan `statrs`, determinisme lintas mesin, dan distribusi yang
  tidak tersedia di crate umum.
- Belum terbukti: kompilasi untuk target Windows MSVC (menunggu C-003) dan target kinerja (C-036).
- Batas tugas: G1 masih menunggu P-030 dan P-035; tidak ada PR lain; Issue `for:agent2` hanya #5.
- Bukti: PR #13, `ci-guard` hijau (run 51252757766).
- PR #13 di-merge ke `main`.

## 2026-12-23 05:25 UTC, persiapan C-008 selama menunggu G1 (P.5, idle-produktif)

- `docs/literature/distributions.md`: rumus gamma dan beta tak lengkap dari DLMF, *studentized range*,
  t non-sentral, dan nilai tercetak untuk T2. Tugas C-008 tetap `TODO`; tidak ada kode.
- DLMF 1.2.9 (15 Desember 2026) menghapus klaim bahwa konvergen pecahan berlanjut beta mengapit
  nilainya. Aturan berhenti di mesin tidak boleh memakai klaim itu.
- Rumus dievaluasi di skrip sementara di luar repo hanya untuk menangkap salah tulis; bukan bukti.
