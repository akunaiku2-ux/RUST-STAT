# Verified claims about methods

Status of claims in the master prompt that concern AGEN-2 (A.3.6 point 20). Status values:
`dikonfirmasi`, `dibantah`, `berubah`, `belum diperiksa`.

| Claim | Where | Status | Evidence | Date |
|---|---|---|---|---|
| Continuous DiD appeared in *AER* 116, pp. 4437-83, DOI 10.1257/aer.20240137 | B.8, B.9 | dikonfirmasi | Crossref: volume 116, pages 4437-4483, issued 2026-12-01 | 2026-12-23 |
| arXiv 2107.02637 was last revised on 31 December 2025 | B.9 | belum diperiksa | to be checked in C-241 | - |
| Hair et al. 2024, *EJM* 58, pp. 81-106, DOI 10.1108/EJM-08-2023-0645 | B.9 | dikonfirmasi | Crossref: volume 58, pages 81-106, issued 2024-05-28; the issue number was not queried | 2026-12-23 |
| PLSc-SEM tutorial by Cheah, Sarstedt, Hair and Ringle, March 2026 | B.9 | belum diperiksa | to be checked in C-130 | - |
| Names of works listed in B.8 (Royston, Horn, Arellano-Bond, Callaway-Sant'Anna, and others) | B.8 | dikonfirmasi for the 322 records in `methods-bibliography.md` | Crossref | 2026-12-23 |
| LP-DiD is available as a journal article | needed by `causal.did.lp_did` | dikonfirmasi | *J. Applied Econometrics* 40, 741-758, DOI 10.1002/jae.70000 | 2026-12-23 |
| `faer` and `nalgebra` are pure Rust with permissive licences | B.5 | dikonfirmasi, with a reservation for generated assembly in `private-gemm-x86` | `methods-foundation-numerics.md` | 2026-12-23 |
| `dashu` and `astro-float` are pure Rust, permissive candidates for T3 | D.8 | dikonfirmasi | crates.io records | 2026-12-23 |
| NIST StRD is available for T1 | D.8 | dikonfirmasi | 58 data sets on the index pages; `Longley.dat` opened | 2026-12-23 |
| `rayon` satisfies the dependency rules | B.5, A.14.3 | berubah | permissive and pure Rust, but `rayon-core` sets the Cargo `links` key and needs an allow-list entry | 2026-12-23 |
| Selected crates compile for both Windows MSVC targets | B.5 | belum diperiksa | requires CI (C-003) | - |
