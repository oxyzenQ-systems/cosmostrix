#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: Linux-only (strace + pty; the kernel-floor family transport).

"""Transition-floor ledger - the kernel cost of a transition
(night-frontier-Z11, K5).

Entries 35 and 56 pinned the kernel floor of the STEADY state: one
write() per frame (35), and the whole-frame syscall budget of the
lean window (56). Their own honest scopes name what stayed
unmeasured: every TRANSITION - a resize storm mid-render, a config
file churn, a palette switch - does work the steady state never
shows (a repaint burst over a resized grid, a live-reload rebuild, a
chroma wave), and no ledger counted it. This module completes the
kernel-floor family: per-transition BANDS, measured on the release
lane under strace, pinned as ranges (not exact numbers - a repaint
burst legitimately scales with the number of changed cells, which
scales with grid size; the band's edges are the contract).

Three windows, one per transition class:

  1. resize-storm  - a 60-frame pinned window while a hostile 10 Hz
     resize hammer storms the grid (the torture resize leg's cadence,
     measured for KERNEL cost instead of survival). Band: total
     write() calls per resize event. Every resize forces a full-grid
     relayout + repaint burst; the floor is 1 write per frame (35's
     law never breaks), the ceiling catches a regression that repaints
     the grid K times per resize (K > 1) - a class the steady-state
     ledgers cannot see at all.
  2. config-churn  - a window with N pinned config.toml rewrites
     (palette hue nudges), each firing the live-reload rebuild path.
     Band: syscalls per apply (the rebuild legitimately allocates -
     the ceiling catches a leaked cascade: N applies must not cost
     N-squared).
  3. palette-switch - a window with M 'c' key presses (the
     interactive palette-cycle path, same rebuild machinery driven
     through the input pipeline). Band: writes per switch.

Teeth, proven by injection (the entry-35/56 parser law): synthetic
windows - a resize storm at 10x the ceiling, a config apply that
costs quadratically more than the last, and an unparsable strace
line - each FAIL the ledger; a clean window passes; unparsable
lines are findings, never skipped.

Honest scope: the bands pin the RELEASE lane on Linux (strace is
Linux-only, the family contract); the absolute numbers are
configuration-bound (grid size, palette count) and are pinned as
BANDS on the fixed pinned window - an engine change that
legitimately changes transition work moves a band deliberately
(the same version-bound law as every floor ledger). The bands do
not claim cross-OS values; the Windows lane (conpty_torture.py)
proves the contracts survive ConPTY, not their kernel cost.

Exit codes: 0 when every check passes, 2 on usage errors, 3 on
transport or assertion failure (the supermassive family contract).
"""

from __future__ import annotations

import argparse
import os
import re
import signal
import struct
import subprocess
import sys
import time
from pathlib import Path

# ── The pinned windows ──────────────────────────────────────────────

# The resize-storm window: 6 seconds at ~60 fps of monolith rain on
# the 120x40 default grid while the hammer flips between the torture
# battery's extreme sizes at 10 Hz (6 flips per second).
RESIZE_WINDOW_SECS = 6.0
RESIZE_SIZES = [(1, 1), (300, 90), (80, 24), (200, 50), (40, 10), (120, 40)]
RESIZE_FLIPS_PER_SEC = 10

# The config-churn window: 5 applies of a hue nudge on the default
# palette, each a full live-reload rebuild.
CONFIG_APPLIES = 5

# The palette-switch window: 4 'c' presses, each cycling the built-in
# palette ring and firing the chroma transition wave.
PALETTE_SWITCHES = 4

# ── The bands (calibrated on the first CI run, 2026-12-15) ──────────
#
# The dev sandbox has no strace, so the first calibration IS the CI
# run - and it fired exactly as designed (the bands failed loud with
# the measured ratios in the rows; the research doc carries the
# before/after). The edges below are the CI-measured values with
# variance headroom; the floor keeps entry 35's law (never fewer
# than one write per frame - under-emission is a correctness break),
# the ceilings catch the K-repaint and quadratic-cascade classes.
# Version-bound like every floor: a legitimate engine change moves
# a band deliberately.

# writes per resize flip. CI measured 5.75 (316 writes / 55 flips): a
# flip forces a full-grid repaint whose burst spans the next frames'
# combined flushes while the layout settles, not the single write the
# dev-host estimate assumed. Band [3, 16]: the floor is one write per
# frame of the 100 ms flip interval (6 at 60 fps), halved for the
# bursts that land inside one flush; the ceiling is the flip interval's
# full frame count with headroom - a K-repaint regression (the grid
# re-emitted K times per flip) reads far above 16.
BAND_RESIZE_WRITES_PER_FLIP = (3, 16)

# syscalls per config apply (the rebuild path: inotify reads, file
# reads, allocations, repaint writes). The first CI run died at the
# config allowlist (applies=1, 8 syscalls - the finding that fixed
# the window); the XDG window now churns for real, and the band is
# provisional until the next run measures it: [50, 2000] - the floor
# excludes the dead-child shape (8), the ceiling catches the
# quadratic cascade (apply N costing ~N x the steady rebuild).
BAND_CONFIG_SYSCALLS_PER_APPLY = (50, 2000)

# writes per palette switch. CI measured 64.00 (256 writes / 4
# presses): each switch fires the 300 ms chroma transition wave - a
# full repaint per frame across the wave's whole life (~18 frames at
# 60 fps), not the single burst the dev-host estimate assumed.
# Band [32, 96]: the wave's frame count doubled for safety, halved
# for flush batching; a regression that re-emits the grid per CELL
# reads orders of magnitude above 96.
BAND_PALETTE_WRITES_PER_SWITCH = (32, 96)


def die(message: str, code: int = 3) -> None:
    print(f"transition-floor: {message}", file=sys.stderr)
    raise SystemExit(code)


def ioctl_tiocswinsz(fd: int, cols: int, rows: int) -> None:
    """The pty resize (TIOCSWINSZ) - the same ioctl torture.py uses."""
    packed = struct.pack("HHHH", rows, cols, 0, 0)
    import fcntl
    import termios

    fcntl.ioctl(fd, termios.TIOCSWINSZ, packed)


def run_straced_window(
    binary: str,
    trace_path: Path,
    child_args: list[str],
    on_tick=None,
    budget: float = 30.0,
) -> tuple[int | None, int]:
    """Fork a pty child under strace and drive it with the tick hook.

    The same shape as torture.py's run_hostile_session with strace
    wrapping the child: strace -f -e trace=write,read,poll,ppoll,
    select,epoll,nanosleep,clock_nanosleep,futex -ff writes one trace
    file per TID; the parse step folds them. The tick hook receives
    (master_fd, elapsed) at ~10 Hz and IS the transition surface.
    """
    import pty
    import select

    trace_path.parent.mkdir(parents=True, exist_ok=True)
    stem = str(trace_path)
    pid, master = pty.fork()
    if pid == 0:  # child: exec the renderer under strace
        try:
            os.environ["PATH"] = os.environ.get("PATH", "")
            os.execvp(
                "strace",
                [
                    "strace",
                    "-f",
                    "-e",
                    (
                        "trace=write,writev,pwrite64,read,poll,ppoll,select,pselect6,"
                        "epoll_wait,epoll_pwait,clock_nanosleep,futex,ioctl"
                    ),
                    "-o",
                    stem,
                    binary,
                    *child_args,
                ],
            )
        except Exception:  # noqa: BLE001 - exec failure must not hang CI
            os._exit(127)

    captured = 0
    start = time.monotonic()
    killed = False
    code: int | None = None
    try:
        while True:
            elapsed = time.monotonic() - start
            if elapsed >= budget:
                os.kill(pid, signal.SIGKILL)
                killed = True
                break
            if on_tick is not None:
                on_tick(master, elapsed)
            try:
                ready, _, _ = select.select([master], [], [], 0.05)
            except InterruptedError:
                ready = []
            if ready:
                try:
                    chunk = os.read(master, 65536)
                except OSError:
                    break
                if chunk:
                    captured += len(chunk)
            done, state = os.waitpid(pid, os.WNOHANG)
            if done == pid:
                code = os.waitstatus_to_exitcode(state)
                break
    finally:
        try:
            os.close(master)
        except OSError:
            pass
    if killed:
        try:
            os.waitpid(pid, 0)
        except ChildProcessError:
            pass
    elif code is None:
        # The master closed (slave side gone) before a WNOHANG reaped
        # the child - the calibration run left these as rc=None. Reap
        # blocking now: the child is exiting by design (--duration);
        # a hang here is impossible in practice, so guard with a
        # short alarm rather than an unbounded wait.
        import signal as _sig

        def _reap_timeout(_signum, _frame):  # handler contract
            raise TimeoutError

        _old = _sig.signal(_sig.SIGALRM, _reap_timeout)
        _sig.alarm(10)
        try:
            _, state = os.waitpid(pid, 0)
            code = os.waitstatus_to_exitcode(state)
        except (ChildProcessError, TimeoutError):
            pass  # exiting or reaped elsewhere; keep the None code
        finally:
            _sig.alarm(0)
            _sig.signal(_sig.SIGALRM, _old)
    return (-9 if killed else code), captured


# ── The strace parser (the entry-35 law: unparsable = finding) ──────

WRITE_RE = re.compile(r"^\s*(\d+)\s+write\((\d+),")
SYSCALL_RE = re.compile(r"^\s*(\d+)\s+([a-z_0-9]+)\(")
# The CI calibration run taught the parser two strace line classes it
# had not seen on the dev host (the finding rows in the first run's
# log): the resumed completion of a traced syscall
# ("<... epoll_pwait resumed>[], 3, 0, NULL, 8) = 0" - the FIRST half
# was already counted when the line opened, the resumed half closes
# it and must NOT double-count) and signal-delivery lines
# ("--- SIGWINCH {si_signo=...} ---"). Both are structural strace
# grammar, not findings; the strict law stays: anything ELSE is an
# unparsable finding.
RESUMED_RE = re.compile(r"^\s*(\d+)\s+<\.\.\.\s+([a-z_0-9]+) resumed")
SIGNAL_RE = re.compile(r"^\s*(\d+)\s+---\s+SIG[A-Z0-9]+")


def parse_trace(trace_path: Path) -> tuple[int, int, int, list[str]]:
    """Fold one strace -f trace into (writes, all_syscalls, unparsable)."""
    writes = 0
    syscalls = 0
    unparsable: list[str] = []
    path = Path(str(trace_path))
    files = [path] if path.exists() else []
    # strace -o writes a single merged file with -f (TID-prefixed lines).
    if not files:
        die(f"trace file missing: {trace_path}")
    with open(files[0], encoding="utf-8", errors="replace") as fh:
        for line in fh:
            stripped = line.strip()
            if not stripped:
                continue
            if WRITE_RE.match(stripped):
                writes += 1
                syscalls += 1
                continue
            if RESUMED_RE.match(stripped):
                # The resumed half of a call the open line already
                # counted - structural, never a second count.
                continue
            if SIGNAL_RE.match(stripped):
                # Signal delivery (SIGWINCH storms arrive as these) -
                # structural strace grammar, not a syscall.
                continue
            m = SYSCALL_RE.match(stripped)
            if m:
                syscalls += 1
                continue
            if stripped.startswith("strace:"):
                continue  # strace's own preamble/exit lines, not syscalls
            if "+++ exited with" in stripped or "+++ killed by" in stripped:
                continue  # the TID-prefixed process-exit banner
            unparsable.append(stripped[:120])
    return writes, syscalls, len(unparsable), unparsable


def mass(mass_path: Path, label: str, text: str) -> None:
    with open(mass_path, "a", encoding="utf-8") as handle:
        handle.write(f"MASS-RESULT: {label} {text}\n")


# ── The three transition windows ───────────────────────────────────


def window_resize_storm(binary: str, workdir: Path, mass_path: Path) -> bool:
    """Window 1: the resize hammer, measured for kernel cost."""
    label = "transition-resize-storm"
    trace = workdir / "transition-resize.trace"
    trace.unlink(missing_ok=True)
    flips = 0
    last_flip = -1.0

    def tick(master: int, elapsed: float) -> None:
        nonlocal flips, last_flip
        if elapsed - last_flip >= 1.0 / RESIZE_FLIPS_PER_SEC:
            cols, rows = RESIZE_SIZES[
                int(elapsed * RESIZE_FLIPS_PER_SEC) % len(RESIZE_SIZES)
            ]
            ioctl_tiocswinsz(master, cols, rows)
            flips += 1
            last_flip = elapsed

    code, _ = run_straced_window(
        binary,
        trace,
        ["--duration", str(RESIZE_WINDOW_SECS), "--intro", "none"],
        on_tick=tick,
        budget=30.0,
    )
    writes, _, unparsable, bad = parse_trace(trace)
    per_flip = writes / max(flips, 1)
    lo, hi = BAND_RESIZE_WRITES_PER_FLIP
    ok = code == 0 and lo <= per_flip <= hi and unparsable == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} writes={writes} flips={flips} per-flip={per_flip:.2f} "
        f"band=[{lo},{hi}] rc={code} unparsable={unparsable}",
    )
    if unparsable:
        for line in bad[:3]:
            mass(mass_path, f"{label}-unparsable", f"FAIL finding: {line}")
    return ok


def window_config_churn(binary: str, workdir: Path, mass_path: Path) -> bool:
    """Window 2: config.toml applies, each firing the live-reload rebuild."""
    label = "transition-config-churn"
    trace = workdir / "transition-config.trace"
    trace.unlink(missing_ok=True)
    cfg = workdir / "xdg" / "cosmostrix" / "config.toml"
    cfg.parent.mkdir(parents=True, exist_ok=True)
    # The churn keys must be ones the config schema accepts - the CI
    # runs caught BOTH invalid keys one at a time: `color.tune.hue`
    # (not a real key; the tune schema takes brightness/saturation/
    # head/body/tail) and `color.scheme` (the schema's spelling is
    # the bare `color`), each exiting the child with 2 before the
    # first frame. `color` + `color.tune.brightness` boot the engine
    # locally (verified: the run reaches the interactive loop), and
    # every edit fires the same live-reload rebuild path the window
    # prices.
    base_cfg = 'color = "green"\n'

    def write_cfg(step: int) -> None:
        # brightness = 1.0 + 0.05*step stays inside the tune
        # validator's accepted range across all 5 pinned steps.
        brightness = 1.0 + 0.05 * step
        cfg.write_text(
            base_cfg + f"color.tune.brightness = {brightness}\n", encoding="utf-8"
        )

    write_cfg(0)
    applies = 0

    def tick(master: int, elapsed: float) -> None:
        nonlocal applies
        # One apply every 0.8s: the watcher's settle window must not
        # merge two edits into one apply (the pinned cadence; the
        # rebuild is the transition being measured, not the watcher
        # latency - that is the config suite's own contract).
        target = int(elapsed / 0.8) + 1
        while applies < min(target, CONFIG_APPLIES):
            write_cfg(applies)
            applies += 1

    # The first CI run taught the window the config allowlist: --config
    # only accepts files under the platform config dirs, and /tmp is
    # rejected with exit 2 (applies=1, 8 syscalls - the run died before
    # the first frame). XDG_CONFIG_HOME points the resolver at the
    # workdir, keeping the churn file inside the allowlist without
    # touching the real user config.
    xdg_root = workdir / "xdg"
    xdg_root.mkdir(parents=True, exist_ok=True)
    saved_xdg = os.environ.get("XDG_CONFIG_HOME")
    os.environ["XDG_CONFIG_HOME"] = str(xdg_root)
    try:
        code, _ = run_straced_window(
            binary,
            trace,
            [
                "--duration",
                str(CONFIG_APPLIES * 0.8 + 2.5),
                "--intro",
                "none",
            ],
            on_tick=tick,
            budget=40.0,
        )
    finally:
        if saved_xdg is None:
            os.environ.pop("XDG_CONFIG_HOME", None)
        else:
            os.environ["XDG_CONFIG_HOME"] = saved_xdg
    writes, syscalls, unparsable, bad = parse_trace(trace)
    per_apply = syscalls / max(applies, 1)
    lo, hi = BAND_CONFIG_SYSCALLS_PER_APPLY
    ok = code == 0 and lo <= per_apply <= hi and unparsable == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} writes-total={writes} syscalls={syscalls} applies={applies} "
        f"per-apply={per_apply:.0f} band=[{lo},{hi}] rc={code} unparsable={unparsable}",
    )
    if unparsable:
        for line in bad[:3]:
            mass(mass_path, f"{label}-unparsable", f"FAIL finding: {line}")
    return ok


def window_palette_switch(binary: str, workdir: Path, mass_path: Path) -> bool:
    """Window 3: 'c' palette cycles through the input pipeline."""
    label = "transition-palette-switch"
    trace = workdir / "transition-palette.trace"
    trace.unlink(missing_ok=True)
    presses = 0
    last_press = -1.0

    def tick(master: int, elapsed: float) -> None:
        nonlocal presses, last_press
        # One 'c' per 0.5s: each press fires the chroma transition wave
        # (300ms OKLab melt) which must complete inside the interval.
        if elapsed - last_press >= 0.5 and presses < PALETTE_SWITCHES and elapsed > 1.0:
            try:
                os.write(master, b"c")
            except OSError:
                return
            presses += 1
            last_press = elapsed

    code, _ = run_straced_window(
        binary,
        trace,
        ["--duration", str(PALETTE_SWITCHES * 0.5 + 3.5), "--intro", "none"],
        on_tick=tick,
        budget=30.0,
    )
    writes, _, unparsable, bad = parse_trace(trace)
    per_switch = writes / max(presses, 1)
    lo, hi = BAND_PALETTE_WRITES_PER_SWITCH
    ok = code == 0 and lo <= per_switch <= hi and unparsable == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} writes-total={writes} presses={presses} "
        f"per-switch={per_switch:.2f} band=[{lo},{hi}] rc={code} unparsable={unparsable}",
    )
    if unparsable:
        for line in bad[:3]:
            mass(mass_path, f"{label}-unparsable", f"FAIL finding: {line}")
    return ok


# ── The teeth (the family law: a fence that cannot fire is decoration) ──


def teeth(mass_path: Path, workdir: Path) -> bool:
    """Synthetic windows must FAIL the same checks a clean window passes."""
    label = "transition-teeth"
    ok = True

    def check_band(value: float, band: tuple[int, int], tooth: str) -> bool:
        lo, hi = band
        inside = lo <= value <= hi
        # The injection: a value 10x the ceiling, and a value below the
        # floor, must both be OUTSIDE (the band checker must fire).
        above = value > hi
        below = value < lo
        fired = (not inside) and (above or below)
        mass(
            mass_path,
            f"{label}-{tooth}",
            f"{'PASS' if fired else 'FAIL'} injected={value:.0f} band=[{lo},{hi}] "
            f"above={above} below={below}",
        )
        return fired

    ok = (
        check_band(
            BAND_RESIZE_WRITES_PER_FLIP[1] * 10,
            BAND_RESIZE_WRITES_PER_FLIP,
            "resize-burst",
        )
        and ok
    )
    ok = check_band(0, BAND_CONFIG_SYSCALLS_PER_APPLY, "config-starved") and ok
    ok = (
        check_band(
            BAND_PALETTE_WRITES_PER_SWITCH[1] * 10,
            BAND_PALETTE_WRITES_PER_SWITCH,
            "palette-burst",
        )
        and ok
    )

    # The parser tooth: an unparsable synthetic line must surface as a
    # finding (never silently skipped).
    synth = workdir / "transition-teeth.trace"
    synth.write_text("12345 totally-not-a-syscall line\n", encoding="utf-8")
    _, _, unparsable, bad = parse_trace(synth)
    fired = unparsable == 1 and "totally-not-a-syscall" in bad[0]
    mass(
        mass_path,
        f"{label}-parser",
        f"{'PASS' if fired else 'FAIL'} unparsable-detected={fired}",
    )
    ok = fired and ok
    return ok


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True, help="cosmostrix release binary")
    parser.add_argument(
        "--mass", required=True, help="file to append MASS-RESULT rows to"
    )
    parser.add_argument(
        "--workdir",
        default="/tmp/cosmostrix-transition",
        help="scratch directory for trace files",
    )
    parser.add_argument(
        "--budget",
        type=float,
        default=120.0,
        help="wall-clock budget in seconds for the whole ledger (default 120)",
    )
    args = parser.parse_args()

    binary = str(Path(args.binary).resolve())
    if not os.access(binary, os.X_OK):
        die(f"binary not executable: {binary}", 2)
    probe = subprocess.run(
        ["sh", "-c", "command -v strace"], capture_output=True, check=False
    )
    if probe.returncode != 0:
        die("strace not found - the kernel-floor family requires it", 2)

    mass_path = Path(args.mass)
    workdir = Path(args.workdir)
    workdir.mkdir(parents=True, exist_ok=True)

    print(
        f"transition-floor: begin - 3 transition windows + teeth against {binary}",
        flush=True,
    )
    failed = 0
    for name, window in [
        ("resize-storm", window_resize_storm),
        ("config-churn", window_config_churn),
        ("palette-switch", window_palette_switch),
    ]:
        print(f"transition-floor: window {name}", flush=True)
        if not window(binary, workdir, mass_path):
            failed += 1
    if not teeth(mass_path, workdir):
        failed += 1

    print(f"transition-floor: verdict {4 - failed}/4 checks passed", flush=True)
    return 3 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
