# Status metode (AGEN-2)

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

Katalog mesin (`contracts/v1/method-registry.json`) dan hasil verifikasi referensi belum ada, jadi status per ID metode belum tersedia (P-042, P-011, P-012).

## Tugas

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-2 | 154 | 0 | 28 | 0 | 0 |

## Aktif

Tidak ada.

## Selesai

| ID | Tugas | Bukti |
|---|---|---|
| R-002 | Riset fondasi metode statistik | PR #11; `ci-guard` run 51251515494; `docs/research/methods-*.md`, `verified-claims-methods.md` |
| C-001M | Audit lingkungan dan ADR `METHODS-0001` | PR #13; `ci-guard` run 51252757766; ADR `METHODS-0001`; kompilasi MSVC dibuktikan di C-003 |
| C-003 | `stat-linalg` | PR #22; `ci` run 51266839538 (Linux, Windows x64, Windows ARM64), `ci-guard` run 51266839480; `docs/literature/linalg.md` |
| C-008 | Pustaka fondasi: distribusi probabilitas | PR #29; `ci` run 51275573431 (Linux, Windows x64, Windows ARM64); `docs/literature/distributions.md` |
| C-009 | Pustaka fondasi: optimasi numerik dan integrasi | PR #43; `dev-rust` run 51312902290; `docs/literature/optimisation.md` |
| C-011 | Pustaka fondasi: inti model linear dan kovarians robust | PR #46, `docs/literature/linear-model.md`; CI 51321311367, `dev-rust` 51322089792 |
| C-012 | Pustaka fondasi: resampling dan RNG | PR #49, `docs/literature/resampling.md`; CI 51528329736, `dev-rust` 51528368069 dan 51528403204 |
| C-014 | Pustaka fondasi: inti deret waktu | PR #52, `docs/literature/time-series.md`; CI 51534787076, `dev-rust` 51534389664 |
| C-010 | Pustaka fondasi: formula dan matriks desain | PR #55, `docs/literature/design.md`; `dev-rust` 51538808216 |
| C-015 | Pustaka fondasi: pembangun hasil dan generator dokumen metode | PR #58, `docs/literature/reporting.md`; `dev-rust` 51541484923 dan 51541610143 |
| C-101 | Metode `general.descriptives` [P1]: 4 ID | PR #64; `ci` run 51550113386; `docs/literature/descriptives.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-102 | Metode `general.crosstabs` [P1]: 2 ID | PR #68; `dev-rust` 51559273855 (20.000 kasus per sifat); `docs/literature/crosstabs.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-103 | Metode `general.assumptions` [P1]: 4 ID | `dev-rust` 51564741673 (20.000 kasus per sifat); `docs/literature/assumptions.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-104 | Metode `general.ttest` [P1]: 3 ID | `dev-rust` 51568779271 (20.000 kasus per sifat); `docs/literature/ttest.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-105 | Metode `general.anova` [P1]: 4 ID | `dev-rust` 51584252116 (20.000 kasus per sifat); `docs/literature/anova.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-106 | Metode `general.posthoc` [P1]: 3 ID | `dev-rust` 51745487566 (properti 256 kasus); uji penuh 51752515169; `docs/literature/posthoc.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-107 | Metode `general.nonpar` [P1]: 5 ID | `dev-rust` 51761469382 (21 uji nonpar); uji penuh crate 51761689283 (143 lulus); `docs/literature/nonpar.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-108 | Metode `general.corr` [P1]: 4 ID | `dev-rust` 51772703752 (164 uji crate lulus, termasuk 27 uji corr); `docs/literature/corr.md`; data referensi menyusul di P-101 (menunggu G3) |
| C-109 | Metode `general.reliability` [P1]: 2 ID | `dev-rust` 51783096784 (176 uji crate lulus, termasuk 12 uji reliability); `docs/literature/reliability.md`; data referensi menyusul di P-102 (menunggu G3) |
| C-110 | Metode `general.dimred` [P1]: 2 ID | `dev-rust` 51790030474 (seluruh uji crate lulus, termasuk 14 uji dimred); 51790795240 (uji halaman); `docs/literature/dimred.md`; data referensi menyusul di P-102 (menunggu G3) |
| C-111 | Metode `general.cluster` [P1]: 2 ID | `dev-rust` 51796596845 (seluruh uji crate lulus, termasuk uji cluster); 51795658604 (uji halaman); `docs/literature/cluster.md`; data referensi menyusul di P-102 (menunggu G3) |
| C-112 | Metode `general.discriminant` [P1]: 1 ID | `dev-rust` 51918957753 (15 uji discriminant lulus); ci 51918952496 (seluruh uji lulus, termasuk clippy); 51917399190 (uji halaman); `docs/literature/discriminant.md`; data referensi menyusul di P-102 (menunggu G3) |
| C-113 | Metode `general.reg` [P1]: 6 ID | `ci` 51929809254 (seluruh uji lulus, termasuk clippy dan Windows); ci-guard 51929809240; `dev-rust` 51930387460 (uji halaman); `docs/literature/reg.md`; data referensi menyusul di P-102 (menunggu G3) |
| C-114 | Metode `general.glm` [P1]: 2 ID | `ci` 51937461636 (seluruh uji lulus, termasuk clippy dan Windows); ci-guard 51937461678; `dev-rust` 51938640047 (uji halaman); `docs/literature/glm.md`; data referensi menyusul di P-102 (menunggu G3) |
| C-115 | Metode `general.mixed` [P1]: 1 ID | - |
| C-116 | Metode `general.survival` [P1]: 2 ID | - |
| C-117 | Metode `general.diag` [P1]: 2 ID | - |
| C-118 | Metode `general.missing` [P1]: 1 ID | - |
