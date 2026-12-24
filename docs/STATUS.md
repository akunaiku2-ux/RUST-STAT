# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 91 | 1 | 18 | 0 | 182 |
| AGEN-2 | 176 | 0 | 6 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 4 | 5 |
| APP | 0 | 52 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | A-001 Audit lingkungan & ADR-0001 | A-002 Studi desain: Fluent 2 Design System; A-003 Studi desain: panduan Windows 11; A-004 Studi desain: WinUI 3 Gallery dan Fluent UI |
| AGEN-2 | - | C-012 Pustaka fondasi: resampling dan RNG; C-014 Pustaka fondasi: inti deret waktu; C-010 Pustaka fondasi: formula dan matriks desain |

## Jurnal terakhir

- AGEN-1: 2026-12-24 06:28 UTC, C-002 selesai dan A-001 dimulai
- AGEN-1: 2026-12-23 10:53 UTC, C-002.2 selesai, C-002 dimulai
- AGEN-1: 2026-12-23 10:20 UTC, C-002.1 selesai, C-002.2 dimulai
- AGEN-2: 2026-12-23 12:40 UTC, C-011: selesai
- AGEN-2: 2026-12-23 12:05 UTC, C-011: model linear dan kovarians robust (dimulai)
- AGEN-2: 2026-12-23 10:47 UTC, C-009: optimasi dan integrasi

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

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 1 |
| `protocol-gap` | 1 |
