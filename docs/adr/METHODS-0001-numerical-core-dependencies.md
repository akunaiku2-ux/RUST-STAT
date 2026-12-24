# METHODS-0001: Numerical core and its dependencies

- Status: accepted
- Date: 2026-12-23 (task C-001M)
- Evidence: `docs/research/methods-foundation-numerics.md`

## Context

The engine must give the same numbers for the same seed on x64 and ARM64 (A.9), detect rank
deficiency instead of failing silently (B.5), use only permissive pure Rust dependencies (A.14.3,
A.9), and support distributions that general crates lack. Development happens without a local
compiler, so every dependency with a large or changing API costs CI rounds.

## Decision

1. **Linear algebra is written in `stat-linalg`.** No external matrix library. Algorithms: Householder
   QR with column pivoting, blocked QR over fixed row blocks for tall data, Cholesky, one-sided Jacobi
   SVD, symmetric eigensolver, and Hessenberg QR for general real eigenvalues.
2. **Results do not depend on the thread count or the SIMD path.** Work is split into blocks of fixed
   size and combined in a fixed order. Reductions use a fixed number of lanes in the scalar and in the
   AVX2 path, without fused multiply-add in only one of them. NEON is part of the ARM64 baseline. The
   scalar path is the reference and CI compares the paths bit for bit.
3. **Elementary functions come from `libm` 0.2**, not from `f64::exp`, `f64::ln` and similar methods,
   whose precision varies by platform. A per-crate `clippy.toml` with `disallowed-methods` enforces it.
   `sqrt`, `mul_add` and rounding methods are exact by specification and stay allowed.
4. **Distributions and special functions are written in `stat-math`**, including the studentized range
   and the non-central t, chi-squared and F distributions. `statrs` is not used.
5. **Optimisers, root finding and quadrature are written in `stat-math`.** `argmin` is not used.
6. **Random numbers come from `rand_chacha` 0.10 and `rand_core` 0.10.** Each replicate uses its own
   ChaCha stream derived from `request.seed`. Conversion to uniform, integer and normal values is our
   own code, so an upgrade of `rand` cannot change results. The `rand` crate is not a dependency.
7. **Threads come from `rayon` 1.12.** `rayon-core` sets the Cargo `links` key without linking
   anything; the allow-list entry is requested in Issue #12.
8. **Property tests use `proptest` 1.12** as a dev-dependency with `default-features = false` and the
   `std` feature, which leaves out process forking.
9. **`stat-refimpl` uses `dashu-float` 0.6** for high precision (T3). It has open correctness reports
   (#196 to #198 upstream), so each reference value is computed at two precisions and must agree
   before it is stored. The crate is never a dependency of the engine.

`unsafe` is limited to the runtime-detected AVX2 call in `stat-linalg`, with a `// SAFETY:` comment and
an item-level `#[allow(unsafe_code)]`.

## Alternatives

| Alternative | Reason for rejection |
|---|---|
| `faer` 0.24.4 | open reports of silently wrong parallel products (#273), inaccurate or NaN singular vectors for rank-deficient input (#283, #285) and results that depend on the thread count (#274); generated assembly in `private-gemm-x86` |
| `nalgebra` 0.35.0 | no report disqualifies it, but it does not give decision 2: block and reduction order are its own |
| `ndarray` | an array type, not a decomposition library; not evaluated further |
| OxiBLAS | not evaluated, since no external BLAS is needed |
| `statrs` 0.19.1 | open tail defects (#435, #462, #485); lacks the distributions Tukey and power analysis need |
| `astro-float` 0.9.6 | suitable; kept as the fallback if `dashu-float` proves unreliable |

## Consequences

- More code to write and test ourselves. Every decomposition ships with residual tests, property tests
  and NIST StRD cases (C-003, C-011).
- Performance is not proven. If C-036 shows that the 1,000,000 x 50 target is missed, the kernels are
  optimised first; `faer` restricted to `Par::Seq` is reconsidered only with a new ADR.
- Compilation for both Windows MSVC targets is not proven yet. C-003 must show it in CI. If a selected
  crate fails, this ADR is amended.
- `Cargo.toml` version requirements must match those already on `main` (protocol P.7 point 5).

## Crate layout

| Crate | Content | Depends on |
|---|---|---|
| `stat-math` | special functions, distributions, root finding, quadrature, summation | `libm` |
| `stat-linalg` | matrices, decompositions, least squares | `stat-math`, `rayon` |
| `stat-optim` | minimisation, nonlinear least squares, numerical derivatives | `stat-linalg` |
| `stat-resample` | streams, bootstrap, permutation, jackknife | `stat-math`, `libm`, `rand_chacha`, `rayon` |
| `stat-model` | design matrices, linear model, robust covariance, wild cluster bootstrap | `stat-math`, `stat-linalg`, `stat-resample` |
| `stat-ts` | lag operators, ACF and PACF, state space | `stat-math`, `stat-linalg` |
| `stat-report` | builders for result blocks, generator of the method pages | `stat-contract` |
| `stat-methods-*` | method families registered through `stat-methods` | the crates above and the AGEN-1 contract crates |

Amendment 2026-12-23 (C-009): optimisation was first planned in `stat-math`. Newton and
Levenberg-Marquardt need `stat-linalg`, which itself depends on `stat-math`, so they form the crate
`stat-optim`.

Amendment 2026-12-23 (C-012): the wild cluster bootstrap needs both the linear model and random streams.
It lives in `stat-model`, which now depends on `stat-resample`. The traits of `rand_core` are used through
the re-export of `rand_chacha`, so `rand_core` is not a direct dependency.

Amendment 2026-12-24 (C-015): the result builders form the crate `stat-report`, because every
`stat-methods-*` crate needs them and `stat-methods` depends on those crates.
