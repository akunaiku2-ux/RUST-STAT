# CONTEXT-METHODS: memori kerja ringkas AGEN-2 (diperbarui di setiap batas tugas)

## Peran
- Saya AGEN-2 ("Nalar Metode"): 882 ID metode, pustaka numerik, `stat-lang`, data referensi,
  literatur, dan halaman metode. Jalur yang boleh ditulis: P.3 dan `[workstream.methods]` di
  `.github/ownership.toml`. Tidak merilis dan tidak mengedit berkas AGEN-1.
- Trailer commit: `Workstream: methods` dan `Agent: 2`. Scope: `methods` atau `methods/<famili>`.
  Label PR: `agent:2`.

## Lingkungan
- **MODE-GH.** Tidak ada `cargo`, `rustc`, atau `rustup` di sandbox; kompilasi dan tes hanya di
  GitHub Actions.
- Platform hanya mengizinkan satu branch sesi (`arena/...`), jadi prefix `methods/` tidak dipakai.
  `xtask guard` mengenali topi dari trailer. AGEN-1 bekerja dengan cara yang sama (ADR PLATFORM-0001).
- Shell hanya menjangkau github.com, api.github.com, codeload, npm, dan PyPI. crates.io, docs.rs,
  Crossref, dan NIST terjangkau lewat alat riset.
- `gh` 2.23: `gh pr edit` dan `gh issue view` tanpa `--json` bermasalah; pakai `gh api`.

## Gerbang (2026-12-23)
- G0 terpenuhi. G1 menunggu P-030 dan P-035. G2 menunggu C-002. G3 menunggu P-011 dan P-012.
- Sebelum G1 tidak ada kode.

## Fakta yang mudah dilupakan
- `rayon-core` memakai kunci Cargo `links`; penjaga kemurnian P-030 perlu daftar putih.
- `f64::exp`, `f64::ln`, dan sejenisnya tidak deterministik antar-platform menurut dokumentasi std.
- `qtukey` di R hanya akurat sampai desimal keempat; jangan dipakai sebagai acuan ketat.
- Pecahan berlanjut beta tidak mengapit nilainya (koreksi DLMF 1.2.9); lihat `docs/literature/distributions.md`.
- Satu panggilan Crossref dengan banyak `filter=doi:` memverifikasi banyak DOI sekaligus.
- **Jangan membuka kode sumber R atau paket GPL** (B.2 poin 6), juga lewat `gh api`. Untuk R pakai
  halaman manual di stat.ethz.ch.
- R 4.7 (pengembangan) mengubah `wilcox.test`: nol dipertahankan dan p eksak berlaku dengan seri. Profil
  "R" harus menyebut versi.
- Nilai yang belum cocok: batas bawah Cornfield di Stata, dan digit terakhir NIST untuk GEAR.
- NIST Filip tidak dapat mencapai 1e-10 bila pangkat x disimpan sebagai kolom `f64` (batasnya 2,5e-8, apa
  pun solvernya). C-011 harus memakai polinomial terpusat; lihat `docs/literature/linalg.md`.

## Berikutnya
- `docs/literature/` untuk C-003, C-008, dan C-101 sampai C-108 sudah ada; sumber yang belum dibuka tercatat di
  tiap berkas.
- `C-003` begitu G1 terbuka (keputusan: ADR `METHODS-0001`). Sambil menunggu: literatur fondasi
  C-009, C-011, C-012, dan C-014.
