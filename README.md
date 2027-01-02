<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-light.svg">
  <img src=".github/assets/hero-light.svg" alt="Nalar, satu jendela buat urusan angka kelen">
</picture>

[![Lisensi](https://img.shields.io/badge/lisensi-Apache--2.0-0B5C8C?style=flat-square&labelColor=182129)](LICENSE)
[![CI](https://github.com/akunaiku2-ux/RUST-STAT/actions/workflows/ci.yml/badge.svg)](https://github.com/akunaiku2-ux/RUST-STAT/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rustc-1.100.1%20%C2%B7%20edition%202024-0B5C8C?style=flat-square&labelColor=182129)](rust-toolchain.toml)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64%20%C2%B7%20ARM64-0B5C8C?style=flat-square&labelColor=182129)](docs/TESTING.md)
[![Nightly](https://img.shields.io/badge/nightly-portable-0B5C8C?style=flat-square&labelColor=182129)](https://github.com/akunaiku2-ux/RUST-STAT/releases/tag/nightly)

[Cerita pembuka](#cerita-pembuka) · [Alur kerja](#alur-kerja) · [Kapabilitas](#bidang-kerja) · [Tempo gerak](#tempo-gerak) · [Spesifikasi](#spesifikasi) · [Menjalankan](#menjalankan) · [Etika angka](#etika-angka) · [Dokumen](#dokumen-dan-atribusi)

## Cerita pembuka

Jadi gini. Mau satu uji-t doang, tapi harus buka tiga aplikasi. Kan ribet, palak kali. Nah, Nalar ini dibikin persis buat itu. Ceritanya mau kayak SPSS, EViews, Stata, sama SmartPLS 4, tapi tinggal satu jendela, penuh Rust, jalan di Windows. Gak minta jaringan, gak ada server data. Hitungannya tinggal di komputer kelen, gak kemana-mana.

Tapi ada satu masalah. Daftar metodenya 882 buah, gak mungkin jadi dalam semalam. Baru 194 yang jalan, 688 lagi nunggu. Yaudah, sambil nunggu, liat dulu aja yang uda ada. Nol karangan di sini. Mau ngomong apa harus bawa berkas bukti, penjaganya jalan sendiri di CI.

> [!IMPORTANT]
> Eh tapi bentar. Nalar masih bocah, serius. Belum ada instalator, belum ada tanda tangan digital, Nightly sekarang cuma bawa jendela awalnya doang, belum seluruh mesinnya. Mau nyoba boleh, tapi skripsi kelen jangan diserahin ke sini dulu, nanti nyesel.

## Alur kerja

Ceritanya gini. Kau minta sesuatu, permintaannya jalan ke `stat-api`, nanya ke `stat-data`, terus balik bawa hasil. Selesai. Gak ada muter-muter.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
  <img src=".github/assets/arch-light.svg" alt="Peta alur kerja Nalar dari nalar.exe melalui stat-api dan stat-data menuju stat-methods, dengan xtask ronda di baris bawah">
</picture>

Kurva pertama yang muncul di layar itu bagian dari 882 metode yang pengin masuk semua. Sisanya nyusul pelan-pelan, gak usah dikejar.

Di baris bawah ada penjaganya. Kerjaannya ronda, ketuk `purity`, pastiin gak ada bahasa asing nyusup, terus taruh paket portabel di depan pintu `nightly`. Kalau ada yang salah ya ditinggal aja di depan pintu, gak diselipin ke bawah kasur.

| Mau ngecek apa | Perintah |
| --- | --- |
| Peta semua perintah | `cargo xtask help` |
| CI cepat di lokal | `cargo xtask ci fast` |
| Cek kemurnian | `cargo xtask purity all` |
| Penjaga batas jalur kerja | `cargo xtask ci guard` |
| Papan status turunan | `cargo xtask status` |

## Bidang kerja

Empat pekerjaan bareng di sini, masing-masing pegang pintu sendiri.

| Bidang | Isi sekarang | Yang masih nunggu |
| --- | --- | --- |
| Statistik | 194 metode terdaftar di katalog, 143 P1 dan 51 P2; deskriptif, tabulasi silang, ANOVA, nonparametrik, sama post-hoc uda jalan | 688 ID nyusul, termasuk PLS-SEM, CB-SEM, ekonometrika deret waktu, sama inferensi kausal |
| Antarmuka | identitas merek, palet terang dan gelap, 41 gerak terjadwal, 180 ikon Fluent | gerbang kelayakan kerangka UI (A-009) |
| Inti dan kontrak | `stat-contract`, `stat-data`, `stat-api` stabil; 10 skema JSON Draft 2020-12 | verifikasi referensi numerik (P-011, P-012) |
| Distribusi | Nightly portabel x64 dan ARM64, rolling saat `main` hijau | instalator, penandatanganan, winget |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/shelf-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/shelf-light.svg">
  <img src=".github/assets/shelf-light.svg" alt="Rak amplop metode, 194 dari 882 uda kebuka, kira-kira satu dari lima">
</picture>

Raknya beneran ada, bukan pajangan doang. Warna langit itu uda kebuka, uda bales pake angka. Warna pasir masih nunggu giliran. Gitu aja.

Status lengkapnya di [docs/STATUS.md](docs/STATUS.md). Tulisan mesin, jadi gak bisa digodain.

## Tempo gerak

Nalar gak gerak asal-asalan kok. Ada enam token durasi, catatannya di [docs/design/motion.md](docs/design/motion.md), tiap goyangan jatah waktunya sama. Kecil-kecil gitu, tapi kalau gak diratain bakal ada yang tersentak.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/motion-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/motion-light.svg">
  <img src=".github/assets/motion-light.svg" alt="Tempo gerak, enam token durasi dari instant sampai maximum">
</picture>

Playhead larinya dari kiri ke kanan, bar keisi pas dia lewat, dari instant sampai maximum. Kacau dikit aja gak ada. Aman.

## Spesifikasi

Ini angka aslinya, tak usah dibumbuin.

| Hal | Nilai |
| --- | --- |
| Lisensi | Apache-2.0 |
| Rust | edition 2024, toolchain `1.100.1` terkunci di `rust-toolchain.toml` |
| Target | `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` |
| Kemurnian | tanpa C/C++/asm, `unsafe_code` ditolak; alasan lengkap di `docs/adr/PLATFORM-0006-purity-guard.md` |
| Kontrak API | 10 skema JSON Draft 2020-12 di `contracts/v1`, diturunkan dari tipe Rust |
| Data aplikasi | `NalarData` di samping exe saat portabel; `%APPDATA%\Nalar` dan `%LOCALAPPDATA%\Nalar` saat standar |
| Rilis | tag `nightly` berganti isi setiap kali `main` hijau |

## Keamanan dan privasi

Bagian ini penting, baca beneran. Nalar gak konek internet. Bukan cuma gak minta, gak ada sama sekali. Gak ada telemetri, gak ada yang ngirim data kemana-mana, semua hitungan tinggal di komputer kelen. Kalau ketemu input aneh, dia milih gagal langsung, gak nebak pelan-pelan.

| Kebijakan | Fakta |
| --- | --- |
| Celah keamanan | laporan privat lewat [SECURITY.md](SECURITY.md), bukan Issue publik |
| Jaringan dan telemetri | tidak ada; bawaan luring penuh |
| Tanda tangan biner | belum ada; SmartScreen bakal nanya dulu |
| Verifikasi unduhan | cocokkan SHA-256 sama `SHA256SUMS` sebelum dijalanin |

> [!WARNING]
> Nightly belum ditandatangani. Jadi Smart App Control bisa aja langsung nolak berkasnya, gak nawarin tombol Run anyway sama sekali. Cara ceknya ada di [docs/TESTING.md](docs/TESTING.md), singkat doang kok, baca dulu lah sebelum panik.

## Menjalankan

Semua lewat `xtask`. Buka `help` dulu, sisanya ketemu sendiri.

```bash
cargo xtask help          # peta seluruh perintah
cargo xtask ci fast       # jalur cepat CI, dari lint sampai tes
cargo xtask purity all    # kemurnian sumber dan dependensi
cargo xtask ci guard      # penjaga batas jalur kerja
```

Mau rakit sendiri? Satu target aja cukup.

```bash
cargo xtask exe --target x86_64-pc-windows-msvc --release
```

Gak mau rakit? Ya unduh aja di halaman [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases/tag/nightly), ambil yang sesuai arsitektur komputer kelen, terus cocokkan hash-nya dulu. Serius, cocokkan dulu, jangan asal klik.

```powershell
Get-FileHash .\Nalar-nightly-win-x64.exe -Algorithm SHA256
```

Nilainya harus sama persis sama barisnya di `SHA256SUMS`. Mau portabel? Taruh berkas `portable.mode` di samping `Nalar.exe`, atau pake argumen `--portable`, nanti data ngumpul di `NalarData` sebelahnya. Gak ada penandanya? Ya pengaturan numpang di `%APPDATA%\Nalar`, autosave di `%LOCALAPPDATA%\Nalar`. Gitu doang.

## Etika angka

Metode baru di sini gak bisa langsung ngomong. Harus nunggu rujukan sama data uji setuju dulu. Rujukannya gagal sekali aja, langsung dihentiin. Gak ada negosiasi.

```bash
cargo xtask registry-check   # jumlah ID dan status katalog
cargo xtask schemas-check    # kesegaran skema kontrak
cargo xtask status           # dokumen status turunan
```

Buku besarnya terbuka di [docs/progress/LEDGER-METHODS.md](docs/progress/LEDGER-METHODS.md), sumber bacanya di [docs/literature/](docs/literature/). Yang pelanggar rujukan dikasih label `reference-failure`. Sesumbar tanpa bukti? Gak ada kursinya di sini.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/pyramid-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/pyramid-light.svg">
  <img src=".github/assets/pyramid-light.svg" alt="Piramida prioritas katalog, P1 143 dari 143, P2 51 dari 313, P3 0 dari 426">
</picture>

Piramidanya jujur sih. P1 uda penuh, P2 baru 45 dari 313, P3 masih kosong total. Yang bayang merah muda itu tandanya masih nunggu. Angkanya ngikutin [docs/STATUS.md](docs/STATUS.md) tulisan mesin, bukan selera.

## Dokumen dan atribusi

Dokumen-dokumennya di bawah, ambil yang perlu aja.

| Dokumen | Isi |
| --- | --- |
| [docs/CHARTER.md](docs/CHARTER.md) | konstitusi proyek dan registri 882 ID |
| [docs/STATUS.md](docs/STATUS.md) | papan progres, keluaran mesin |
| [docs/TESTING.md](docs/TESTING.md) | cara uji Nightly dengan aman |
| [docs/design/design-language.md](docs/design/design-language.md) | palet terang dan gelap, hitungan kontras |
| [docs/design/motion.md](docs/design/motion.md) | 41 ID gerak dan kurva easing |
| [docs/adr/](docs/adr/) | keputusan arsitektur yang sudah diambil |
| [app/nalar-identity/ATTRIBUTION.md](app/nalar-identity/ATTRIBUTION.md) | geometri merek dan lisensi fon |
| [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) | aturan sumbangsih dan laporan celah |

<details>
<summary>Aturan sumbangsih, singkat doang</summary>

Kode harus Rust. YAML cuma boleh di `.github/` dan cuma manggil `cargo xtask`. Commit ikut Conventional Commits. Satu jalur kerja satu pemilik, petanya di `.github/ownership.toml`. CI gak hijau, PR gak dibaca. Data uji cuma sintetis atau publik berlisensi jelas. Celah keamanan lewat [SECURITY.md](SECURITY.md), bukan Issue publik.

</details>

<details>
<summary>Atribut pihak ketiga</summary>

- Geometri merek Nalar asli, dirancang dan dijaga di `app/nalar-identity/src/mark.rs`.
- Wordmark memakai fon Inter, berlisensi SIL Open Font License 1.1, dengan catatan commit dan hash SHA-256 di [app/nalar-identity/ATTRIBUTION.md](app/nalar-identity/ATTRIBUTION.md).
- 180 ikon di `app/app-designsystem/assets/icons/` berasal dari Fluent System Icons, berlisensi MIT, dengan berkas atribusi di folder yang sama.
- Notifikasi dependensi untuk rilis digenerate otomatis oleh `cargo xtask notices`.

</details>

## Kejujuran kecil

- Belum ada rilis stabil. Tag `nightly` bisa ganti isi kapan aja, gak ada pengumuman.
- Isi Nightly baru jendela awal, belum antarmuka statistik komplit.
- 194 dari 882 metode uda jalan. PLS-SEM, CB-SEM, ekonometrika deret waktu, inferensi kausal? Masih nunggu.
- Verifikasi referensi numerik belum jalan, hasil mesin belum dibandingin sama referensi pihak ketiga.

## Menyumbang

Mau ikut? Silakan, aturannya gampang.

- Fork dulu, bikin branch sesuai jalur kerja (`core/`, `app/`, `platform/`, `methods/`).
- Kode Rust, YAML cuma di `.github/` dan cuma manggil `cargo xtask`.
- Conventional Commits, CI wajib hijau dulu sebelum PR dibaca.
- Sisanya di [CONTRIBUTING.md](CONTRIBUTING.md).

---

Ya udah, segitu aja curhatnya. Kalau nanti angkanya uda rapi di layar, gantian kelen megang keyboard. Satu perintah, terus satu lagi, jangan nunggu disuruh.

[Apache-2.0](LICENSE) · [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases) · [Laporan keamanan](SECURITY.md)
