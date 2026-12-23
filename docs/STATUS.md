# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 94 | 1 | 15 | 0 | 182 |
| AGEN-2 | 178 | 0 | 4 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 1 | 8 |
| APP | 0 | 52 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | C-002.1 `stat-contract` (prasyarat C-002) | C-002.2 `stat-data`: tampilan data dan antarmuka metode (prasyarat C-002); C-002 Walking skeleton; A-001 Audit lingkungan & ADR-0001 |
| AGEN-2 | - | C-009 Pustaka fondasi: optimasi numerik dan integrasi; C-011 Pustaka fondasi: inti model linear dan kovarians robust; C-012 Pustaka fondasi: resampling dan RNG |

## Jurnal terakhir

- AGEN-1: 2026-12-23 09:50 UTC, C-002.1 dipersempit
- AGEN-1: 2026-12-23 09:39 UTC, P-042.1 selesai, C-002.1 dimulai
- AGEN-1: 2026-12-23 09:25 UTC, P-042.1 dimulai (prasyarat C-002)
- AGEN-2: 2026-12-23 08:31 UTC, C-008: perbaikan sesudah merge (Issue #31)
- AGEN-2: 2026-12-23 07:30 UTC, C-008 (distribusi dan fungsi khusus)
- AGEN-2: 2026-12-23 06:36 UTC, C-003 (aljabar linear)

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
| `rust-core/stat-contract` | 0 |
| `rust-core/stat-data` | 0 |
| `rust-core/stat-linalg` | 3 |
| `rust-core/stat-math` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 1 |
| `protocol-gap` | 1 |
