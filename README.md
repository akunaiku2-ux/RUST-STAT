<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/hero-light.svg">
  <img src=".github/assets/hero-light.svg" alt="Nalar, satu jendela untuk angka yang serius dan sabar">
</picture>

[![Lisensi](https://img.shields.io/badge/lisensi-Apache--2.0-0B5C8C?style=flat-square&labelColor=182129)](LICENSE)
[![CI](https://github.com/akunaiku2-ux/RUST-STAT/actions/workflows/ci.yml/badge.svg)](https://github.com/akunaiku2-ux/RUST-STAT/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rustc-1.100.1%20%C2%B7%20edition%202024-0B5C8C?style=flat-square&labelColor=182129)](rust-toolchain.toml)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64%20%C2%B7%20ARM64-0B5C8C?style=flat-square&labelColor=182129)](docs/TESTING.md)
[![Nightly](https://img.shields.io/badge/nightly-portable-0B5C8C?style=flat-square&labelColor=182129)](https://github.com/akunaiku2-ux/RUST-STAT/releases/tag/nightly)

[Surat](#sepucuk-surat-pendek) · [Alur kerja](#alur-kerja) · [Kapabilitas](#bidang-kerja) · [Irama](#irama-halus) · [Spesifikasi](#spesifikasi) · [Menjalankan](#menjalankan) · [Etika angka](#etika-angka) · [Dokumen](#dokumen-dan-atribusi)

## Sepucuk surat pendek

Ini sepucuk surat pendek untuk siapa pun yang gemar mengukur dunia. Nalar dibangun dari kebiasaan lama peneliti yang sering membuka tiga aplikasi sekaligus hanya demi satu uji-t dan satu tabel regresi. Rencananya, cara kerja SPSS, EViews, Stata, dan SmartPLS 4 tinggal satu jendela, ditulis penuh di Rust, berdiri di Windows tanpa izin jaringan dan tanpa server data.

Bayangkan daftar 882 metode sebagai tumpukan amplop. Yang sudah dibuka, 175 di antaranya, menjawab dengan angka dan tabel; sisanya menunggu giliran di rak, rapi seperti jurnal yang belum sempat dibaca. Tidak ada yang dikarang. Setiap klaim di repo ini wajib punya berkas bukti, dan penjaganya berjalan otomatis di CI.

> [!IMPORTANT]
> Nalar masih masa pertumbuhan. Belum ada instalator resmi, belum ada tanda tangan digital, dan paket Nightly hari ini baru membawa jendela awalnya, bukan seluruh mesinnya. Cicipi dengan rasa penasaran; simpan skripsi untuk alat yang sudah teruji.

## Alur kerja

Sebuah permintaan di Nalar suka berjalan kaki. Ia keluar dari jendela, masuk ke `stat-api`, bertanya pada `stat-data`, lalu pulang membawa hasil yang siap dibaca.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/arch-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/arch-light.svg">
  <img src=".github/assets/arch-light.svg" alt="Peta alur kerja Nalar dari nalar.exe melalui stat-api dan stat-data menuju stat-methods, dengan xtask berpatroli di baris bawah">
</picture>

Kurva pertama di layar itu napas dari 882 metode. Sisanya menyusul, satu per satu, tanpa tergesa.

Di baris bawah ada penjaga yang berjalan keliling tiap malam. Ia mengetuk `purity`, memastikan tak ada bahasa asing di gudang, lalu menyerahkan paket portabel ke pintu `nightly`. Kesalahan apa pun ditinggalkan di depan pintu, bukan disembunyikan di ruang tunggu.

| Mau melihat apa | Perintah |
| --- | --- |
| Peta seluruh perintah | `cargo xtask help` |
| Jalur cepat CI lokal | `cargo xtask ci fast` |
| Pemeriksaan kemurnian | `cargo xtask purity all` |
| Penjaga batas jalur kerja | `cargo xtask ci guard` |
| Papan status turunan | `cargo xtask status` |

## Bidang kerja

Empat pekerjaan berjalan serentak di dapur ini, dan tiap pekerjaan punya pintu sendiri.

| Bidang | Isi sekarang | Yang masih menunggu |
| --- | --- | --- |
| Statistik | 175 metode terdaftar di katalog, 143 P1 dan 32 P2; deskriptif, tabulasi silang, ANOVA, nonparametrik, dan post-hoc sudah bicara | 707 ID menyusul, termasuk PLS-SEM, CB-SEM, ekonometrika deret waktu, dan inferensi kausal |
| Antarmuka | identitas merek, palet terang dan gelap, 41 gerak terjadwal, 180 ikon Fluent | gerbang kelayakan kerangka UI (A-009) |
| Inti dan kontrak | `stat-contract`, `stat-data`, `stat-api` stabil; 10 skema JSON Draft 2020-12 | verifikasi referensi numerik (P-011, P-012) |
| Distribusi | Nightly portabel x64 dan ARM64, rolling saat `main` hijau | instalator, penandatanganan, winget |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/shelf-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/shelf-light.svg">
  <img src=".github/assets/shelf-light.svg" alt="Rak amplop metode, 175 dari 882 sudah terbuka, kira-kira satu dari lima">
</picture>

Raknya nyata. Amplop berwarna langit senja sudah terbuka dan menjawab dengan angka, kira-kira satu dari lima; sisanya menunggu giliran dengan tenang di warna pasir, rapi seperti surat yang tahu urutannya.

Status penuhnya ada di [docs/STATUS.md](docs/STATUS.md), ditulis mesin, bukan tangan.

## Irama halus

Nalar punya tempo. Enam token durasi di [docs/design/motion.md](docs/design/motion.md) memberi setiap goyangan ukuran waktu yang sama, sekecil apa pun, supaya antarmuka tak pernah tersentak.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/motion-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/motion-light.svg">
  <img src=".github/assets/motion-light.svg" alt="Tempo gerak, enam token durasi dari instant sampai maximum">
</picture>

Playhead menyusuri garis waktu dan bar terisi tepat saat tempo melewatinya, dari kilatan instant sampai tirai maximum. Angka pendek dan panjang tinggal satu rumpun bahasa, begitu geraknya, begitu pula rasa menunggunya.

## Spesifikasi

Angka-angka pabriknya, apa adanya.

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

Nalar memilih duduk dengan tangan terlipat. Tanpa jaringan, tanpa telemetri, tanpa berbagi apa pun; semua hitungan tinggal di perangkatmu. Kalau dihadapi pilihan yang tak yakin, ia menjawab gagal cepat, bukan menebak pelan-pelan.

| Kebijakan | Fakta |
| --- | --- |
| Celah keamanan | laporan privat lewat [SECURITY.md](SECURITY.md), bukan Issue publik |
| Jaringan dan telemetri | tidak ada; bawaan luring penuh |
| Tanda tangan biner | belum ada; SmartScreen akan bertanya dulu |
| Verifikasi unduhan | cocokkan SHA-256 dengan `SHA256SUMS` sebelum dijalankan |

> [!WARNING]
> Paket Nightly belum ditandatangani. Smart App Control yang aktif bisa menolak berkas tanpa menawarkan tombol Run anyway. Jalur pemeriksaan yang aman ada di [docs/TESTING.md](docs/TESTING.md).

## Menjalankan

Semua pintu dibuka lewat `xtask`; mulai dari `help`, sisanya akan memperkenalkan dirinya.

```bash
cargo xtask help          # peta seluruh perintah
cargo xtask ci fast       # jalur cepat CI, dari lint sampai tes
cargo xtask purity all    # kemurnian sumber dan dependensi
cargo xtask ci guard      # penjaga batas jalur kerja
```

Merakit biner sendiri cukup satu target.

```bash
cargo xtask exe --target x86_64-pc-windows-msvc --release
```

Tidak ingin merakit? Mampir ke halaman [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases/tag/nightly), unduh berkas sesuai arsitektur komputer, lalu cocokkan hash-nya sebelum dibuka.

```powershell
Get-FileHash .\Nalar-nightly-win-x64.exe -Algorithm SHA256
```

Nilai yang keluar harus sama dengan barisnya di `SHA256SUMS`. Mode portabel aktif saat berkas `portable.mode` ada di samping `Nalar.exe` atau saat argumen `--portable` dipakai; data tinggal di `NalarData` sebelahnya. Tanpa penanda itu, pengaturan menumpang di `%APPDATA%\Nalar` dan simpan-otomatis di `%LOCALAPPDATA%\Nalar`.

## Etika angka

Angka punya tata krama. Metode baru hanya boleh bicara setelah rujukan dan data uji menyetujuinya, dan satu laporan rujukan yang gagal cukup untuk menghentikan loncatannya.

```bash
cargo xtask registry-check   # jumlah ID dan status katalog
cargo xtask schemas-check    # kesegaran skema kontrak
cargo xtask status           # dokumen status turunan
```

Buku besar metodenya terbuka di [docs/progress/LEDGER-METHODS.md](docs/progress/LEDGER-METHODS.md), sumber bacaannya di [docs/literature/](docs/literature/). Pelanggaran rujukan dilaporkan dengan label `reference-failure`, dan sesumbar tanpa bukti bukan bagian dari budaya sini.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/stack-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/stack-light.svg">
  <img src=".github/assets/stack-light.svg" alt="Tumpukan sepuluh skema kontrak v1 dari dataset-info sampai engine-error">
</picture>

Di gudang kesepakatan, sepuluh lembar kontrak dikaskade dari `dataset-info` sampai `engine-error`; sorotan mint turun per lembar dan segel merah muda menandai yang sedang aktif. Semuanya diturunkan dari tipe `stat-contract`, bukan ditulis tangan, sehingga tidak ada janji yang bocor dari lembar lain.

## Dokumen dan atribusi

Arsipnya tersusun rapi; mulai dari yang paling sering ditanya.

| Dokumen | Isi |
| --- | --- |
| [docs/CHARTER.md](docs/CHARTER.md) | konstitusi proyek dan registri 882 ID |
| [docs/STATUS.md](docs/STATUS.md) | papan progres, keluaran mesin |
| [docs/TESTING.md](docs/TESTING.md) | cara menguji Nightly dengan aman |
| [docs/design/design-language.md](docs/design/design-language.md) | palet terang dan gelap, hitungan kontras |
| [docs/design/motion.md](docs/design/motion.md) | 41 ID gerak dan kurva easing |
| [docs/adr/](docs/adr/) | keputusan arsitektur yang sudah diambil |
| [app/nalar-identity/ATTRIBUTION.md](app/nalar-identity/ATTRIBUTION.md) | geometri merek dan lisensi fon |
| [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) | aturan sumbangsih dan laporan celah |

<details>
<summary>Aturan sumbangsih dalam satu tarikan napas</summary>

Kode hanya Rust. YAML hanya di `.github/` dan hanya memanggil `cargo xtask`. Commit mengikuti Conventional Commits, satu jalur kerja satu pemilik sesuai peta di `.github/ownership.toml`. CI wajib hijau sebelum PR dibaca. Data uji hanya sintetis atau publik berlisensi jelas. Laporan celah keamanan masuk lewat [SECURITY.md](SECURITY.md), bukan Issue publik.

</details>

<details>
<summary>Atribut pihak ketiga</summary>

- Geometri merek Nalar asli, dirancang dan dijaga di `app/nalar-identity/src/mark.rs`.
- Wordmark memakai fon Inter, berlisensi SIL Open Font License 1.1, dengan catatan commit dan hash SHA-256 di [app/nalar-identity/ATTRIBUTION.md](app/nalar-identity/ATTRIBUTION.md).
- 180 ikon di `app/app-designsystem/assets/icons/` berasal dari Fluent System Icons, berlisensi MIT, dengan berkas atribusi di folder yang sama.
- Notifikasi dependensi untuk rilis digenerate otomatis oleh `cargo xtask notices`.

</details>

## Kejujuran kecil

- Belum ada rilis stabil; tag `nightly` berganti isi tanpa pengumuman.
- Paket Nightly berisi jendela awal, bukan antarmuka statistik yang lengkap.
- 175 dari 882 metode siap bicara; PLS-SEM, CB-SEM, ekonometrika deret waktu, dan inferensi kausal masih di rak.
- Verifikasi referensi numerik belum berjalan; hasil mesin belum dibandingkan dengan referensi pihak ketiga.

## Menyumbang

Pintunya terbuka untuk yang membawa kopi dan kesabaran.

- Fork, lalu buat branch sesuai jalur kerja (`core/`, `app/`, `platform/`, `methods/`).
- Rust untuk kode; YAML hanya di `.github/` dan hanya memanggil `cargo xtask`.
- Conventional Commits; CI wajib hijau sebelum PR dibaca.
- Rincian lengkap menunggu di [CONTRIBUTING.md](CONTRIBUTING.md).

---

Kalau suatu malam jendela ini terbuka dan angkanya diam-diam sudah berbaris, itu tanda suratnya sampai. Sekarang giliranmu menuliskan balasannya, satu perintah demi satu perintah.

[Apache-2.0](LICENSE) · [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases) · [Laporan keamanan](SECURITY.md)
