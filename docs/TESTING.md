# Panduan pengujian oleh pemilik

**Keadaan saat ini: kerangka.** Belum ada build yang bisa diuji. Rilis Nightly pertama dibuat
tugas P-041 (lihat [STATUS.md](STATUS.md)); sesudahnya langkah di bawah berlaku, dan daftar
periksa diperbarui setiap kali ada fitur baru.

## 1. Mengunduh build terbaru

1. Buka halaman [Releases](https://github.com/akunaiku2-ux/RUST-STAT/releases), rilis bertag
   `nightly`. Tidak perlu login.
2. Cari tahu arsitektur komputer: **Settings > System > About > System type**, atau jalankan
   `systeminfo` di Command Prompt dan lihat baris `System Type` (`x64-based PC` atau
   `ARM64-based PC`).
3. Unduh salah satu, sesuai arsitektur:
   - `Nalar-nightly-win-x64.exe` atau `Nalar-nightly-win-arm64.exe` (satu berkas), atau
   - `Nalar-nightly-win-x64-portable.zip` atau `...-arm64-portable.zip` (data tersimpan di
     sampingnya).
4. Unduh juga `SHA256SUMS` dan `BUILD-INFO.txt`.

## 2. Memeriksa keaslian berkas

Di PowerShell, pada folder unduhan:

```powershell
Get-FileHash .\Nalar-nightly-win-x64.exe -Algorithm SHA256
```

Nilai `Hash` harus sama (huruf besar atau kecil tidak penting) dengan baris berkas itu di
`SHA256SUMS`. Bila berbeda, hapus berkasnya dan laporkan.

## 3. Menjalankan tanpa instalasi

1. Untuk `.zip`: klik kanan, **Extract All**, lalu buka folder hasilnya.
2. Klik dua kali `Nalar.exe` (atau berkas `.exe` yang diunduh).
3. Selama belum ditandatangani, SmartScreen menampilkan "Windows protected your PC". Sesudah
   pemeriksaan di bagian 2 cocok, pilih **More info**, lalu **Run anyway**.
4. Bila **Windows Security > App & browser control > Smart App Control** aktif, Windows dapat
   memblokir berkas tanpa tanda tangan dan tidak menawarkan **Run anyway**. Gunakan komputer lain
   untuk menguji; jangan mematikan perlindungan hanya untuk ini bila komputer itu Anda pakai
   sehari-hari.
5. Bila antivirus mengarantina berkas, jangan menambahkan pengecualian sebelum SHA-256 cocok;
   laporkan nama deteksinya lewat Issue.

## 4. Lokasi data dan cara mereset

- Mode portabel (berkas `portable.mode` di samping `Nalar.exe`, atau argumen `--portable`): folder
  `NalarData` di samping `Nalar.exe`.
- Mode standar: `%APPDATA%\Nalar` (pengaturan) dan `%LOCALAPPDATA%\Nalar` (simpan-otomatis,
  cache, laporan kerusakan).

Mereset aplikasi: tutup Nalar, lalu hapus folder data tersebut.

## 5. Daftar periksa asap

Tandai tiap butir lulus atau gagal; hasil yang diharapkan tertulis sesudah tanda titik dua.

1. Jalankan `Nalar.exe` dari folder Unduhan tanpa instalasi: jendela utama muncul, judulnya
   memuat versi dan tanda **NIGHTLY**.
2. **Bantuan > Tentang**: versi, SHA commit, tanggal build, arsitektur, mode data, dan jalur data
   sesuai dengan `BUILD-INFO.txt` dan komputer Anda.
3. Buka data contoh statistik umum, jalankan satu analisis deskriptif: tabel rapi dan lencana
   tingkat verifikasi terlihat.
4. Jalankan regresi linear pada data contoh: koefisien, galat baku, dan interval kepercayaan
   tampil.
5. Jalankan satu metode deret waktu: tabel dan grafik tampil.
6. Jalankan model panel (efek tetap): hasil dan catatan asumsi tampil.
7. Jalankan difference-in-differences: estimasi beserta intervalnya tampil.
8. Buka contoh PLS-SEM, jalankan modelnya di kanvas: loading dan koefisien jalur tampil.
9. Pilih metode bertanda "Segera hadir": ada penjelasan, tidak bisa dijalankan, tidak crash.
10. Ubah satu nilai data, **Undo** (Ctrl+Z), lalu **Redo** (Ctrl+Y): nilai kembali persis.
11. Impor berkas CSV berisi angka desimal dan teks: nama kolom, tipe, dan nilai benar.
12. Impor berkas XLSX dengan dua lembar: lembar dapat dipilih dan isinya benar.
13. Salin tabel hasil ke Excel: tiap angka di selnya sendiri dan terbaca sebagai angka.
14. Salin tabel hasil ke Word: susunan tabel terjaga.
15. Ekspor LaTeX, HTML, SVG, dan PNG: keempat berkas terbentuk dan bisa dibuka.
16. Ganti tema terang, gelap, dan kontras tinggi: semua teks terbaca.
17. Ganti bahasa Indonesia dan Inggris: seluruh teks antarmuka ikut berganti.
18. Kecilkan jendela dan ubah skala layar (100% sampai 200%): tidak ada teks terpotong atau
    kontrol yang hilang.
19. Buat `portable.mode` di samping `Nalar.exe` lalu jalankan: data muncul di `NalarData`, dan
    tidak ada berkas baru di `%APPDATA%\Nalar`.
20. Ubah data, tutup paksa lewat Task Manager, buka lagi: Nalar menawarkan pemulihan dan
    perubahan kembali.
21. Buka palet perintah (Ctrl+Shift+P): perintah dapat dicari dan dijalankan.
22. Coba setiap pintasan yang tertulis di menu: semuanya bekerja sesuai labelnya.
23. Buka setiap menu, tab, dan panel: tidak ada tombol yang tidak melakukan apa pun.
24. Seret berkas data dari Explorer ke jendela: berkas terbuka.
25. Simpan proyek `.nalar`, tutup, lalu buka lagi: data dan hasil sama.
26. Nyalakan Narrator (Ctrl+Win+Enter) dan telusuri menu serta hasil: nama kontrol dibacakan
    dengan bermakna.
27. **Bantuan > Salin info diagnostik**, lalu tempel di Notepad: teksnya lengkap tanpa data
    pribadi.

## 6. Melaporkan bug

Buka [Issues](https://github.com/akunaiku2-ux/RUST-STAT/issues/new/choose), pilih **Laporan bug**,
isi langkah reproduksi dan hasil yang diharapkan, lalu tempel info diagnostik (butir 27).
Repositori ini publik: jangan melampirkan data pribadi.

## 7. Kembali ke versi sebelumnya

Unduh rilis stabil sebelumnya dari halaman Releases dan jalankan berkas itu. Rilis `nightly`
ditimpa setiap kali diperbarui, jadi simpan salinan build yang ingin dipertahankan. Sebelum
berganti versi dalam mode portabel, salin folder `NalarData` sebagai cadangan.
