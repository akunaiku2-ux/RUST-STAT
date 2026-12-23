# PLATFORM-0002: Apache-2.0 licence

- Status: accepted
- Date: 2026-12-23 (task P-003)

## Context

The repository is public and had no licence. The master prompt (D.9) chooses Apache-2.0 unless
another licence already exists. Free code-signing programmes for open source (SignPath Foundation)
require an OSI-approved licence.

## Decision

Project code and documents are licensed under Apache-2.0 (`LICENSE`, text from the GitHub licence
API). Every crate inherits `license = "Apache-2.0"` from the workspace.

## Consequences

- Dependencies must be permissive and compatible; the allowed list is in `deny.toml`.
- Third-party assets (icons, fonts, data) are recorded with their licences before they enter the
  repository.
