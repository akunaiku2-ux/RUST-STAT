# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 86 | 1 | 25 | 0 | 182 |
| AGEN-2 | 169 | 0 | 13 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 6 | 5 |
| APP | 5 | 47 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | A-006 Studi desain: SmartPLS, EViews, Stata, SPSS | A-007 Studi desain: aplikasi desktop Rust modern; A-008 Sintesis bahasa desain; A-044 Sistem ikon dan identitas visual Nalar |
| AGEN-2 | - | C-104 Metode `general.ttest` [P1]: 3 ID; C-105 Metode `general.anova` [P1]: 4 ID; C-106 Metode `general.posthoc` [P1]: 3 ID |

## Jurnal terakhir

- AGEN-1: 2026-12-24 11:06 UTC, draf A-006 dan log riset diverifikasi lokal
- AGEN-1: 2026-12-24 10:40 UTC, closeout C-002.4 diverifikasi lokal
- AGEN-1: 2026-12-24 10:39 UTC, sumber C-002.4 terbukti di `main`
- AGEN-2: 2026-12-24 10:23 UTC, C-103: selesai
- AGEN-2: 2026-12-24 10:09 UTC, C-103: `general.assumptions` [P1] (dimulai)
- AGEN-2: 2026-12-24 09:52 UTC, C-102: `general.crosstabs` [P1] selesai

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
| `rust-core/stat-methods-basics` | 0 |
| `rust-core/stat-model` | 0 |
| `rust-core/stat-optim` | 0 |
| `rust-core/stat-report` | 0 |
| `rust-core/stat-resample` | 0 |
| `rust-core/stat-ts` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 1 |
| `protocol-gap` | 1 |
