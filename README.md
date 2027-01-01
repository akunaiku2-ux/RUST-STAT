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

Coba bayang, kau cuma butuh satu uji-t, tapi harus buka tiga aplikasi dulu. Palak kali, kan? Nalar lahir dari capeknya urusan kayak gitu. Cita-citanya jelas, cara kerja SPSS, EViews, Stata, dan SmartPLS 4 tinggal satu jendela, ditulis penuh di Rust, berdiri di Windows tanpa izin jaringan dan tanpa server data. Semua angka tinggal di komputer kelen, paten kali.

Daftar metodenya panjang, 882 buah, dibayangin aja kayak tumpukan amplop di rak. Yang uda kebuka, 180, uda bales pake angka dan tabel; sisanya masih nunggu giliran, selow aja. Nol karangan. Tiap klaim di repo ini wajib bawa berkas bukti, penjaganya jalan otomatis di CI, gak kaleng-kaleng.

> [!IMPORTANT]
> Nalar masih bocah. Belum ada instalator resmi, belum ada tanda tangan digital, dan paket Nightly sekarang baru bawa jendela awalnya, bukan seluruh mesinnya. Mau nyoba, gas, cicip pelan-pelan; skripsi kelen tunggu alat yang uda teruji dulu.

## Alur kerja

Siklikan kerja di Nalar gini. Permintaan keluar dari jendela, mampir ke `stat-api`, nanya ke `stat-data`, pulangnya bawa hasil yang siap dibaca. Tak usah ribet, alurnya sejelas itu.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
  <img src=".github/assets/arch-light.svg" alt="Peta alur kerja Nalar dari nalar.exe melalui stat-api dan stat-data menuju stat-methods, dengan xtask ronda di baris bawah">
</picture>

Kurva pertama yang kau tengok di layar itu napasnya 882 metode. Sisanya nyusul satu-satu, gak ada yang disuruh lari.

Di baris bawah ada penjaga yang ronda tiap malam. Dia ketuk `purity`, pastiin tak ada bahasa asing nyusup ke gudang, terus taruh paket portabel di depan pintu `nightly`. Kalau ada kesalahan, ditinggal di depan pintu, bukan diselipin di bawah kasur.

| Mau ngecek apa | Perintah |
| --- | --- |
| Peta semua perintah | `cargo xtask help` |
| CI cepat di lokal | `cargo xtask ci fast` |
| Cek kemurnian | `cargo xtask purity all` |
| Penjaga batas jalur kerja | `cargo xtask ci guard` |
| Papan status turunan | `cargo xtask status` |

## Bidang kerja

Empat pekerjaan jalan serentak di dapur ini, tiap pekerjaan pegang pintu sendiri.

| Bidang | Isi sekarang | Yang masih nunggu |
| --- | --- | --- |
| Statistik | 180 metode terdaftar di katalog, 143 P1 dan 37 P2; deskriptif, tabulasi silang, ANOVA, nonparametrik, sama post-hoc uda jalan | 702 ID nyusul, termasuk PLS-SEM, CB-SEM, ekonometrika deret waktu, sama inferensi kausal |
| Antarmuka | identitas merek, palet terang dan gelap, 41 gerak terjadwal, 180 ikon Fluent | gerbang kelayakan kerangka UI (A-009) |
| Inti dan kontrak | `stat-contract`, `stat-data`, `stat-api` stabil; 10 skema JSON Draft 2020-12 | verifikasi referensi numerik (P-011, P-012) |
| Distribusi | Nightly portabel x64 dan ARM64, rolling saat `main` hijau | instalator, penandatanganan, winget |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/shelf-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/shelf-light.svg">
  <img src=".github/assets/shelf-light.svg" alt="Rak amplop metode, 180 dari 882 uda kebuka, kira-kira satu dari lima">
</picture>

Raknya bukan pajangan, cak kau tengok sendiri. Amplop warna langit uda kebuka dan bales pake angka, kira-kira satu dari lima; sisanya nunggu giliran dengan tenang di warna pasir.

Status lengkapnya ada di [docs/STATUS.md](docs/STATUS.md), tulisan mesin, bukan tulisan tangan.

## Tempo gerak

Nalar punya tempo sendiri. Enam token durasi di [docs/design/motion.md](docs/design/motion.md) bikin tiap goyangan dapat jatah waktu yang sama, sekecil apa pun, biar UI gak tersentak kek orang kaget.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/motion-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/motion-light.svg">
  <img src=".github/assets/motion-light.svg" alt="Tempo gerak, enam token durasi dari instant sampai maximum">
</picture>

Playhead lari menyusuri garis waktu, bar keisi pas tempo lewat, dari kedipan instant sampai tirai maximum. Gerak kilat sama gerak panjang akhirnya satu irama, aman lah.

## Spesifikasi

Angka-angka aslinya, apa adanya, tak usah dibungkus-bungkus.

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

Nalar maunya duduk manis dengan tangan terlipat. Tanpa jaringan, tanpa telemetri, tak bagi-bagi apa pun ke luar; semua hitung tinggal di perangkat kelen. Kalau ketemu input yang tak yakin, dia milih gagal cepat, bukan nebak pelan-pelan.

| Kebijakan | Fakta |
| --- | --- |
| Celah keamanan | laporan privat lewat [SECURITY.md](SECURITY.md), bukan Issue publik |
| Jaringan dan telemetri | tidak ada; bawaan luring penuh |
| Tanda tangan biner | belum ada; SmartScreen bakal nanya dulu |
| Verifikasi unduhan | cocokkan SHA-256 sama `SHA256SUMS` sebelum dijalanin |

> [!WARNING]
> Paket Nightly belum ditandatangani. Smart App Control yang lagi aktif bisa langsung nolak berkasnya tanpa nawarin tombol Run anyway. Jalur cek yang aman ada di [docs/TESTING.md](docs/TESTING.md), baca dulu, jangan asal klik.

## Menjalankan

Semua pintu dibuka lewat `xtask`; mulai dari `help`, sisanya bakal kenalan sendiri sama kau.

```bash
cargo xtask help          # peta seluruh perintah
cargo xtask ci fast       # jalur cepat CI, dari lint sampai tes
cargo xtask purity all    # kemurnian sumber dan dependensi
cargo xtask ci guard      # penjaga batas jalur kerja
```

Rakit biner sendiri cukup satu target, tak usah ribet.

```bash
cargo xtask exe --target x86_64-pc-windows-msvc --release
```

Nggak mau rakit? Mampir aja ke halaman [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases/tag/nightly), unduh berkas sesuai arsitektur komputer kelen, terus cocokkan hash-nya sebelum dibuka. Gampang, kan?

```powershell
Get-FileHash .\Nalar-nightly-win-x64.exe -Algorithm SHA256
```

Nilai yang keluar harus sama persis sama barisnya di `SHA256SUMS`. Mode portabel aktif kalau berkas `portable.mode` ada di samping `Nalar.exe`, atau kalau argumen `--portable` dipake; data ngumpul di `NalarData` sebelahnya, aman lah. Tanpa penanda itu, pengaturan numpang di `%APPDATA%\Nalar` dan simpan-otomatis di `%LOCALAPPDATA%\Nalar`.

## Etika angka

Angka juga punya adat di tongkrongan ini. Metode baru tak boleh ngomong sebelum rujukan dan data uji setuju, dan satu laporan rujukan gagal aja cukup buat mampetin loncatannya.

```bash
cargo xtask registry-check   # jumlah ID dan status katalog
cargo xtask schemas-check    # kesegaran skema kontrak
cargo xtask status           # dokumen status turunan
```

Buku besar metodenya kebuka di [docs/progress/LEDGER-METHODS.md](docs/progress/LEDGER-METHODS.md), sumber bacaannya di [docs/literature/](docs/literature/). Pelanggaran rujukan dikasih label `reference-failure`, dan sesumbar tanpa bukti bukan budaya sini.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/pyramid-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/pyramid-light.svg">
  <img src=".github/assets/pyramid-light.svg" alt="Piramida prioritas katalog, P1 143 dari 143, P2 37 dari 313, P3 0 dari 426">
</picture>

Piramidanya jujur, gak pake polesan. P1 uda penuh jalan warna mint, P2 baru siapin 37 dari 313, dan P3 masih diem aja; bayangan merah muda tandanya yang masih nunggu. Angkanya ngikutin [docs/STATUS.md](docs/STATUS.md) tulisan mesin, bukan selera.

## Dokumen dan atribusi

Arsipnya rapi; ambil yang paling sering ditanya duluan.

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
<summary>Aturan sumbangsih, sekali baca langsung ngerti</summary>

Kode harusnya Rust doang. YAML cuma boleh di `.github/` dan cuma manggil `cargo xtask`. Commit ikut Conventional Commits, satu jalur kerja satu pemilik sesuai peta di `.github/ownership.toml`. CI wajib hijau sebelum PR dibaca. Data uji cuma sintetis atau publik berlisensi jelas. Laporan celah keamanan lewat [SECURITY.md](SECURITY.md), bukan Issue publik.

</details>

<details>
<summary>Atribut pihak ketiga</summary>

- Geometri merek Nalar asli, dirancang dan dijaga di `app/nalar-identity/src/mark.rs`.
- Wordmark memakai fon Inter, berlisensi SIL Open Font License 1.1, dengan catatan commit dan hash SHA-256 di [app/nalar-identity/ATTRIBUTION.md](app/nalar-identity/ATTRIBUTION.md).
- 180 ikon di `app/app-designsystem/assets/icons/` berasal dari Fluent System Icons, berlisensi MIT, dengan berkas atribusi di folder yang sama.
- Notifikasi dependensi untuk rilis digenerate otomatis oleh `cargo xtask notices`.

</details>

## Kejujuran kecil

- Belum ada rilis stabil; tag `nightly` bisa ganti isi tanpa ba-bi-bu.
- Isi paket Nightly baru jendela awal, bukan antarmuka statistik komplit.
- 180 dari 882 metode uda jalan; PLS-SEM, CB-SEM, ekonometrika deret waktu, sama inferensi kausal masih nunggu di rak.
- Verifikasi referensi numerik belum jalan; hasil mesin belum dibandingin sama referensi pihak ketiga.

## Menyumbang

Pintunya kebuka buat siapa pun yang bawa kopi sama kesabaran. Bujang lah kalau mau ikut, aturannya gampang.

- Fork, terus bikin branch sesuai jalur kerja (`core/`, `app/`, `platform/`, `methods/`).
- Rust buat kode; YAML cuma di `.github/` dan cuma manggil `cargo xtask`.
- Conventional Commits; CI wajib hijau sebelum PR dibaca, jangan cemen.
- Rincian lengkapnya nunggu di [CONTRIBUTING.md](CONTRIBUTING.md).

---

Kalau nanti malam kau buka jendela ini terus angkanya uda rapi berbaris, berarti paketnya uda masuk. Sekarang gantian kau yang megang keyboard, jalanin satu perintah, terus satu lagi. Selow, gas.

[Apache-2.0](LICENSE) · [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases) · [Laporan keamanan](SECURITY.md)
