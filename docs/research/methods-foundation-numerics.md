# Numerical foundations for the methods engine (task R-002)

- Date: 2026-12-23
- Scope: evidence behind ADR `METHODS-0001` and the foundation tasks C-003, C-008, C-009, C-011,
  C-012 and C-014. No code.
- Access: crates.io, docs.rs, Crossref, NIST and rust-lang.org through the research tool; crate
  sources cloned from GitHub into a scratch directory. The sandbox has no Rust toolchain, so nothing
  below was compiled or measured.

## Search log

| Question | Sources opened | Finding |
|---|---|---|
| Versions, licences and languages of candidate crates | crates.io API records for the crates in the table below | see "Candidate crates" |
| Build scripts and foreign code | shallow clones of `gemm-x64-v2`, `pulp`, `gemm`, `nano-gemm`, `faer-rs`, `statrs`, `dashu`, `rngs`, `rand`, `rayon`, `compiler-builtins`, `argmin`, `spindle` | see "Purity" |
| Known defects of `faer` | open issues of `sarah-quinones/faer-rs` (#265, #268, #273, #274, #283, #285) | wrong or non-finite results reported against 0.24.4 |
| Known defects of `statrs` | open issues of `statrs-dev/statrs` (#267, #435, #462, #485) | tail accuracy; missing non-central t |
| Security advisories | clone of `rustsec/advisory-db`, checked by crate name | none affects the selected versions; `crossbeam-epoch` (pulled in by `rayon-core`) must resolve to 0.9.20 or later (RUSTSEC-2026-0204) |
| Portability of `f64` functions | `doc.rust-lang.org/std/primitive.f64.html` | `exp`, `ln` and others have unspecified precision |
| Runtime SIMD dispatch in stable Rust | Rust 1.86.0 and 1.87.0 release notes | safe `#[target_feature]` functions are stable |
| Certified reference data | NIST StRD index pages and `Longley.dat` | see "Reference data" |
| Accuracy of published studentized range code | R manual page `Tukey` | see "Studentized range" |

## Candidate crates

Newest stable version on 2026-12-23. "Languages" is the line count crates.io computes for the
published package.

| Crate | Version | Released | Licence | Languages in package | Cargo `links` |
|---|---|---|---|---|---|
| `faer` | 0.24.4 | 2026-06-24 | MIT | Rust, 5 lines of HTML | none |
| `gemm` | 0.19.0 | 2025-11-14 | MIT | Rust | none |
| `private-gemm-x86` | 0.1.22 | 2026-10-05 | MIT | Rust | none |
| `pulp` | 0.22.3 | 2026-06-20 | MIT | Rust | none |
| `nalgebra` | 0.35.0 | 2026-05-24 | Apache-2.0 | Rust, 15 lines of Pest grammar | none |
| `statrs` | 0.19.1 | 2026-08-11 | MIT | Rust | none |
| `puruspe` | 0.4.4 | 2026-03-17 | MIT OR Apache-2.0 | Rust, 5 lines of HTML | none |
| `libm` | 0.2.16 | 2026-01-24 | MIT | Rust | none |
| `argmin` | 0.11.0 | 2025-09-28 | MIT OR Apache-2.0 | Rust | none |
| `rand_core` | 0.10.1 | 2026-04-13 | MIT OR Apache-2.0 | Rust | none |
| `rand_chacha` | 0.10.1 | 2026-12-20 | MIT OR Apache-2.0 | Rust | none |
| `ppv-lite86` | 0.2.21 | 2025-03-09 | MIT OR Apache-2.0 | Rust | none |
| `zerocopy` | 0.8.66 | 2026-11-25 | BSD-2-Clause OR Apache-2.0 OR MIT | Rust, shell scripts, CSS | none |
| `rayon` | 1.12.0 | 2026-04-14 | MIT OR Apache-2.0 | Rust | none |
| `rayon-core` | 1.13.0 | 2025-08-12 | MIT OR Apache-2.0 | Rust | **`rayon-core`** |
| `proptest` | 1.12.0 | 2026-10-10 | MIT OR Apache-2.0 | Rust, one shell script | none |
| `dashu-float` | 0.6.3 | 2026-12-06 | MIT OR Apache-2.0 | Rust | none |
| `astro-float` | 0.9.6 | 2026-08-07 | MIT | Rust (facade crate) | none |

The master prompt also names OxiBLAS. It was not evaluated, because the decision in `METHODS-0001`
does not need an external BLAS.

## Purity (A.14.3)

- `rayon-core` sets `links = "rayon-core"`. Its `build.rs` states that nothing is linked; the key only
  prevents two copies in one graph. A.14.3 forbids `links` unless an ADR allows it, while B.5 requires
  `rayon`. The purity checker (P-030, AGEN-1) needs an allow-list entry.
- `private-gemm-x86` has a `build.rs` that writes `asm.s` to `OUT_DIR` and includes it through
  `global_asm!`. No foreign compiler runs, but it is generated assembly from a dependency, which is
  hard to reconcile with the intent of A.14.3. `faer` enables this crate with its `std` feature.
- `pulp` and `nano-gemm-*` generate Rust source containing inline assembly in `build.rs`.
- `libm`, `rayon-core` and `dashu-int` have build scripts that only print `cargo:` directives.
- `rand_chacha`, `rand_core`, `statrs`, `argmin` and `spindle` have no build script.
- `zerocopy` and `proptest` ship shell scripts that are not part of compilation.

## Linear algebra

Open reports against `faer` 0.24.4. The descriptions were read; nothing was reproduced here (no
toolchain):

| Issue | Report |
|---|---|
| #273 | parallel `matmul` returns 337 wrong elements for one 5018 x 5018 `f64` input; `Par::Seq` is correct |
| #283 | default SVD of a 128 x 128 matrix of rank 64 reconstructs only to about 1e-5; the QR algorithm reaches 1e-15 |
| #285 | default SVD returns `Ok` with NaN singular vectors for some rank-deficient matrices |
| #274 | bits of the symmetric eigendecomposition depend on the thread count |
| #265 | least-squares solve through QR returns NaN for a finite 3 x 3 system |

These are the situations this engine must handle: rank deficiency, silent errors and
reproducibility across machines (B.5, A.9). The reports may be fixed upstream later; the decision
should be revisited if C-036 shows that our own kernels miss the performance gate.

Algorithms selected for C-003, with their primary references in `methods-bibliography.md`:

| Need | Algorithm | Why |
|---|---|---|
| Least squares | Householder QR with column pivoting (Golub 1965) | backward stable, reveals rank |
| Tall data (n much larger than p) | QR of fixed-size row blocks, combined along a fixed tree (Demmel et al. 2012) | bounded memory; result independent of the thread count |
| SVD | one-sided Jacobi on the triangular factor (Demmel and Veselić 1992; Drmač and Veselić 2008) | high relative accuracy for small singular values; simple to verify |
| Symmetric eigenproblem | tridiagonal reduction with implicit QL; Jacobi for small orders | covariance and correlation matrices |
| Real general eigenvalues | Hessenberg reduction with shifted QR | VAR stability, Johansen |
| Sums and dot products | pairwise accumulation; compensated where conditioning requires it (Higham 1993; Ogita et al. 2005) | NIST StRD targets |

## Reproducible arithmetic

- The `f64` documentation states for `exp`, `ln`, `log2`, `log10` and similar functions that the
  precision is non-deterministic and varies by platform and Rust version. Using them in results would
  break A.9 (same numbers on x64 and ARM64). The `libm` crate runs the same Rust source everywhere.
  Its architecture-specific paths for the targets we ship are `sqrt`, `fma` and `rint`, operations
  that IEEE 754 requires to be correctly rounded, so they should not cause differences.
- `f64::mul_add` is specified as a correctly rounded fused operation, so it is portable. Mixing fused
  and unfused paths is not.
- Rust 1.86 allows safe functions marked `#[target_feature]`; only the call from generic code needs
  `unsafe` after runtime detection. The AVX2 path therefore needs one small, reviewable `unsafe` call.

## Distributions

- `statrs` 0.19.1 covers the central distributions and has improved in 2026. Open reports remain in
  the regions used for small p-values and extreme quantiles: `Gamma::inverse_cdf` stops near 1e-9
  (#485), `inv_beta_reg` panics or does not return for very small arguments (#435), and the `F`
  distribution's `cdf + sf` reaches 1.98 for a small first degree of freedom (#462).
- It has no studentized range distribution and no non-central t, chi-squared or F (#267 is open for
  non-central t). Tukey HSD, Games-Howell and every power method need them.

### Studentized range

The R manual says `qtukey` is accurate to the fourth decimal place and that `ptukey` precision may be
"not much more than about 8 digits". Consequences:

- Values printed by R are usable as T2 references only at that precision. A tighter tolerance would
  test R's error, not ours.
- Our own accuracy claim must come from T3 (`stat-refimpl`, high-precision quadrature) and from exact
  identities, for example two means, where the range reduces to `sqrt(2) |t|`.

## Optimisation

`argmin` 0.11.0 is pure Rust and permissively licensed. The engine needs few algorithms, each with
cooperative cancellation, progress reporting, deterministic evaluation order and bilingual error
mapping, so a dependency saves little. Test problems: the 27 NIST StRD nonlinear data sets from both
published starting points, plus standard unconstrained test functions.

## Random numbers

- `rand_chacha` 0.10.1 provides `ChaCha20Rng` with `set_stream` and `set_word_pos`. One stream per
  replicate makes results independent of scheduling.
- The version is three days old. It is published through trusted publishing from
  `rust-random/rngs`, whose tests include published ChaCha test vectors.
- Conversions from bits to uniform, bounded integer and normal values are written in the engine, so a
  release of `rand` cannot change results for a given seed.

## Reference data

NIST StRD sets listed on the index pages on 2026-12-23. This is the T1 inventory.

| Area | Sets | Notes | First use |
|---|---|---|---|
| Univariate summary | 9 | PiDigits, Lottery, Lew, Mavro, Michelso, NumAcc1 to NumAcc4 | C-101 |
| One-way ANOVA | 11 | SiRstv, AtmWtAg, SmLs01 to SmLs09 (up to 13 constant leading digits) | C-105 |
| Linear regression | 11 | Norris, Pontius, NoInt1, NoInt2, Filip, Longley, Wampler1 to Wampler5 | C-003, C-011, C-113 |
| Nonlinear regression | 27 | 8 lower, 11 average, 8 higher difficulty | C-009 |

`Longley.dat` was opened to confirm the format: certified values on lines 31 to 51, data on lines 61
to 76. The generic layout must be parsed from the file header, not from fixed line numbers.

## Uncertain or open

- Compilation of the selected crates for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` is
  unproven. The first crate that uses them (C-003) must show it in CI.
- Whether our kernels meet the 100,000 x 30 and 1,000,000 x 50 targets (B.10) is unknown until C-036.
- The convergence behaviour of blocked one-sided Jacobi for orders above a few hundred needs a
  measurement in C-003.
- Filip and the 13-digit ANOVA sets may not reach 1e-10 in plain `f64` arithmetic. If so, the method
  task uses compensated or double-double accumulation. The tolerance is not relaxed.
