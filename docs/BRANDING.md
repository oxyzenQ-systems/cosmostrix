# cosmostrix Brand Guidelines
<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

Visual identity and communication standards for the cosmostrix project. Ensures consistent branding across all touchpoints — GitHub repository, documentation, releases, community presence.

## 1. Brand Identity

**cosmostrix** is a high-performance cinematic Matrix rain renderer for the terminal, built in Rust. The brand sits at the intersection of **systems engineering** and **visual art**, reflecting:

- **Precision** — engineered performance, SIMD optimization, zero-compromise rendering
- **Atmosphere** — cinematic, immersive, cosmic visual experience
- **Craftsmanship** — mature open-source project with rigorous CI/CD and cross-platform support

## 2. Name Usage

The name is **always lowercase** — `cosmostrix` — in every context: prose, titles, headings, code, CLI output, comments, commit subjects, and file paths (the nginx/curl convention, NIGHT-dinner-2 owner mandate). No context capitalizes it, including the start of a sentence.

| Context | Format |
|---|---|
| Running text / prose / titles / headings | cosmostrix |
| Code / CLI | `cosmostrix` (lowercase) |
| With article | "the cosmostrix project", "cosmostrix renderer" |

The one uppercase family that survives is identifiers and display banners, never the name as a word: the `COSMOSTRIX_*` environment variables, the `<!-- COSMOSTRIX-DISCLAIMER -->` injection marker and its `COSMOSTRIX-*` siblings, the all-caps banner comment titles heading the `scripts/` gate files, and the all-caps display titles the binary prints (`COSMOSTRIX BENCHMARK`, `COSMOSTRIX PERFORMANCE REPORT`) plus the em-dash hero line in diagnostics output — shell, identifier, and display conventions, not brand spellings. night-T-1 (2026-11-11): the diagnostics report title rides the zelynic report-title canon instead — program-led lowercase, `cosmostrix diagnostics report · doctor` — and the CI lanes grep that literal.

Since NIGHT-dinner-2 the rule is machine-enforced: `scripts/gates/check-name-case.py` (gate-keepers section 18) scans every tracked file and every tracked path and fails the build on any casing outside these families — nothing is excluded from the scan, the archive included (the archived historical documents were reworded to the lowercase form in the same task; their content is otherwise untouched).

**Incorrect forms**: a capitalized first letter, or any internal capital, in any context (every letter of the name is lowercase, even at the start of a sentence — machine-enforced, see above); all-caps used as prose (the display-banner family above is the only uppercase survivor); shortened forms as abbreviations. In external articles, the first mention should include context: "cosmostrix is a high-performance cinematic Matrix rain renderer for the terminal."

### 2.1 The architecture and engine name — oQs-ZADC

The architecture and engine name is **oQs-ZADC** — **Zenlysium Adaptive
Dynamic Curiosity** — one name over every surface of the renderer
(night-cybermaster-1 unified the former three-engine Dragon branding
under it, for consistency with the owner's organization branding). The
surface word after the name says which part is meant: **the oQs-ZADC
architecture** (the renderer as a whole, the six subsystems of
[OQS_ZADC_ARCHITECTURE.md](OQS_ZADC_ARCHITECTURE.md)), **the oQs-ZADC
render engine** (diff-based rendering, `src/engine/cosmic_dragon_engine/`),
**the oQs-ZADC chroma engine** (the OKLab color core,
`src/engine/chroma_dragon_engine/`), **the oQs-ZADC ambient engine**
(ambient intelligence, `src/engine/crystal_dragon_engine/`), and **the
oQs-ZADC power engine** (central control and adaptive power,
`src/central_control_power_dragon/`); the three engines together are
"the oQs-ZADC engines" ([OQS_ZADC_ENGINES.md](OQS_ZADC_ENGINES.md)).

The brand spelling is exact in every context — prose, titles, headings,
comments, user-facing strings: `oQs-ZADC`, lowercase `o`, capital `Qs`,
one hyphen, capital `ZADC` — and the surface word after it is lowercase
in running prose ("the oQs-ZADC render engine writes only the cells that
changed"), exactly like the `-V` line carries it (`Engine: oQs-ZADC
(Zenlysium Adaptive Dynamic Curiosity)`).

| Context | Format |
|---|---|
| Running text / prose | the oQs-ZADC render engine / the oQs-ZADC chroma engine / the oQs-ZADC ambient engine / the oQs-ZADC power engine / the oQs-ZADC architecture |
| Sentence or heading start | The oQs-ZADC render engine... / oQs-ZADC's roar... |
| Identifiers | `OQS_ZADC_*` (doc filenames — `docs/OQS_ZADC_ARCHITECTURE.md`); the lowercase module paths, CLI flags, config keys, scene names and benchmark keys below are verbatim |

Never renamed, never re-cased — verbatim by nature:

- the lowercase identifiers that are functional contracts: the module
  paths (`cosmic_dragon_engine`, `chroma_dragon_engine`,
  `crystal_dragon_engine`, `central_control_power_dragon`,
  `cosmic_dragon_incubator`), the CLI flags (`--crystal-dragon`,
  `--crystal-dragon-secs`, `--power-dragon`), the config keys
  (`crystal_dragon`, `crystal_dragon_secs`, `power_dragon`), the
  scene and rain-style names (`cosmic_dragon`, `dragon_hunt`,
  `crystal-dragon`, `dragon`), and the benchmark JSON keys
  (`power_dragon`, `crystal_dragon`) — renaming any of them breaks a
  user's config, a scene name or a committed baseline, so they keep the
  spelling their users already type
- the GPG signing identities and every real-world key datum
- the dated record trees (docs/audits/, docs/research/, docs/archive/,
  and the CHANGELOG's released sections) quote the retired Dragon
  names as they were written at the time — history, never re-cased

The second law is machine-enforced beside the lowercase law:
`scripts/gates/check-name-case.py` (gate-keepers section 18) fails on
any space-separated Dragon engine name, in any casing, and on the bare
"dragon engine(s)" phrase outside the record trees above. A line break
between the two words is a space too: a whole-text pass catches the
wrapped form (night-cybermaster-1 found two residuals that way).

## 3. Logo

The official logo is at [`assets/cosmostrix-original-logo-2026.png`](../assets/cosmostrix-original-logo-2026.png). Usage rules:

- **Minimum size**: 64px width for print, 32px for digital.
- **Clear space**: padding equal to at least 25% of logo height on all sides.
- **Background**: designed for dark backgrounds; avoid busy or light-colored surfaces without a dark container.
- **Aspect ratio**: always preserve the original square aspect ratio — do not stretch or distort.

**Do**: use the official logo file without modification; place on dark/neutral backgrounds; maintain clear space. **Don't**: modify, recolor, add effects, stretch/rotate/skew, place on clashing backgrounds, use as a bullet point or inline icon, or create your own version.

## 4. Color Palette

The cosmostrix palette is derived from the project's cinematic, cosmic aesthetic — dark base with vibrant green phosphor accents, inspired by classic terminal displays and deep-space visuals.

### Primary + Accent

| Role | Color | Hex | RGB | Usage |
|---|---|---|---|---|
| Background | Void Black | `#0A0A0A` | 10,10,10 | Page backgrounds, containers |
| Surface | Deep Space | `#121212` | 18,18,18 | Cards, panels, code blocks |
| Surface elevated | Nebula Dark | `#1A1A1A` | 26,26,26 | Elevated elements, borders |
| Text primary | Phosphor White | `#E0E0E0` | 224,224,224 | Body text, headings |
| Text secondary | Dim Star | `#888888` | 136,136,136 | Captions, metadata, muted text |
| Accent primary | cosmostrix Green | `#40C000` | 64,192,0 | Links, highlights, active states |
| Accent bright | Phosphor Glow | `#80C040` | 128,192,64 | Logo glow, emphasis, hover states |
| Accent warm | Solar Flare | `#C0C040` | 192,192,64 | Warnings, secondary highlights |
| Accent bright white | Star Core | `#C0C080` | 192,192,128 | Bright text on dark backgrounds |

### Semantic

| Success | Warning | Error | Info |
|---|---|---|---|
| `#40C000` | `#C0C040` | `#C04040` | `#4080C0` |

The green accent palette should feel **terminal-phosphor**, not generic "startup green" — use muted, slightly desaturated greens rather than neon. Avoid multiple accent colors in the same element; default to dark backgrounds with green or white text.

## 5. Typography

- **Code/terminal**: `JetBrains Mono` (or `Iosevka` / `Monaspace Krypton`; fallback `Consolas`, `Monaco`, `monospace`). Avoid `Fira Code` (ligatures disrupt `0`/`1` rain) and system defaults lacking full Unicode coverage.
- **Documentation prose**: `Inter`, `SF Pro`, or system sans-serif. Headings bold; body regular. Inline code in monospace with subtle background (`#1A1A1A`).

| Element | Relative size | Weight |
|---|---|---|
| Page title | 2x base | Bold |
| Section heading | 1.5x base | Semibold |
| Subheading | 1.25x base | Medium |
| Body | 1x base | Regular |
| Caption / metadata | 0.85x base | Regular |
| Code inline | 0.9x base | Regular (monospace) |

## 6. Tone of Voice

Technically precise but not cold; confident but not arrogant. **Principles**: direct and technical (favor clarity over marketing fluff); confident, not boastful (let benchmarks speak); concise (short paragraphs, scannable formatting); professional with personality (a dry humor reference or space metaphor is welcome when it fits).

**Good**: "cosmostrix renders cinematic terminal visuals at practical terminal-bounded FPS (60–240 on modern terminals) using diff-based rendering with adaptive CPU throttling."

**Avoid**: "cosmostrix is the world's most revolutionary groundbreaking terminal experience that will completely transform how you think about terminals!"

### Banned hype vocabulary (machine-enforced)

Grandiose claims are banned in every tracked file - source comments
included. A "world-first" is an unfalsifiable marketing claim: no
reader can verify it, so it reads as bluster and invites the skeptic
reflex ("toy project" replies under the announcement) instead of the
technical respect the project earns with benchmarks. State the
property and the measurement; never the crown.

The banned tokens live in the fence below - one per line,
case-insensitive, substring-matched. `scripts/gates/check-hype-words.py`
reads this block at runtime (the list has exactly one home; the gate
never carries its own copy) and fails the push on any hit outside the
exempt set: the frozen records (`docs/archive/**`, `CHANGELOG.md`
released history) are never rewritten, and this document is exempt
whole-file because the law must be able to name what it bans.

`masterclass` and `curiosity` are owner-kept words and are NOT on the
list.

```text
# cosmostrix banned hype vocabulary - one token per line, no literals elsewhere
world-first
world's first
world's most
world's best
masterpiece
revolutionary
groundbreaking
game-changer
unparalleled
unrivaled
unprecedented
state-of-the-art
cutting-edge
best-in-class
blazing-fast
mind-blowing
jaw-dropping
```

**Commit messages** follow [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): description` — e.g. `feat(renderer): add parallax depth layer`, `fix(windows): correct ANSI escape on conhost`, `perf(core): reduce allocation in hot path`.

## 7. GitHub Presence

- **Topics**: `matrix`, `matrix-rain`, `terminal`, `renderer`, `ansi`, `rust`, `cli`, `ascii-art`, `cinematic`, `simd`, `terminal-emulator`.
- **Release notes**: highlights (1-3 items) + changes grouped by conventional-commit type (feat/fix/perf/chore) + assets with SHA-512 checksums.
- **Issues/PRs**: technical, specific titles; include environment details (OS, terminal, Rust version); attach logs or screenshots when relevant.

## 8. Third-party Usage

External projects, articles, or distributions referencing cosmostrix should: use the correct project name and spelling; link to the official repository (<https://github.com/oxyzenQ-systems/cosmostrix>); not use the logo for commercial purposes without permission (see [`TRADEMARK.md`](../TRADEMARK.md)); attribute the project when redistributing modified versions.

*For trademark and legal usage terms, see [`TRADEMARK.md`](../TRADEMARK.md).*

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
