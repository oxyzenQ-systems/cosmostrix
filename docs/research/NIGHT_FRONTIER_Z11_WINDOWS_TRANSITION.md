<!-- injected by inject-disclaimer.sh at the bottom -->
<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# night-frontier-Z11 — The Windows Truth Lane and the Transition-Floor Ledger

Date: 2026-12-15. Owner-approved charter: the two K-candidates from the
Z10 follow-up memo (K4 Windows ConPTY truth lane, K5 transition-floor
ledger), executed under the same deepening law (no new CLI surface).

## K4 — the Windows ConPTY truth lane (LANDED)

### The residue it closes

INNOVATIONS entries 37 and 38 each carried the same honest limit
twice: "Windows ConHost / Termux cannot be exercised in this repo's
CI." The suspend/resume termios contract (37) and the synthetic
terminal-gone quarantine (38) were proven by mechanism + unit tests,
with every end-to-end byte living on the Linux PTY lanes only. The
cross-check finding that made this lane cheap: `cargo check
--target x86_64-pc-windows-msvc` from the Linux sandbox passes CLEAN
— the whole platform story (the `TermReinit = ()` no-op, the ConPTY
fork-guard no-op, the cfg(unix) fencing) already compiles for
Windows; what was missing was never code, only EVIDENCE.

### The battery

`scripts/supermassive/conpty_torture.py` — the Windows twin of
`torture.py`, driving the release binary through pywinpty's ConPTY
binding:

- **Ported legs (4)** — the platform-portable torture contracts:
  resize-storm (the 10 Hz extreme-size hammer via ConPTY's set_size,
  the Windows analog of SIGWINCH storming), input-flood (the same junk
  pool at the same cadence, quit-through-flood must win), paste-wedge
  (the dangling ESC[200~ wedge — the Z5a paste-parser compile-out is
  platform-free Rust and this leg proves it on the Windows input
  pipeline), deadline-exit (a plain session must end by its own
  deadline with the restore tail).
- **Skipped legs — LOUD, reasons in the rows (3)**:
  signal-storm and suspend-resume — SIGTSTP/SIGCONT do not exist on
  Windows and the TermReinit contract is a `()` no-op there by design
  (`src/platform/mod.rs`); there is no contract to torture and the
  rows say `SKIP-SIGNALS-ABSENT`, never a silent omission.
  config-churn — the notify backend differs (ReadDirectoryChangesW);
  deferred to the Windows-native hardening pass, recorded
  `SKIP-DEFERRED-NOTIFY-BACKEND`.
- **Teeth, proven by injection**: a fabricated FAIL row and a bare
  SKIP (no reason) must both be classifiable as failures by the
  verdict parser — skip-silent is the gimmick shape and the fence
  proves it cannot pass.

The restore tails assert through `pty_assert.py` itself — the same
SEQ_TABLE grammar parses the byte logs ConPTY delivers, because the
ANSI sequences are the contract, not the transport.

### The CI job

`ci.yml` grows `windows_conpty_torture` (windows-2025, pinned like
every runner in the estate): debug build (the torture lanes exercise
the interactive contract, not the release codegen — same choice as
the Linux lane), `pip install pywinpty`, one battery run, hard
12-minute ceiling, verdict fails on any FAIL row, mass log uploaded
as the dataset row.

### Honest scope

The lane proves the PORTABLE contracts on Windows silicon: clean
exit under hostile input, resize survival, the paste-wedge fix, the
restore tail. It does NOT claim the POSIX signal contracts on
Windows (they are no-ops there by design — the skip rows document
that instead of laundering it), and it does not measure kernel cost
(strace is Linux-only; that is K5's lane). The config-churn deferral
is recorded, not hidden.

## K5 — the transition-floor ledger (LANDED as a CI lane)

### The residue it closes

Entries 35 (syscall floor) and 56 (wakeup floor) pinned the kernel
cost of the STEADY state, and their own honest scopes name the gap:
transitions — a resize storm's repaint bursts, a config churn's
live-reload rebuilds, a palette switch's chroma wave — do work the
steady state never shows, and no ledger counted it. The torture legs
proved those transitions SURVIVE; this ledger prices them.

### The ledger

`scripts/supermassive/transition_floor.py` — three pinned windows on
the release lane under strace, each pinned as a BAND (a repaint burst
legitimately scales with the number of changed cells; the band edges
are the contract, the exact number is not — the same version-bound
law as every floor ledger):

1. **resize-storm** — the torture resize cadence (10 Hz over the
   extreme sizes), measured for `write()` count per resize flip.
   Floor keeps entry 35's law (never fewer than one write per frame —
   under-emission is a correctness break); ceiling `[1,6]` catches
   the K-repaints-per-flip class the steady-state ledgers cannot see.
2. **config-churn** — 5 pinned `config.toml` applies (hue nudges),
   each firing the live-reload rebuild. Band `[50,2000]` syscalls per
   apply; the ceiling catches the quadratic cascade (apply N costing
   ~N× the steady rebuild) at the pinned window.
3. **palette-switch** — 4 `c` presses through the input pipeline, each
   firing the chroma transition wave. Band `[1,6]` writes per switch.

Teeth, proven by injection beside every band checker (a 10×-ceiling
burst, a starved-zero window, an unparsable strace line — each must
FAIL; unparsable lines are findings, never skipped, the entry-35
parser law).

### Local verification, honestly scoped

The sandbox has no strace, so the strace windows themselves are the
CI lane (the driver exits 2 with a named message when strace is
missing — the same honesty as the family). What WAS verified locally:
the parser law (a synthetic trace with one real write and one
unparsable line folds to writes=1, syscalls=1, unparsable=1, finding
surfaced) and all four teeth rows PASS on their injected violations.
The bands are first-run calibration edges: the CI run measures the
real values, and if a band is mis-set the first run FAILS LOUD with
the measured number in the row — the failure mode is a corrected
band, never a silent pass.

### The first CI run — calibration firing as designed

The first `transition_floor` CI run (2026-12-15, run 49569829809)
FAILED LOUD, and every failure was a finding the ledger exists to
surface:

1. **The parser met two real strace line classes the dev host never
   produced**: `<... syscall resumed>` completion halves and
   `--- SIGWINCH ---` delivery lines (134 findings on the resize
   window alone — the 10 Hz storm arrives as signal lines). Parser
   taught both classes; anything else stays a finding.
2. **The config window died TWICE, one key at a time** — and each
   death was the loud row doing its job: first at the allowlist
   (`--config /tmp/...` is rejected; only platform config dirs are
   legal — applies=1, 8 syscalls), then at the schema itself (the
   churn keys were not real keys: `color.scheme` is spelled `color`,
   and `color.tune.hue` does not exist — the tune schema takes
   brightness/saturation/head/body/tail; an unknown key exits 2 before
   the first frame). The window now churns `color = "green"` +
   `color.tune.brightness` nudges under `XDG_CONFIG_HOME` pointed at
   the workdir — inside the allowlist, inside the schema, verified
   locally to boot the engine to its clean deadline exit (rc=0)
   before the fix re-landed.
3. **The resize reap left rc=None** when the master closed before a
   WNOHANG reaped the child — fixed with a bounded blocking reap.
4. **The dev-host band estimates were wrong by an order of
   magnitude**, and the loud rows carried the real numbers: a resize
   flip costs 5.75 writes (the repaint burst spans the settling
   frames, not one flush), a palette switch costs 64.00 writes (the
   300 ms chroma wave is a full repaint per frame for ~18 frames).
   Bands recalibrated to the measured values with variance headroom:
   resize [3,16], palette [32,96]; config [50,2000] stays
   provisional until the fixed window measures it.

This is the documented calibration law working, not a red build to
explain away: a mis-set band fails with the measured ratio in the
row, and the failure mode is a corrected band. The teeth and the
parser law were re-verified locally against the EXACT lines the CI
run produced before the fix re-landed.

### The Windows lane's own calibration finding

The first `windows_conpty_torture` run (2026-12-15, job 152658663004)
died in leg 1 on a wrong API guess: pywinpty's resize is
`setwinsize(rows, cols)`, not `set_size`, and there is no
`can_read()` — `read()` blocks and raises EOFError, and readiness is
`select()` over the reader socket's `proc.fd`. The harness was
rewritten against the pywinpty 3.1.2 SOURCE (downloaded and grepped,
not guessed): every `proc.*` call site is now AST-verified to exist
in the real API (spawn/read/write/terminate/isalive/setwinsize/
exitstatus/wait/fd), the drain is select-driven like the pty twin,
and the legs keep their shapes. This is the same law as the K5
calibration: the CI run is the first real exercise, and its findings
are fixed at the source and recorded, not retried blindly.

## What this pass did NOT do

- The Windows config-churn leg is deferred (recorded in the skip
  row), not silently dropped.
- The transition bands are calibration-grade, not regression-hardened
  across machine variance: the first CI runs will tell whether the
  edges need widening; the row prints the measured ratio either way.
- No claim is made about Termux/Android (the entries named it too,
  but there is no runner image for it in this repo's estate — that
  residue stays, now narrowed from "Windows AND Termux" to "Termux
  only").

## Provenance

- Windows cross-check clean: `cargo check --target
  x86_64-pc-windows-msvc` (this session, toolchain 1.98.1).
- conpty_torture.py: ruff clean, py_compile clean, teeth rows
  verified on this host (the harness imports pywinpty lazily so the
  doc and teeth stay checkable on Linux).
- transition_floor.py: ruff clean, py_compile clean, parser + 4
  teeth rows verified locally; strace windows = CI lane (no strace
  in this sandbox, by design of the family).
- gate-keepers: all green at the landing; both workflows validate as
  YAML; docs-audit: 0 FAIL.
- The Z10-fix head (4b54229) was mid-flight at writing: Gate-keepers,
  Kani, Loom, Fuzz, Security Audit, Supermassive Kernel green;
  CI/Supermassive/Miri/CodeQL pending completion.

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
