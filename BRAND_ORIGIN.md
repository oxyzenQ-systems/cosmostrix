<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# cosmostrix Brand Origin Record

This document is the signed-name origin record for the **cosmostrix**
brand: who created it, when it was first adopted, and where the
provenance evidence lives. It was written as part of the
night-masterclass-branding-1 provenance pass (2026-12-18), completing
the estate's origin-declaration law (the zyntralium sibling record)
for this repository.

## The record

- **Brand:** cosmostrix (lowercase in prose, per the
  [TRADEMARK.md](TRADEMARK.md) policy spelling)
- **Repository:** [oxyzenQ-systems/cosmostrix](https://github.com/oxyzenQ-systems/cosmostrix)
- **Creator and maintainer:** rezky_nightky (oxyzenQ)
  <130107241+oxyzenQ@users.noreply.github.com>
- **First documented adoption:** 2025-12-22 — the platform creation
  date of this repository under the cosmostrix name (queryable from
  the GitHub API as `created_at` on
  `repos/oxyzenQ-systems/cosmostrix`, no authentication required);
  the condensed in-tree release history starts at v2
  ([docs/archive/CHANGELOG_PRE_V13.md](docs/archive/CHANGELOG_PRE_V13.md))
  and reaches the current v100.x line without a name change
- **Former name:** none — cosmostrix is the project's first and only
  name; every release, artifact, and historical record carries it

## Origin statement

I declare that I created, selected, and adopted the name cosmostrix
as the identity of my software ecosystem. This document records
authorship provenance and the first documented adoption under my
control. It is a declaration of origin and use — it is not a
trademark registration, and it does not assert any registration that
has not been filed. The trademark treatment of the name and the Marks
is governed by [TRADEMARK.md](TRADEMARK.md).

## Where the evidence lives

- The **commit** carrying this file binds the declaration to a dated,
  reviewable tree state; the repository's DCO lane
  ([CLA.md](CLA.md)) requires the Signed-off-by trailer on it.
- The **logo and visual identity** carry their own provenance vault:
  [IP-EVIDENCE](IP-EVIDENCE/README.md) preserves the committed
  artwork states, the selection decisions, the human contributions,
  and the dated timeline, with three-lane digests (BLAKE3, SHA-512,
  SHAKE256) pinning every historical state.
- The **current assets** (the master logo and the maintainer GPG
  anchors) carry their own evidence set in
  [assets/signature-assets.md](assets/signature-assets.md), and the
  pinned maintainer fingerprint
  ([assets/gpg/pinned-maintainer-fpr.txt](assets/gpg/pinned-maintainer-fpr.txt))
  is the trust anchor the build's GPG verification reads.
- The **deterministic hash** of this file is committed beside it as
  `BRAND_ORIGIN.md.sha256sum`, and the OpenTimestamps receipt
  `BRAND_ORIGIN.md.ots` (when present) binds that hash into the
  Bitcoin blockchain — proving the declaration existed no later than
  the timestamp block, independent of this repository's operators.

A GPG-signed tag over the declaration remains an owner action by
design: this record is committed unsigned by the working session, and
the owner's signature is the act that binds it to the maintainer key.

<!-- COSMOSTRIX-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — the project ships 80+ .md files and
  perfect sync is a known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of truth.
  Always cross-check against the actual `.rs` files before relying on
  any specific number (test count, LOC, FPS, ms timeout), file path,
  function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
