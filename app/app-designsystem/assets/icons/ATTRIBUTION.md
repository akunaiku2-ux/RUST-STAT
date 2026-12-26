# Fluent System Icons attribution

Nalar vendors a single icon family: **Fluent System Icons**, Copyright (c) 2020 Microsoft Corporation,
under the MIT License. The complete licence and upstream notice are preserved in this directory as
`LICENSE.fluent-system-icons.txt` and `LICENSE.fluent-system-icons-NOTICE.txt`; the notices are also
reproduced in `app/app-designsystem/THIRD_PARTY_LICENSES.md`. The release-level root notice remains P-014.

- Source: <https://github.com/microsoft/fluentui-system-icons>
- Exact commit: `acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331`
- Committer date: `2026-12-14T12:07:22Z`
- Assets: 30 semantic icons, each in 16/20/24 px and regular/filled variants (180 SVGs)
- Modifications: none; every SVG is a byte-for-byte copy of its pinned upstream blob
- Provenance: `PROVENANCE.json` records every upstream path, Git blob SHA-1, SHA-256, and byte length

The initial subset provides workspace, document/data, run/history, search/filter, feedback,
navigation/panel, and view symbols. It is not a claim that all future commands are covered. Panel
Bottom and Diagram are not included because this pin lacks their complete six-variant sets.

Folder Open, Arrow Undo, and Arrow Redo carry upstream `directionType: "mirror"` metadata. This fact is
retained for deliberate RTL handling; no global mirroring rule is inferred for icons without metadata.

These assets are used through Nalar's typed `IconId` registry. No emoji or second icon family is part
of this asset set. Include this attribution and the licence in the application's About presentation
when the production shell is integrated; the framework-independent notice data is provided by the
design-system crate, while the realized About screen remains a separate shell verification item.
