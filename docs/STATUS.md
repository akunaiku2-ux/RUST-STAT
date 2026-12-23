# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 94 | 1 | 10 | 0 | 182 |
| AGEN-2 | 179 | 0 | 3 | 0 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 9 | 29 |
| MIGRASI | 1 | 0 |
| RISET | 0 | 1 |
| CORE | 0 | 7 |
| APP | 0 | 52 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | P-034 `AGENTS.md`, `docs/CHARTER.md`, README awal, `xtask status`, `docs/STATUS.md`, `docs/TESTING.md` | R-001 Riset fondasi mendalam dari internet; C-001 Audit lingkungan & ADR-0001; C-002 Walking skeleton |
| AGEN-2 | - | C-008 Pustaka fondasi: distribusi probabilitas; C-009 Pustaka fondasi: optimasi numerik dan integrasi; C-011 Pustaka fondasi: inti model linear dan kovarians robust |

## Jurnal terakhir

- AGEN-1: 2026-12-23 07:11 UTC, P-007 (CI kualitas repo)
- AGEN-1: 2026-12-23 06:39 UTC, P-006 (workflow dev-*)
- AGEN-1: 2026-12-23 06:25 UTC, P-035 (infrastruktur GitHub-native)
- AGEN-2: 2026-12-23 06:36 UTC, C-003 (aljabar linear)
- AGEN-2: 2026-12-23 05:38 UTC, persiapan C-003 selama menunggu G1
- AGEN-2: 2026-12-23 05:35 UTC, persiapan C-101 sampai C-108 selama menunggu G1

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
| `rust-core/stat-linalg` | 3 |
| `rust-core/stat-math` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `for:agent2` | 2 |
| `for:methods` | 1 |
| `protocol-gap` | 1 |
