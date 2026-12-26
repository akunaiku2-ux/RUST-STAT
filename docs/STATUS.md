# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 81 | 1 | 30 | 0 | 182 |
| AGEN-2 | 154 | 0 | 28 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 12 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 6 | 5 |
| APP | 10 | 42 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | P-008 Skema kontrak `contracts/v1/` | P-042 Registri metode terstruktur dan `registry-check`; P-009 Biner halo Windows Rust-murni; P-010 Pemeriksaan biner PE dan kemurnian |
| AGEN-2 | - | P-101 Data referensi independen: C-101 sampai C-108; P-102 Data referensi independen: C-109 sampai C-116; P-103 Data referensi independen: C-117 sampai C-118 |

## Jurnal terakhir

- AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2026-12-26 UTC), validasi boon dan exception lisensi P-008
- AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2026-12-26 UTC), koreksi validator PLATFORM setelah guard merah
- AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2026-12-26 UTC), P-008 CORE merged dan PLATFORM disiapkan
- AGEN-2: 2026-12-25 09:22 UTC, C-107: `general.nonpar` [P1] selesai
- AGEN-2: 2026-12-25 08:14 UTC, C-106: `general.posthoc` [P1] selesai
- AGEN-2: 2026-12-24 12:30 UTC, C-105: `general.anova` [P1] selesai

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
| `app/app-designsystem` | 0 |
| `app/app-testkit` | 0 |
| `app/nalar-graphics` | 0 |
| `app/nalar-identity` | 0 |
| `platform/windows-services` | 0 |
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
| `bug` | 2 |
| `for:agent2` | 2 |
| `for:platform` | 1 |
| `protocol-gap` | 1 |
