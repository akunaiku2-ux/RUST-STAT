# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 92 | 1 | 17 | 0 | 182 |
| AGEN-2 | 177 | 0 | 5 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 3 | 6 |
| APP | 0 | 52 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | C-002 Walking skeleton | A-001 Audit lingkungan & ADR-0001; A-002 Studi desain: Fluent 2 Design System; A-003 Studi desain: panduan Windows 11 |
| AGEN-2 | - | C-011 Pustaka fondasi: inti model linear dan kovarians robust; C-012 Pustaka fondasi: resampling dan RNG; C-014 Pustaka fondasi: inti deret waktu |

## Jurnal terakhir

- AGEN-1: 2026-12-23 10:53 UTC, C-002.2 selesai, C-002 dimulai
- AGEN-1: 2026-12-23 10:20 UTC, C-002.1 selesai, C-002.2 dimulai
- AGEN-1: 2026-12-23 09:50 UTC, C-002.1 dipersempit
- AGEN-2: 2026-12-23 10:47 UTC, C-009: optimasi dan integrasi
- AGEN-2: 2026-12-23 08:31 UTC, C-008: perbaikan sesudah merge (Issue #31)
- AGEN-2: 2026-12-23 07:30 UTC, C-008 (distribusi dan fungsi khusus)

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
| `rust-core/stat-optim` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 1 |
| `protocol-gap` | 1 |
