# PLATFORM-0008: Pemeriksa kualitas repo

- Status: diterima
- Tanggal: 2026-12-23 (tugas P-007)
- Terkait: A.12, D.3, D.9; `platform/xtask/src/quality/`

## Konteks

D.9 meminta pemeriksa salah ketik, editorconfig, Markdown dan tautan, pola terlarang A.12, serta
`prompt-check`; D.3 menambah parse YAML/JSON/TOML, pemindai rahasia, batas ukuran berkas, dan
`actionlint` atau setara. Dua agen berbagi repo, sehingga temuan lama di jalur satu agen tidak
boleh memblokir PR agen lain (D.9: temuan di jalur topi lain menjadi Issue).

## Keputusan

- `cargo xtask quality`, juga bagian dari jalur `ci-guard`. Temuan menggagalkan run bila berkasnya
  diubah PR atau push; di berkas lain menjadi satu peringatan per berkas dan aturan. Tautan rusak
  juga gagal bila perubahan menghapus berkas. Rahasia, berkas yang tidak bisa di-parse, emoji di
  commit agen, dan salinan dokumen asli yang berubah selalu gagal.
- Alat pihak ketiga dipatok versinya di `quality/tools.rs`: `typos` 1.53.0 dan `rumdl` 0.4.3
  (Rust, dipasang dengan `cargo install --locked` bila belum ada), `actionlint` 1.7.12 (Go,
  dijalankan dengan `go run`, diverifikasi checksum database Go). Alat CI bukan kode proyek, jadi
  A.14 tidak dilanggar; D.3 memang menyebut `actionlint` sebagai alat CI.
- `cargo install` dijalankan tanpa LTO dan dengan 16 unit kode
  (`CARGO_PROFILE_RELEASE_LTO=off`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`): profil rilis
  alat memakai LTO penuh, dan membangun `rumdl` saja memakan 549 s. Alat hanya dipakai di CI,
  jadi kecepatan binernya tidak penting; dengan pengaturan ini 144 s.
- `typos` hanya memeriksa kode dan konfigurasi (`.rs`, `.toml`, `.yml`, `.json`). Atas seluruh repo
  ia melaporkan lebih dari seribu kata bahasa Indonesia sebagai salah ketik (`jurnal`, `sistem`).
  Kata Indonesia pada string kode didaftarkan di `_typos.toml`.
- `rumdl` memakai `.rumdl.toml`: tanpa aturan panjang baris (MD013), tanpa dua dokumen asli.
  `rumdl` tidak melaporkan `|` di dalam code span pada sel tabel, padahal GitHub memecah sel di
  sana, jadi aturan itu ada di `xtask`.
- Aturan `.editorconfig`, pola nama, emoji, penanda tugas tanpa Issue (hanya di komentar), ukuran
  1 MiB, parse, dan rahasia ditulis di Rust tanpa dependensi baru. Pemindai rahasia mengenali
  token dengan awalan khas penyedia; baris yang ditambahkan commit lama hanya memberi peringatan
  karena riwayat tidak ditulis ulang.
- `prompt-check` membandingkan blob git kedua dokumen asli dengan nilai tercatat; PR
  `owner-update` harus memperbarui keduanya.

## Alternatif

- Action pihak ketiga untuk tiap alat: ditolak; menambah kode pihak ketiga yang harus dipatok, dan
  keluarannya tidak masuk CI Digest.
- `editorconfig-checker` (Go) dan `lychee`: tidak perlu; aturan yang dipakai repo ini kecil dan
  tautan relatif sudah diperiksa `rumdl`. Tautan eksternal tidak diperiksa (butuh jaringan, hasilnya
  tidak stabil).

## Konsekuensi

- Run `ci-guard` pertama tanpa cache membangun `typos` dan `rumdl` (beberapa menit); cache `guard`
  menyimpannya untuk run berikutnya.
- Menaikkan versi alat adalah perubahan satu baris di `quality/tools.rs`.
