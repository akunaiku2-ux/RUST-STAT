---
name: repo-readme
description: Aturan permanen README Nalar untuk setiap agen dan kontributor. Mengunci sidik jari identitas (arketipe, motif SVG, spesifikasi gerak, persona suara), matriks pemicu otomatis (kapan README wajib ikut diubah dan kapan harus diam), hukum suara tongkrongan Medan tanpa "aku" dan tanpa titik dua prosa, serta standar SVG murni berpasangan gelap-terang. Jalankan `cargo xtask readme guard` sebelum PR; langkah `readme-guard` di CI menegakkan bagian yang bisa diperiksa mesin.
---

# SKILL repo-readme, Nalar

README Nalar itu obrolan tongkrongan Medan, bukan brosur jualan. Dokumen ini mengunci
identitasnya agar setiap perubahan berikutnya tetap satu suara, tetap jujur, dan tetap
lulus `cargo xtask readme guard`.

## 1. Sidik jari identitas (terkunci; hanya diubah lewat keputusan desain baru)

| Lapisan | Nilai terkunci |
| --- | --- |
| Arketipe tata letak | README sebagai obrolan tongkrongan Medan, pembuka menyapa pembaca, penutup balik ke ajakan jalan satu perintah lagi |
| Motif SVG | Kru lima kartu pastel bertema statistik, satu karya berbeda per kartu, hero kurva densitas dengan pita kepercayaan, arsip paket langit dengan glyph statistik dan kilat mint, tempo bar langit-lavender, rak proporsi amplop langit-pasir, piramida prioritas mint-blush dari data katalog nyata; satu aksen per kartu, ≤ 5 warna |
| Spesifikasi gerak | CSS `@keyframes` murni, hindari JS dan SMIL; hero menyusun kertas milimeter, menggambar sumbu dan kurva 2.2 s `cubic-bezier(0.33, 0, 0.25, 1)`, memunculkan titik ukur dengan cincin, lalu butir aksen menyusuri kurva dengan jeda di puncak (12 s lingkaran); arsip menyusun kotak, menggambar kabel, lalu paket melompat dengan easing per segmen `cubic-bezier(0.33, 0, 0.25, 1)`, kilat pengakuan di kotak tujuan, dan dua penjaga berpatroli bergantian per 12 s lingkaran; `transform-box: fill-box` pada semua elemen beranimasi, `prefers-reduced-motion` wajib |
| Palet gelap | panel `#182129`, teks `#F3F7FA` (sekunder 72% opacity), garis `#42515C`; kru hue pastel `#A6D8FF` langit, `#ABE3C9` mint, `#CBB9F4` lavender, `#F6BCCB` merah muda, `#EFD9B8` pasir; maksimal dua hue per kartu |
| Palet terang | panel `#F8FAFC`, teks `#17242E`, garis `#CBD5DC`; hue kru dibalik menjadi jenuh sedang `#5D9CDA`, `#6FBF98`, `#9C8BDD`, `#E49AB0`, `#C4A468` agar kontras teks tetap ≥ 4.5:1; maksimal dua hue per kartu |
| Persona suara | tongkrongan Medan, keras, blak-blakan, tengil tipis, santai; panggil `kau`, `kelen`, `awak`; tanpa "aku", "saya", "kami" |
| Metafora inti | 882 metode sebagai amplop di rak, xtask sebagai penjaga yang ronda tiap malam, akses jaringan sebagai tangan terlipat, angka mesin sebagai hasil kerja nyata |
| Pemicu guard | `cargo xtask readme guard` (langkah workflow `.github/workflows/readme-guard.yml`) |

## 2. Hukum suara (wajib; `cargo xtask readme guard` memperingatkan pelanggarannya)

1. Nol kata tunggal `aku`, `akulah`, `akupun`, `diriku`; panggil pembaca dengan `kau`,
   `kelen`, atau `awak`. `saya` dan `kami` juga dilarang di prosa.
2. Nol titik dua (`:`) di prosa, judul, daftar, kutipan, keterangan gambar, dan `<text>` SVG.
   Titik dua hanya boleh hidup di URL, blok kode, inline code, YAML, shell, dan XML/CSS SVG.
3. Gaya tongkrongan Medan, ceplas-ceplos tapi akrab dan aman; kalimat pendek-panjang natural,
   jangan terdengar seperti terjemahan. Diksi khas (`bah`, `bujang lah`, `alamak`, `cemana`,
   `paten kali`, `gak kaleng-kaleng`, `cak kau tengok`, `palak kali`, `tak usah ribet`,
   `gas`, `sikat`, `selow`, `jangan cemen`) dipakai seperlunya sesuai konteks, bukan
   ditempel semua sekaligus; 1-2 majas per bagian yang tumbuh dari mekanisme asli repo.
4. Batas aman keras; dilarang makian kasar atau vulgar berat, rasisme, SARA, hinaan fisik
   atau personal, pelecehan, dan ujaran kebencian; tongkrongan tetap ramah pendatang baru.
   Dilarang juga kalke penerjemah (`yang mana`, `di mana` relatif, `hal ini memungkinkan`),
   buka-bukaan birokrasi, frasa "bukan sekadar", buzzword Inggris (`seamless`, `modern`,
   `revolusioner`, `solusi terbaik`), em-dash tics, dan drama berlebihan.
5. Fakta teknis, perintah, tabel, izin, dan lisensi tetap 100% literal dan bisa disalin.

### Tiga pasang contoh untuk Nalar

| Ketuk (tolak) | Jemput (pakai) |
| --- | --- |
| Aplikasi statistik revolusioner dengan pengalaman seamless tanpa batas | Coba bayang, butuh satu uji-t tapi buka tiga aplikasi dulu, palak kali, kan? |
| Dengan memanfaatkan teknologi terkini, kami memastikan keamanan data Anda | Tanpa jaringan, tanpa telemetri; semua hitung tinggal di perangkat kelen |
| Catatan penting: toolchain yang digunakan adalah versi 1.100.1 | Toolchainnya terkunci di `rust-toolchain.toml`, `1.100.1`, biarkan Cargo yang ngitung |

## 3. Standar SVG (`.github/assets/`, pasangan gelap dan terang)

1. XML mandiri yang valid, `xmlns`, `viewBox`, `width`, `height`, `role="img"`, `<title>`,
   `<desc>`; satu blok `<style>` berisi `@keyframes` CSS murni; tanpa `<script>`, `on*=`,
   `<foreignObject>`, SMIL, `@import`, atau `href` eksternal.
2. Elemen beranimasi hidup di dalam `<g>` statis dengan `transform-box: fill-box;`
   `transform-origin: center;`; posisi dasar adalah kondisi akhir yang terlihat.
3. Setiap SVG beranimasi menyertakan blok `@media (prefers-reduced-motion: reduce)`.
4. Palet mengikuti tabel identitas di atas, maksimal 5 warna hex per kartu, satu aksen dari kru pastel, kontras teks
   minimal 4.5:1, grid 4px, padding teks minimal 16px, tidak ada garis yang menembus kotak,
   ujung chevron menyentuh tepi kotak.
5. Hard cap 81920 byte per berkas, target nyaman di bawah 12 KB; aman sampai lebar 320px.
6. Teks di dalam SVG gaya tongkrongan singkat (jangan meluber keluar kotak), tanpa `aku` dan
   tanpa titik dua; kalimat sudah diceritakan README, SVG menunjukkan; jangan mengulang
   paragraf README di dalam gambar.
7. README menyematkan lewat `<picture>` + `prefers-color-scheme` gelap dan terang plus
   fallback `<img>`; dilarang menyematkan gambar, video, GIF, screenshot, atau mockup.
8. Portofolio membagi lima rasio agar layar HP tidak melihat deret banner yang seragam;
   hero 720×230 pita banner, arch 640×640 persegi, motion 660×520 tegak, shelf 620×500
   seimbang, pyramid 620×560 nyaris persegi. Konten mengisi bingkai sampai pinggir tanpa
   zona mati kanan atau bawah, glyph dan label berdiri di margin yang bebas teks, dan
   koordinat lulus audit tabrakan geometris (teks-teks, teks-kotak, teks-titik) sebelum
   berkas ditulis; kartu prioritas kini bernama `pyramid-*.svg`, bukan `stack-*.svg`.

## 4. Matriks pemicu otomatis (MUST UPDATE vs SKIP)

### MUST UPDATE README (dan SVG terkait) di PR yang sama

1. Fitur, metode, modul, protokol, penyimpanan, atau alur kerja ditambah, diubah, dihapus,
   atau stabil (sentuh `arch-*.svg` bila alur berubah).
2. Perubahan target build, toolchain, versi Rust, artifact rilis, atau channel distribusi.
3. Perubahan perintah `cargo xtask` publik, skema kontrak di `contracts/v1`, atau API mesin.
4. Perubahan keamanan, privasi, jaringan, telemetri, penandatanganan, atau kebijakan
   kerentanan (`SECURITY.md`).
5. Perubahan lisensi, atribusi pihak ketiga, atau aturan sumbangsih.
6. Perubahan identitas desain (palet, gerak, merek) yang membuat palet SVG di README basi.
7. Tonggak nyata yang mengubah status kejujuran kecil (misalnya rilis stabil pertama).
8. Katalog metode bergeser; angka pada README, kartu rak amplop (misalnya 180 dari 882), dan
   kartu piramida prioritas (143/143, 37/313, 0/426) wajib mengikuti `docs/STATUS.md` hasil
   regenerasi terbaru.

### SKIP (biarkan README diam)

1. Refactor internal tanpa perubahan perilaku, API, arsitektur, atau perintah publik.
2. Perbaikan bug yang mengembalikan perilaku yang sudah didokumentasikan.
3. Hanya tes, format, komentar, penamaan internal, atau tweak piksel UI minor.
4. Bump dependensi patch tanpa perubahan syarat build atau fitur.
5. Draft, eksperimen `dev-rust`/`dev-windows`, dan penyesuaian cache CI.

### Reminder sinkron otomatis

`cargo xtask readme guard` membandingkan berkas yang berubah di PR dengan jalur berisyarat
(manifest, `contracts/v1/`, `docs/adr/`, `docs/design/`, workflow, `LICENSE`, entri publik).
Sentuh jalur itu tanpa `README.md` dan guard menuliskan peringatan, bukan pemblokiran.

## 5. Aturan sunting bedah

1. Perbarui hanya bagian README dan SVG yang terdampak; pertahankan pasangan gelap-terang,
   arketipe tongkrongan, dan penutup yang balik ke ajakan jalan.
2. Jangan menebak fakta; setiap angka dan perintah dibaca ulang dari sumbernya
   (`Cargo.toml`, `rust-toolchain.toml`, `docs/STATUS.md`, `docs/CHARTER.md`, workflow).
3. Jalankan `cargo xtask readme guard` dan `cargo xtask quality` sebelum push.
4. Catat di ringkasan PR salah satu dari `README: Updated (<bagian>)` atau
   `README: N/A (<alasan dari matriks SKIP>)`.
