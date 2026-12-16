<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# cosmostrix Contributor License Agreement (CLA)

Thank you for your interest in contributing to **cosmostrix**, maintained
by **Rezky Cahya Sahputra (rezky_nightky / oxyzenQ)** ("the Owner").

By submitting a pull request, patch, issue comment containing code, or any
other contribution (collectively, a "Contribution") to this repository, you
agree to the following terms:

## 1. Grant of Rights

You grant the Owner a **perpetual, worldwide, non-exclusive, royalty-free,
irrevocable** license to:

- Use, reproduce, modify, and distribute your Contribution.
- **Relicense your Contribution under any license**, including but not
  limited to AGPL-3.0-only, the cosmostrix Commercial License, or any
  future license the Owner chooses.

This grant is necessary because cosmostrix is dual-licensed
(AGPL-3.0-only + Commercial, see
[COMMERCIAL_LICENSE.md](COMMERCIAL_LICENSE.md)). Without it, the Owner
could not legally offer commercial licenses covering code that includes
your Contribution.

## 2. Ownership

You **retain full copyright** to your Contribution. This CLA does not
transfer ownership — it only grants the Owner the rights described in
Section 1.

## 3. Original Work

You confirm that:

- Your Contribution is your **original work**, or you have the legal
  right to submit it.
- Your Contribution does **not** violate any third-party copyright,
  patent, trademark, or trade secret.
- If your employer has rights over work you create, you have received
  permission to submit the Contribution, or your employer has waived
  such rights.

## 4. No Warranty

Your Contribution is provided **"as is"**, without warranty of any kind,
express or implied, including but not limited to the warranties of
merchantability or fitness for a particular purpose.

## 5. Notification

If you become aware of any fact or circumstance that would make these
representations inaccurate, you agree to notify the Owner promptly at
[oxyzenQ@proton.me](mailto:oxyzenQ@proton.me).

## 6. Acceptance

You accept these terms by either:

- Submitting a pull request whose commits carry a `Signed-off-by:` line
  (DCO-style, the same convention used by the Linux kernel —
  `git commit -s` adds it automatically from your git identity), **or**
- Commenting `I have read the CLA and I agree` on your pull request.

The sign-off certifies that the Contribution was authored by you (or
prepared under your direction) and that you have the right to submit
it under this CLA — the same standard the Linux kernel, Docker, and
Git itself run on.

A CI gate enforces this acceptance on every pull request
(`.github/workflows/cla-dco.yml`, night-master-hardening-1): a pull
request whose commits lack the `Signed-off-by:` line and which
carries no agreeing comment from its author is marked failing until
one of the two options is added. Bot-authored pull requests and the
owner's own pull requests are exempt (a bot cannot accept legal
terms; the licensor holds every right already), and the `cla-exempt`
label is the owner-granted exemption lane for the rare human pull
request that needs it.

Nothing here reduces the AGPL-3.0-only rights you hold under
[LICENSE](LICENSE) as a recipient of the project.

**Contact:** [oxyzenQ@proton.me](mailto:oxyzenQ@proton.me)
**Last Updated:** 2026-12-16

Copyright (c) 2025-2026 rezky_nightky (oxyzenQ). All rights reserved.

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
