# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 93 | 1 | 13 | 0 | 182 |
| AGEN-2 | 178 | 0 | 4 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 11 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 0 | 7 |
| APP | 0 | 52 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | C-001 Audit lingkungan & ADR-0001 | C-002 Walking skeleton; A-001 Audit lingkungan & ADR-0001; A-002 Studi desain: Fluent 2 Design System |
| AGEN-2 | - | C-009 Pustaka fondasi: optimasi numerik dan integrasi; C-011 Pustaka fondasi: inti model linear dan kovarians robust; C-012 Pustaka fondasi: resampling dan RNG |

## Jurnal terakhir

- AGEN-1: 2026-12-23 08:50 UTC, C-001 dimulai
- AGEN-1: 2026-12-23 08:34 UTC, P-007.1 selesai; `main` sempat merah oleh tes acak
- AGEN-1: 2026-12-23 08:20 UTC, P-007.1 (ADR dan templat PR berbahasa Inggris)
- AGEN-2: 2026-12-23 07:30 UTC, C-008 (distribusi dan fungsi khusus)
- AGEN-2: 2026-12-23 06:36 UTC, C-003 (aljabar linear)
- AGEN-2: 2026-12-23 05:38 UTC, persiapan C-003 selama menunggu G1

## Mutu

| Ukuran | Nilai |
|---|---|
| `purity src` | lulus |
| `purity deps` | gagal |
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
| `blocked-by-agent2` | 1 |
| `blocker` | 1 |
| `for:agent2` | 2 |
| `for:methods` | 1 |
| `protocol-gap` | 1 |
