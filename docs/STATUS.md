# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 88 | 1 | 22 | 0 | 182 |
| AGEN-2 | 172 | 0 | 10 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 4 | 6 |
| APP | 4 | 48 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | C-002.3 KIM v1 aditif untuk hasil dwibahasa, anotasi grafik, dan kolom terbatas | A-005 Studi desain: JASP dan jamovi; A-006 Studi desain: SmartPLS, EViews, Stata, SPSS; A-007 Studi desain: aplikasi desktop Rust modern |
| AGEN-2 | - | C-101 Metode `general.descriptives` [P1]: 4 ID; C-102 Metode `general.crosstabs` [P1]: 2 ID; C-103 Metode `general.assumptions` [P1]: 4 ID |

## Jurnal terakhir

- AGEN-1: 2026-12-24 08:23 UTC, draf C-002.3 diverifikasi lokal
- AGEN-1: 2026-12-24 08:20 UTC, C-002.3 dimulai (Issue #57)
- AGEN-1: 2026-12-24 08:05 UTC, sumber A-004 terbukti di `main`
- AGEN-2: 2026-12-24 08:30 UTC, C-015: selesai
- AGEN-2: 2026-12-24 08:20 UTC, C-015: pembangun hasil dan halaman metode (dimulai)
- AGEN-2: 2026-12-24 07:46 UTC, C-010: selesai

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
| `rust-core/stat-report` | 0 |
| `rust-core/stat-resample` | 0 |
| `rust-core/stat-ts` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent1` | 1 |
| `for:agent2` | 1 |
| `interface-request` | 1 |
| `protocol-gap` | 1 |
