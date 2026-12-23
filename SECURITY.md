# Kebijakan keamanan

## Versi yang didukung

Belum ada rilis. Setelah rilis pertama, perbaikan keamanan diberikan untuk rilis stabil terbaru dan
build Nightly.

## Melaporkan kerentanan

1. Bila tersedia, gunakan tab **Security**, lalu **Report a vulnerability** (laporan privat).
2. Bila tidak tersedia, buka Issue yang hanya meminta kontak privat. **Jangan** menulis detail
   eksploit, berkas berbahaya, atau data pribadi di Issue publik.

Penanganan bersifat upaya terbaik tanpa janji waktu. Setelah diperbaiki, kerentanan dicatat di
`CHANGELOG.md`.

## Cakupan

Aplikasi tidak memakai jaringan dan tidak mengirim telemetri. Yang paling relevan: pembacaan berkas
data dan proyek, installer, serta rantai pasok build (dependensi dan workflow CI).

## English summary

Report vulnerabilities privately through GitHub's "Report a vulnerability" button when available;
otherwise open an issue asking for a private contact, without exploit details.
