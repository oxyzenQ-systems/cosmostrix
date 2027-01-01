<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# What the repository proves about the master's production

This seat records the conversion facts that are mechanically
verifiable from the repository's own bytes - and states, just as
clearly, what is not verifiable from here. The evidence system's
honesty depends on that line being exact.

## The verified lineage

Five distinct visual states exist in the master's history, each
pinned by its git blob identity (a blob SHA is computed from the raw
bytes alone, so matching SHAs are byte identity, not a naming
convention):

| State | Bytes | Blob SHA | Entered at |
|---|---|---|---|
| The raw pick | 1,793,227 | `d2ca8bada3d5ea61bf33f84d43b5ce99c90fefa8` | `47ca858` |
| The rounded refresh | 1,255,879 | `5ab3f11805a64981f7fb4899d44e9ae4e3b13835` | `68a9ed9` |
| The 2026-10-27 update | 1,577,518 | `3af8956b3c3366717e10db9d7b26cb80bc5c95f4` | `70f03b9` |
| The selected master | 1,288,029 | `5c6404b35e56dc1775b0227dd29dcccac324d003` | `5b2d97c` |
| The 2027-01-01 refresh | 827,583 | `6abde57e5ef4c5090383ac58deac2469d0a357c8` | this commit |

The first four states are archived verbatim under
`01-design-iterations/` and `00-original-master/`; the selected
master's row above is the archived
`cosmostrix-original-logo-2026-finalized.png` copy, and the refresh
replaces it in `02-selected-master/` and `assets/` byte-identically.

All five states are 1254x1254 PNGs, and all five carry the same
corner signature: a small transparent fraction concentrated at the
corners (about 0.243 percent of the canvas for the four later
states). The archived rounded state and the selected master's corner
geometry agree with the house rounding recipe below to within
antialiasing tolerance: a hard-edged 1254x1254 mask sweep fits the
master's alpha best at radius 66, differing on 48 of 1,572,516 alpha
pixels (0.003 percent) - the residue an antialiased render leaves
against a hard-edged probe, and consistent with the documented
radius-68 recipe. The 2027-01-01 refresh carries that geometry
exactly: its alpha channel is the selected master's own mask reused
verbatim (all 3,824 transparent pixels, 956 per corner, no
intermediate alpha values), so the corner geometry is pinned by the
superseded master's bytes rather than re-derived.

## What is not claimed

The superseded master's RGB content did not match any prior state in
the repository: it was not a rounding, re-composition, or re-render
of a tracked image. It was the owner's upgraded artwork that entered
at commit `5b2d97c`, produced in the owner's design environment from
inputs this repository does not hold. That upgrade's full production
chain lives in the owner's records; this directory pins the approved
result, not a reconstruction of it.

The 2027-01-01 refresh's production, by contrast, is verifiable from
this repository end to end: the owner produced, picked, and uploaded
the upgraded artwork (RGB bytes this repository received in that
upload and had not tracked before), and the conversion applied the
documented house recipe with the selected master's alpha mask reused
verbatim. No artwork byte was redrawn or re-rendered in between.

Byte-identity across ImageMagick or encoder versions is likewise
deliberately not claimed - encoder metadata can differ between
builds. The evidence system does not need it: the master's integrity
is carried by the three hash lanes in `manifests/`, which pin the
approved bytes themselves, not a re-rendering of them.

## The house recipe

The toolkit recipe the repository documents for the identity family
(`assets/tools.md`, the rounding command used across the asset
estate):

```sh
magick input.png \
  \( -size 1254x1254 xc:none -fill white \
     -draw 'roundrectangle 0,0 1253,1253 68,68' \) \
  -alpha off -compose CopyOpacity -composite \
  output.png
```

- Parameters: a 1254x1254 canvas, a white rounded rectangle spanning
  the full canvas with a 68-pixel corner radius, composed as the
  alpha mask (`CopyOpacity`) - the corners become transparent, every
  interior pixel keeps its original color.
- Role here: the recipe documents the corner treatment the identity
  family shares. It is not claimed as the full production chain of
  the superseded master (see above). For the 2027-01-01 refresh the
  recipe was executed on a host without ImageMagick through a
  pixel-equivalent of its semantics (`CopyOpacity` over the full
  canvas), and the mask itself was taken verbatim from the selected
  master's alpha channel instead of being re-drawn, so the refresh's
  corner geometry is the superseded master's own bytes.

The master is the owner-approved artwork, pinned byte-for-byte under
three hash lanes - one master, one identity, no reinterpretations.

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
