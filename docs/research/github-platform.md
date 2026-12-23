# GitHub platform capabilities (P-001)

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
