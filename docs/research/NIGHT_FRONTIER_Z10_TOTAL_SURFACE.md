<!-- injected by inject-disclaimer.sh at the bottom -->
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-frontier-Z10 — Total-Surface Determinism, the Quantizer Census, and the Scoped Minimality Seat

Date: 2026-12-15. Head: 57faab3 (Z10 landing), preceded by e7442cc.
Owner-approved charter: the three K-candidates from the Z9 research
memo, executed under the deepening law (no new CLI surface, minor-bump
class only).

## K1 — the total-surface replay oracle (LANDED)

### The residue it closes

Entry 32's own honest scope named it: the replay digest covered the
core render path, and "message overlays, cinematic ghost events, and
click effects are not part of the replay surface." The proof flagship
pinned ~the core; the overlay/event surfaces were excluded by two
mechanisms: the headless loop never ARMED them, and one of them
(ghost spawn) still read the real clock at spawn time.

### The three real-clock kills

1. `GhostEventScheduler::evaluate_triggers`/`try_spawn_ghost` stamped
   `Instant::now()` into every spawned ghost's `spawn_time`. Aging
   already ran on `ctx.now` (the v30 Hinnant law), so the fix is the
   frame instant flowing into the spawn path — a ghost born on the
   virtual clock ages on the virtual clock. Test call sites gained a
   pinned instant (`tests_ghost_ai.rs`, `tests_pause_smooth_hunt8.rs`).
2. `draw_message` derived its reveal elapsed from
   `message_start_time` + `start.elapsed()` — a real-clock read inside
   the overlay path. It now derives from the frame instant the caller
   already holds (`now.saturating_duration_since(start)`).
3. The engrave/scorch sidecars carry their own wall-clock stamps
   (`last_update` for the particle dt, `birth` per particle) set at
   construction. `anchor_virtual_clock` now re-instantiates both on
   the origin — the same `X::new(origin)` pattern the ecosystem,
   drift, memory, and gust state machines already follow. This one
   was caught live: the first cross-run identity test diverged at
   frame 7 until the sidecar stamps were anchored.

### The arming law (and the frame-1 trap)

`compute_replay` now arms the total surface through the public API
surface only: `bench_mode` cleared (the Z-6 contract governs
benchmark METRICS; the oracle owes the full production stack),
`set_effects_enabled(true)`, `enable_events()`, `set_message(pinned
default text)`, and `set_mouse_click` at a pinned position.

The click inject is MID-SEQUENCE (frame 60), not pre-loop. Root
cause, measured: `reset_with_bounds` arms `semantic_invalidate`;
frame 1 consumes it and, for structured styles,
`reset_phosphor_state` resizes + CLEARS the wave field (the
scene-switch contract, exactly as if the scene changed). A pre-loop
inject is silently voided on monolith/vortex/structured styles. A
probe pinned it: post-arming `settled=false peak=2.0`, frame 1
`settled=true peak=0.0`. Injecting at a pinned mid-sequence frame
sits past the one-shot window on every style, and is the more honest
shape anyway — a click mid-session, not at construction.

### The coverage certificate (anti-gimmick)

The report carries `coverage: overlay= ghost= wave=` — per-surface
frame counts read from the SAME state the render just consumed
(draw_message's own gate, the scheduler's is_empty, the solver's
is_settled), through three read-only delegation bridges on Cloud.
Measured on the pinned 300-frame default sequence: overlay=300,
ghost=91, wave=134. Tests pin floors (>= 10 ghost/wave, overlay ==
frames) and the digest-vs-core-path separation (the armed digest
must DIFFER from the never-armed baseline — the "warm counter, cold
screen" shape cannot pass).

### Runtime leg

`scripts/supermassive/replay_coverage.py` + the `replay_coverage`
job: two release-shape `--bench-replay` invocations must agree on the
`replay-digest:` line, the coverage row must be alive, and two
injected counterexamples (dead-ghost, partial-overlay) must FAIL the
same checker. Local run: PASS on all rows, digest
`b3:a388f4232f1f84033b5d8c79edd4fa2f9e399dd04a64732bd45d74e6a217ccaf`.

### Ripple, measured

The D4 engine-oracle vector is UNCHANGED — `compute_engine_digest`
keeps the lean release-lane contract (16-frame monolith, effects
never armed); the division is deliberate and now documented: the D4
row certifies the release-lane core render; the replay oracle (entry
32) certifies the total surface. `sig` verified: D4 pass on the old
vector after the landing. The soak chain (entry 58's four-way anchor
equality) inherits the new digest through `compute_replay` and stays
green (the canary compares a process against itself, not against a
pinned constant). CI replay-oracle grep sites are line-scoped; the
new `coverage:` line does not disturb them.

## K3 — the quantizer optimality census (LANDED)

`src/engine/chroma_dragon_engine/palette/quantize/quantize_census.rs`
(test-only; mounted from `quantize.rs`). An EXHAUSTIVE sweep of all
16,777,216 sRGB u8 inputs against an INDEPENDENT f64 OKLab reference
(transcribed from the Ottosson spec inside the test module; zero code
shared with the shipped f32 path — a bug cannot exist in both and
cancel). Two censi: the 256-palette search, and classic-16 with the
anti-collapse floor priced.

### The law that survived first contact

The first run FAILED — and the failure corrected the law's shape:
the original law-2 bound the GAP between the two candidate palette
slots. Input (2,250,61): slots 46/47 are 0.041 apart in the coarse
green cube rungs — that is the PALETTE's own resolution hole, present
for every argmin over it, not a quantizer defect. The corrected law
binds the FLIP COST — `shipped_d - best_d`, how much perceptually
worse the shipped choice is than the true nearest — under one JND
(0.02 squared, the entry-40 budget). Law 1 (never-worse beyond f32
rounding, 1e-5) was already right.

### The verdicts (release mode, 16.3s)

- 256 palette: 62 f32/f64 flips total across the whole cube, EVERY
  flip sub-JND in cost; zero violations of either law.
- classic-16: 250,913 anti-collapse floor interventions (the floor
  fires on ~1.5% of the cube — the dim near-black region where Black
  is OKLab-near but canvas-invisible), every one priced within one
  JND of the best LIT candidate; zero non-floor visible flips.

The floor's worst case measured 0.341 over the nearest
slot-including-Black (input (13,42,39)) — that number is the floor
DOING ITS JOB (readability over exactness); the census prices the
trade against the best lit slot instead of exempting the floor from
measurement. That is the honest form: designed deviations are
counted, priced, and pinned, never laundered.

Debug suite: golden-subset laws (faces + grayscale + stride, > 1000
inputs) + reference anchor vectors (white/black/mid-gray/red-chroma)
run on every `cargo test`. Release lane: the `quantizer_census`
supermassive job.

## K2 — the emission-minimality theorem (SCOPED, not landed)

Honest status: the Kani for-all seat over `encode_diff_emission` did
not land in this pass — it needs its own focused session (harness
tuning against the solver's Vec/String inputs under `kani`'s
no-std-library-container limits, and the Z12 decomposition discipline
to stay inside the OOM wall the zelynic census measured at 3x8@68).
What IS ready, so the next session starts at the seat and not at the
whiteboard:

- Seam: pure by construction (`emit_diff.rs::encode_diff_emission` —
  no I/O, no clock; INV-22's certificate already drives it in-process
  against the law-reference walker).
- Domain: 3x3 grid, 2-glyph alphabet, 2 fg colors, both bold states —
  the Z12-sized lemma domain. The theorem: for ALL (frame, last_cells)
  pairs in the domain, the solver's emitted byte total equals the law
  reference's minimum within the named law set (no-overpaint,
  row-boundary resync, bridge grammar).
- Harness plan: one `#[kani::proof]` per lemma (payload identity,
  bridge law, row-resync law), 15-minute cap per micro-job in
  `kani.yml`, the calibration-tooth pattern (entry 60) beside them.
- Stop condition (the honest kill): if the smallest legal domain
  OOMs, the seat records the wall and the property lane's 3000-case
  proptest (entry 59) remains the standing for-all tier; the finding
  itself is the deliverable.

## Provenance of every number in this record

3137-test debug suite green at the landing commit; cross-process
replay identical (two binary runs, one diff); coverage counters
measured on the pinned sequence; census numbers are the release-run
`eprintln` output quoted verbatim; the frame-1 wave void and the
engrave/scorch divergence were probe-caught inside this session. The
K2 section is design, not measurement — nothing in it is claimed as
verified.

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
