# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 89 | 1 | 20 | 0 | 182 |
| AGEN-2 | 174 | 1 | 7 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 4 | 5 |
| APP | 2 | 50 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | A-003 Studi desain: panduan Windows 11 | A-004 Studi desain: WinUI 3 Gallery dan Fluent UI; A-005 Studi desain: JASP dan jamovi; A-006 Studi desain: SmartPLS, EViews, Stata, SPSS |
| AGEN-2 | C-014 Pustaka fondasi: inti deret waktu | C-010 Pustaka fondasi: formula dan matriks desain; C-015 Pustaka fondasi: pembangun hasil dan generator dokumen metode; C-101 Metode `general.descriptives` [P1]: 4 ID |

## Jurnal terakhir

- AGEN-1: 2026-12-24 07:26 UTC, A-003 dimulai
- AGEN-1: 2026-12-24 07:16 UTC, A-002 selesai
- AGEN-1: 2026-12-24 07:05 UTC, A-002 dimulai
- AGEN-2: 2026-12-24 07:18 UTC, C-014: selesai
- AGEN-2: 2026-12-24 07:03 UTC, C-014: inti deret waktu (dimulai)
- AGEN-2: 2026-12-24 06:42 UTC, C-012: selesai

## Mutu

| Ukuran | Nilai |
|---|---|
| `purity src` | lulus |
| `purity deps` | lulus |
| Verifikasi referensi | belum ada (P-011, P-012) |
| Metode `implemented` dan `planned` | katalog mesin belum dibuat (P-042) |
| Ukuran biner dan waktu mulai | belum ada biner (P-009, P-010) |

## Kata kunci `unsafe` per crate

| Crate | Jumlah |
|---|---|
| `platform/xtask` | 0 |
| `rust-core/stat-api` | 0 |
| `rust-core/stat-contract` | 0 |
| `rust-core/stat-data` | 0 |
| `rust-core/stat-linalg` | 3 |
| `rust-core/stat-math` | 0 |
| `rust-core/stat-methods` | 0 |
| `rust-core/stat-model` | 0 |
| `rust-core/stat-optim` | 0 |
| `rust-core/stat-resample` | 0 |
| `rust-core/stat-ts` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 1 |
| `protocol-gap` | 1 |
