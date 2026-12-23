# GitHub platform capabilities (P-001, R-001)

Date: 2026-12-22. Confidence is stated per finding. Probe evidence comes from workflow run
[50981036651](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/50981036651)
(`probe.yml`, dispatched on the session branch; values read through the check-run annotations API).

## Queries

- "GitHub-hosted standard runners public repositories windows-11-arm windows-2025 ubuntu-latest
  specifications 2026"
- "GitHub Actions annotations limit per step per job workflow command notice error message length"
- "GitHub Actions GITHUB_TOKEN permissions key workflow file override default read-only"
- "GitHub secret scanning public repositories free push protection enabled by default"
- "GitHub Actions cache 10 GB limit per repository eviction 2026"

## Sources opened

- <https://docs.github.com/en/actions/reference/runners/github-hosted-runners>
- <https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job>
- <https://docs.github.com/en/actions/reference/limits>
- <https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching>
- <https://docs.github.com/en/actions/how-tos/security-for-github-actions/security-guides/use-github_token-in-workflows>
- <https://docs.github.com/en/code-security/concepts/secret-security/push-protection>
- <https://docs.github.com/en/code-security/how-tos/secure-your-secrets/detect-secret-leaks/enabling-secret-scanning-for-your-repository>
- <https://github.com/actions/toolkit/blob/main/docs/problem-matchers.md>
- <https://github.com/actions/runner-images>
- <https://github.blog/changelog/2026-08-20-windows-11-arm64-vs2026-image-generally-available/>

## Findings

| Finding | Evidence | Confidence |
|---|---|---|
| Standard runners are free and unlimited for public repositories. | GitHub docs | high |
| Public-repo specs: Linux x64, Windows x64 and Windows arm64 each 4 vCPU, 16 GB RAM, 14 GB SSD. | docs; probe `nproc` = 4 on all three | high |
| `ubuntu-latest` is Ubuntu 26.04 (image `ubuntu26` 20261214.36.1). | probe | high |
| `windows-latest` is Windows Server 2025 with Visual Studio 2026 (`win25-vs2026` 20261213.340.1), MSVC toolset 18.13. | probe | high |
| `windows-11-arm` is Windows 11 arm64 with Visual Studio 2026 (`win11-vs2026-arm64` 20261213.244.1), host `aarch64-pc-windows-msvc`. | probe | high |
| All three images ship rustc/cargo 1.100.1, rustup 1.29.3, gh 2.107.0. Latest stable Rust is 1.100.1 (2026-11-27). | probe; `gh api repos/rust-lang/rust/releases` | high |
| Annotations: at most 10 errors, 10 warnings, 10 notices per step, 50 per job; messages are cut at 4096 characters. | toolkit docs, runner behaviour reports | medium |
| A workflow may raise `GITHUB_TOKEN` permissions with `permissions:` even when the repository default is read-only (new personal repositories default to read-only). | GitHub docs and changelog | high |
| `workflow_dispatch` works with this agent token (the probe run was dispatched from the agent). | run 50981036651, actor `akunaiku2-ux` | high |
| Cache: 10 GB per repository, entries unused for 7 days are removed. Artifacts: retention is configurable per upload. Jobs stop at 6 hours; Free plan runs 20 jobs concurrently. | docs | high |
| Secret scanning runs automatically on public repositories; push protection for users is on by default. Repository-level push protection needs an administrator. | docs | high |

## Not reachable from the agent sandbox

Run logs, job summaries and artifacts are served from blob storage that the sandbox cannot reach.
CI feedback therefore has to be readable through `api.github.com`: check-run annotations, pull
request comments and check runs. This drives the CI digest design (ADR PLATFORM-0001, P-035).

## Open questions

- Whether pushes made with this token trigger `push` and `pull_request` workflows (verified by
  the first CI pull request, P-002).
- Whether third-party actions are allowed by the repository's Actions policy (the settings API
  returns 403; verified by the first run that uses one).

## R-001 (2026-12-23): releases, tokens, attestation, limits

### Queries

- "GitHub immutable releases can't modify assets after publish rolling nightly tag 2026"
- "GitHub changelog 2026 workflow runs triggered by GITHUB_TOKEN pull_request approval required
  github-actions bot push"
- "GitHub immutable releases enable setting disabled by default repository \"Enable release
  immutability\""

### Sources opened

- <https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases>
- <https://docs.github.com/en/actions/concepts/security/github_token>
- <https://github.blog/changelog/2026-06-11-bot-created-pull-requests-can-run-workflows-if-approved/>
- `github/docs` through the API: `about-releases.md` with `data/variables/{releases,large_files}.yml`,
  `prevent-release-changes.md`, `events-that-trigger-workflows.md`, `actions/reference/limits.md`,
  `artifact-attestations.md`, `download-workflow-artifacts.md`, `actions-runner-pricing.md`,
  `managing-auto-merge-for-pull-requests-in-your-repository.md`,
  `data/reusables/gated-features/repo-rules.md`
- `actions/runner-images`: `README.md` and the four Windows image readmes
- Latest releases of `actions/checkout`, `upload-artifact`, `download-artifact`, `cache`,
  `Swatinem/rust-cache`, `actions/attest`
- This repository's settings, rulesets and release-immutability endpoints

### Findings

| Finding | Evidence | Confidence |
|---|---|---|
| `windows-latest`, `windows-2025` and `windows-2025-vs2026` are one image: Windows Server 2025 (build 26100) with Visual Studio 2026. `windows-11-arm` and `windows-11-vs2026-arm` are Windows 11 Enterprise (build 26200) with Visual Studio 2026. Windows SDK 10.1.26100 is preinstalled. | runner-images readmes | high |
| Standard runners have no GPU; GPUs exist only on larger (paid) runners. | larger-runners docs | high |
| Free plan: 20 concurrent jobs (5 macOS); job 6 h; run 35 days; matrix 256 jobs. | limits page | high |
| Private repositories pay per-minute rates per SKU (Windows 2-core $0.010, Linux 2-core $0.006) beyond the included quota. Public repositories pay nothing for standard runners. | pricing page | high |
| Events caused by `GITHUB_TOKEN` start no workflow runs, except `workflow_dispatch` and `repository_dispatch`; runs for bot pull requests wait for approval. | docs, changelog; PLATFORM-0001 | high |
| A release holds at most 1,000 assets of under 2 GiB each; no total size or bandwidth limit. | about-releases | high |
| Release assets of a public repository download without login (anonymous GET redirects to the signed storage URL). Workflow artifacts need a signed-in user with read access; default retention 90 days. | anonymous `curl` on a `cli/cli` asset; docs | high |
| Immutable releases are opt-in. When on, assets and tag are locked and the tag name can never be reused, so a rolling `nightly` release cannot work. Whether it is on for this repository cannot be read (HTTP 403); it is off unless the owner enabled it. | immutable-releases docs; API 403 | high (docs), unverified (this repository) |
| Scheduled workflows run only on the default branch and are disabled after 60 days without repository activity (public repositories). | events docs | high |
| Auto-merge needs the repository setting and unmet branch requirements. Rulesets are free for public repositories; creating one needs Administration rights, which the agent token lacks. | docs; API 403 (P-001) | high |
| Artifact attestations give SLSA v1.0 Build Level 2 (Level 3 with reusable workflows) and are verified with `gh attestation verify`. `actions/attest` is the action; `attest-build-provenance` only wraps it. It needs `id-token`, `attestations` and `artifact-metadata: write`. | docs; action READMEs | high |
| Latest releases: checkout v7.0.1, upload-artifact v7.0.2, download-artifact v8.0.2, cache v6.1.0, rust-cache v2.9.3, attest v4.2.2. | releases API | high |

### Decisions

- P-041 publishes a rolling `nightly` pre-release and needs release immutability to stay off
  (`docs/OWNER_SETUP.md`). If the owner turns it on, nightly tags must become unique.
- Release jobs attest artifacts with `actions/attest` (P-037).

### Open questions

- Whether `gh attestation verify` works on the owner's machine for the first release (P-041).
