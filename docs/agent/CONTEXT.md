# CONTEXT: memori kerja ringkas (diperbarui di setiap batas tugas)

## Lingkungan
- MODE-GH: tanpa Rust di sandbox; semua kompilasi/tes di GitHub Actions.
- Satu branch sesi `arena/207dea8f-rust-stat`; topi ditandai trailer `Workstream:`.
- Shell hanya menjangkau github.com, api.github.com, codeload, npm, PyPI. Log run Actions berada
  di blob storage yang tidak terjangkau; umpan balik CI dibaca dari anotasi check-run dan
  komentar PR (CI Digest, P-035).
- Token: GitHub App, tanpa izin Administration/Secrets (403 pada endpoint tersebut).
- Pra-pemeriksaan format lokal: `node /tmp/tools/fmt.mjs <berkas.rs>` (rustfmt WASM, di luar repo,
  dibuat ulang tiap sesi; bukan bukti).

## Fase dan tugas
- Fase 0. Tugas aktif: A.0 (bootstrap), berikutnya P-001.

## Keputusan yang berlaku
- Merge PR dengan merge commit (`gh pr merge <n> --merge`), tanpa menghapus branch sesi, lalu
  `git fetch origin && git merge --ff-only origin/main`.

## Jebakan yang sudah ditemukan
- `gh` 2.23 tidak mengenal field `visibility` pada `gh repo view`; pakai `isPrivate`.

## Perintah yang sering dipakai
- `gh pr create --draft --base main --head arena/207dea8f-rust-stat ...`
- `gh run list --branch arena/207dea8f-rust-stat`
- `gh api repos/akunaiku2-ux/RUST-STAT/commits/<sha>/check-runs`
- `gh api repos/akunaiku2-ux/RUST-STAT/check-runs/<id>/annotations`
