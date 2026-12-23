# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 93 | 1 | 14 | 0 | 182 |
| AGEN-2 | 178 | 0 | 4 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 11 | 30 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 1 | 6 |
| APP | 0 | 52 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | P-042.1 Registri metode dari A.8 (prasyarat C-002) | C-002 Walking skeleton; A-001 Audit lingkungan & ADR-0001; A-002 Studi desain: Fluent 2 Design System |
| AGEN-2 | - | C-009 Pustaka fondasi: optimasi numerik dan integrasi; C-011 Pustaka fondasi: inti model linear dan kovarians robust; C-012 Pustaka fondasi: resampling dan RNG |

## Jurnal terakhir

- AGEN-1: 2026-12-23 09:25 UTC, P-042.1 dimulai (prasyarat C-002)
- AGEN-1: 2026-12-23 09:17 UTC, C-001 selesai
- AGEN-1: 2026-12-23 09:00 UTC, C-001: codec Brotli dibuang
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
| `rust-core/stat-data` | 0 |
| `rust-core/stat-linalg` | 3 |
| `rust-core/stat-math` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 1 |
| `protocol-gap` | 1 |
