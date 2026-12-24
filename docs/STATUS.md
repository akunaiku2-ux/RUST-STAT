# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 88 | 0 | 22 | 0 | 182 |
| AGEN-2 | 173 | 0 | 9 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 4 | 5 |
| APP | 4 | 48 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | - | A-005 Studi desain: JASP dan jamovi; A-006 Studi desain: SmartPLS, EViews, Stata, SPSS; A-007 Studi desain: aplikasi desktop Rust modern |
| AGEN-2 | - | C-015 Pustaka fondasi: pembangun hasil dan generator dokumen metode; C-101 Metode `general.descriptives` [P1]: 4 ID; C-102 Metode `general.crosstabs` [P1]: 2 ID |

## Jurnal terakhir

- AGEN-1: 2026-12-24 08:05 UTC, sumber A-004 terbukti di `main`
- AGEN-1: 2026-12-24 07:59 UTC, draf A-004 diverifikasi lokal
- AGEN-1: 2026-12-24 07:45 UTC, A-004 dimulai
- AGEN-2: 2026-12-24 07:46 UTC, C-010: selesai
- AGEN-2: 2026-12-24 07:18 UTC, C-014: selesai
- AGEN-2: 2026-12-24 07:03 UTC, C-014: inti deret waktu (dimulai)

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
| `for:agent1` | 1 |
| `for:agent2` | 1 |
| `interface-request` | 1 |
| `protocol-gap` | 1 |
