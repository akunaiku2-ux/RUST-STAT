# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 87 | 1 | 24 | 0 | 182 |
| AGEN-2 | 170 | 0 | 12 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 5 | 6 |
| APP | 5 | 47 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | C-002.4 KIM v1 aditif untuk terjemahan posisi kategori grafik | A-006 Studi desain: SmartPLS, EViews, Stata, SPSS; A-007 Studi desain: aplikasi desktop Rust modern; A-008 Sintesis bahasa desain |
| AGEN-2 | - | C-103 Metode `general.assumptions` [P1]: 4 ID; C-104 Metode `general.ttest` [P1]: 3 ID; C-105 Metode `general.anova` [P1]: 4 ID |

## Jurnal terakhir

- AGEN-1: 2026-12-24 10:08 UTC, C-002.4 dimulai (Issue #66)
- AGEN-1: 2026-12-24 09:08 UTC, sumber A-005 terbukti di `main`
- AGEN-1: 2026-12-24 09:00 UTC, draf A-005 diverifikasi lokal
- AGEN-2: 2026-12-24 09:52 UTC, C-102: `general.crosstabs` [P1] selesai
- AGEN-2: 2026-12-24 09:11 UTC, C-015.1: teks dua bahasa dan kolom terbatas (Issue #61)
- AGEN-2: 2026-12-24 09:00 UTC, C-101: selesai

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
| `for:agent1` | 1 |
| `for:agent2` | 1 |
| `interface-request` | 1 |
| `protocol-gap` | 1 |
