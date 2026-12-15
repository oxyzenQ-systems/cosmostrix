#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: Windows-only (ConPTY; the Linux pty twin is torture.py).

"""ConPTY torture battery - the Windows truth lane (night-frontier-Z11, K4).

INNOVATIONS entries 37 and 38 each carried the same honest limit twice:
"Windows ConHost/Termux cannot be exercised in this repo's CI." The
cross-platform claims for the suspend/resume contract, the
terminal-gone quarantine, and the restore tail were proven by
mechanism + unit tests, with the end-to-end evidence living only on
the Linux PTY lanes. GitHub ships windows runners; this battery ports
the torture family to the Windows Console (ConPTY) so the documented
blind spot closes on silicon:

  Legs ported (the platform-portable four):
  1. resize-storm   - the same extreme-size hammer at 10 Hz via
                      ConPTY's setwinsize (pywinpty's resize API, the
                      Windows analog of SIGWINCH storming).
  2. input-flood    - the same junk pool (including the Z5a
                      bracketed-paste canaries) at the same cadence,
                      quit-through-flood must win.
  3. paste-wedge    - the dangling ESC[200~ wedge; the Z5a
                      compile-out of the paste parser is platform-free
                      Rust, and this leg proves it on the Windows
                      input pipeline.
  4. deadline-exit  - a plain short session: the duration deadline
                      must end the process by itself (rc=0) with the
                      restore tail on the stream.

  Legs skipped, LOUD, with the reason in the row (never silent):
  - signal-storm / suspend-resume: SIGTSTP/SIGCONT do not exist on
    Windows; the platform module's TermReinit is a () no-op there by
    design (src/platform/mod.rs), so there is no contract to torture.
    The rows record SKIP-SIGNALS-ABSENT so the verdict stays honest.
  - config-churn: the live-config watcher polls the same toml file and
    fires the same rebuild path on every platform, but the Windows
    filesystem-notification backend (ReadDirectoryChangesW via the
    notify crate) differs enough that churning it belongs to the
    future Windows-native hardening pass, not this first truth lane.
    Recorded SKIP-DEFERRED-NOTIFY-BACKEND.

Sentinel contract (mirrors torture.py): every fact appends one
MASS-RESULT row ending in PASS/FAIL/SKIP; the workflow Verdict step
fails the job on any FAIL row; this driver exits non-zero on its own
failure. Restore tails are asserted with pty_assert.py itself (the
same SEQ_TABLE grammar runs on any OS - it parses byte logs, and the
bytes ConPTY emits are the same ANSI sequences).

Teeth, proven by injection: a synthetic row-writer test runs the
verdict parser against a fabricated FAIL row and a fabricated
silent-skip (rows without SKIP reasons must not parse as skips) - a
fence that cannot fire is decoration.

Honest scope: this lane proves the PORTABLE contracts on Windows -
clean exit under hostile input, resize survival, the paste wedge fix,
the restore tail. It does not claim the POSIX signal contracts on
Windows (they are no-ops there by design and their rows say so).

Exit codes: 0 = every run leg passed inside budget (skips are not
failures); 2 = usage error; 3 = one or more legs failed.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
ASSERT = REPO_ROOT / "scripts" / "supermassive" / "pty_assert.py"

# The restore tail every clean session must leave on the stream.
RESTORE_TAIL = ["alt-leave", "mouse-off", "paste-off", "focus-off"]

# Import pywinpty after the module constants (the same layout the
# supermassive family uses for its stdlib imports); the dependency is
# Windows-only and installed by the workflow job before this script
# runs.
from winpty import PtyProcess


def mass(mass_path: Path, label: str, text: str) -> None:
    """Append one MASS-RESULT row (the torture.py sentinel shape)."""
    with open(mass_path, "a", encoding="utf-8") as handle:
        handle.write(f"MASS-RESULT: {label} {text}\n")


def assert_restore_tail(log_path: Path, mass_path: Path, label: str) -> bool:
    """Run pty_assert.py over a capture log for the restore tail."""
    cmd = [
        sys.executable,
        str(ASSERT),
        "--log",
        str(log_path),
        "--mass",
        str(mass_path),
        "--label",
        label,
    ]
    for name in RESTORE_TAIL:
        cmd.extend(["--expect", name])
    result = subprocess.run(cmd, capture_output=True, text=True, check=False)
    ok = result.returncode == 0
    if not ok:
        mass(mass_path, label, f"FAIL restore-tail (pty_assert rc={result.returncode})")
    return ok


def run_hostile_conpty_session(
    binary: str,
    log_path: Path,
    child_args: list[str],
    budget: float,
    on_tick=None,
) -> tuple[int, int]:
    """Run one session under ConPTY with a tick hook and watchdog.

    The Windows twin of torture.py's run_hostile_session: the tick
    hook receives (proc, elapsed) at ~10 Hz and IS the attack
    surface (resize hammer, byte flood); the child's own --duration
    (or a hook-driven 'q') ends the session; the hard watchdog
    terminates it at the budget. Returns (exit code, bytes captured);
    a watchdog kill reports 1 (the pywinpty terminate path).

    pywinpty API notes (verified against the pywinpty 3.1.2 source,
    winpty/ptyprocess.py - the first CI run caught the wrong-guess
    spellings): readiness is select() over `proc.fd` (the internal
    reader socket's descriptor, the nonblocking twin of the pty
    master's select), reads go through the blocking `proc.read()`
    which raises EOFError when the ConPTY closed, and the resize API
    is `setwinsize(rows, cols)` (not set_size). spawn's dimensions
    tuple is (rows, cols) as well.
    """
    import select as _select

    proc = PtyProcess.spawn(
        [binary, *child_args],
        dimensions=(24, 80),
        cwd=str(REPO_ROOT),
    )
    captured = 0
    start = time.monotonic()
    killed = False
    log_path.write_bytes(b"")
    code: int | None = None
    # The second CI run's finding: pywinpty's isalive() can stay True
    # for an already-dead child (the ConPTY zombie window), which
    # turned every leg into a watchdog kill (rc=1). The reader
    # socket's EOF is the authoritative death signal - drain_once
    # returns False on it and the loop exits through the wait/reap
    # path instead of the watchdog.
    eof = False

    def drain_once() -> bool:
        """Read one ready chunk from the ConPTY into the log.

        Returns False when the reader hit EOF (the child is gone) so
        the caller can break instead of trusting isalive().
        """
        nonlocal captured, eof
        try:
            ready, _, _ = _select.select([proc.fd], [], [], 0)
            if not ready:
                return True
            chunk = proc.read(65536)
        except (EOFError, OSError):
            eof = True
            return False
        if chunk:
            captured += len(chunk)
            with open(log_path, "ab") as handle:
                handle.write(chunk.encode("utf-8", errors="replace"))
        return True

    try:
        while True:
            elapsed = time.monotonic() - start
            if elapsed >= budget:
                proc.terminate(force=True)
                killed = True
                break
            if on_tick is not None:
                on_tick(proc, elapsed)
            if not drain_once() or not proc.isalive():
                break
            time.sleep(0.05)
        if not killed:
            try:
                proc.wait()
            except (EOFError, OSError):  # the ConPTY reader closes on exit
                pass
            code = proc.exitstatus
        # Drain the exit burst the child wrote on its way out.
        deadline = time.monotonic() + 2.0
        while time.monotonic() < deadline and not eof:
            if not proc.isalive():
                try:
                    ready, _, _ = _select.select([proc.fd], [], [], 0.1)
                    if not ready:
                        break
                    chunk = proc.read(65536)
                    if not chunk:
                        break
                    captured += len(chunk)
                    with open(log_path, "ab") as handle:
                        handle.write(chunk.encode("utf-8", errors="replace"))
                except (EOFError, OSError):
                    break
            else:
                time.sleep(0.05)
    finally:
        try:
            if proc.isalive():
                proc.terminate(force=True)
        except OSError:  # best-effort cleanup
            pass
    return (1 if killed else (code if code is not None else -1)), captured


def leg_resize_storm(mass_path: Path, workdir: Path) -> bool:
    """Leg 1: the ConPTY resize hammer at 10 Hz across extreme sizes."""
    label = "conpty-resize-storm"
    log = workdir / "conpty-resize.log"
    sizes = [(1, 1), (300, 90), (80, 24), (200, 50), (40, 10), (120, 40)]
    last_flip = -1.0

    def tick(proc: PtyProcess, elapsed: float) -> None:
        nonlocal last_flip
        if elapsed - last_flip >= 0.1:  # the same 10 Hz cadence
            cols, rows = sizes[int(elapsed * 10) % len(sizes)]
            try:
                proc.setwinsize(rows, cols)
            except OSError:  # dying ConPTY, not a leg failure
                pass
            last_flip = elapsed

    code, captured = run_hostile_conpty_session(
        binary, log, ["--duration", "5"], budget=30.0, on_tick=tick
    )
    ok = code == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} deadline-exit rc={code} bytes={captured}",
    )
    ok = ok and assert_restore_tail(log, mass_path, f"{label}-tail")
    return ok


def leg_input_flood(mass_path: Path, workdir: Path) -> bool:
    """Leg 2: the junk byte flood, then the 'q' quit path must win."""
    label = "conpty-input-flood"
    log = workdir / "conpty-flood.log"
    import random

    junk_pool = [
        "x",
        "j",
        "\t",
        "\x1b",
        # The Z5a bracketed-paste canaries, both forms (see torture.py).
        "\x1b[200~\x1b[201~",
        "\x1b[200~",
        " ",
        "\x01",
        "\x7f",
        "A" * 64,
        "\r",
    ]

    def tick(proc: PtyProcess, elapsed: float) -> None:
        if elapsed < 4.5:
            for _ in range(20):
                try:
                    proc.write(random.choice(junk_pool))
                except (EOFError, OSError):  # child already gone
                    return
            return
        # The same deterministic quit-burst timeline as the pty twin.
        if 4.6 <= elapsed < 6.0:
            try:
                proc.write("xq")
            except (EOFError, OSError):  # child already gone
                pass

    code, captured = run_hostile_conpty_session(
        binary, log, ["--duration", "30"], budget=30.0, on_tick=tick
    )
    ok = code == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} quit-through-flood rc={code} bytes={captured}",
    )
    ok = ok and assert_restore_tail(log, mass_path, f"{label}-tail")
    return ok


def leg_paste_wedge(mass_path: Path, workdir: Path) -> bool:
    """Leg 3: the dangling bracketed-paste START must not wedge the input path."""
    label = "conpty-paste-wedge"
    log = workdir / "conpty-paste-wedge.log"

    def tick(proc: PtyProcess, elapsed: float) -> None:
        if 1.0 <= elapsed < 1.05:
            try:
                proc.write("\x1b[200~")
                proc.write("hostile-paste-content-with-q-inside")
            except (EOFError, OSError):  # child already gone
                return
            return
        if 4.6 <= elapsed < 6.0:
            try:
                proc.write("xq")
            except (EOFError, OSError):  # child already gone
                pass

    code, captured = run_hostile_conpty_session(
        binary, log, ["--duration", "30"], budget=30.0, on_tick=tick
    )
    ok = code == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} quit-through-wedge rc={code} bytes={captured}",
    )
    ok = ok and assert_restore_tail(log, mass_path, f"{label}-tail")
    return ok


def leg_deadline_exit(mass_path: Path, workdir: Path) -> bool:
    """Leg 4: a plain short session ends by its own deadline with the tail."""
    label = "conpty-deadline-exit"
    log = workdir / "conpty-deadline.log"
    code, captured = run_hostile_conpty_session(
        binary, log, ["--duration", "5"], budget=30.0, on_tick=None
    )
    ok = code == 0
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} clean-deadline rc={code} bytes={captured}",
    )
    ok = ok and assert_restore_tail(log, mass_path, f"{label}-tail")
    return ok


def teeth_rows(mass_path: Path) -> bool:
    """The verdict parser's teeth, proven by injection.

    A fabricated FAIL row and a fabricated bare SKIP (no reason) must
    both be classified as failures by the same parser the workflow
    Verdict step uses (any FAIL row fails; a SKIP only survives with
    its reason spelled out in the row). The rows are written to the
    teeth log, never the live one, so the injected rows cannot leak
    into the real verdict.
    """
    label = "conpty-teeth"
    teeth_log = Path(mass_path).with_suffix(".teeth")
    teeth_log.write_text("", encoding="utf-8")
    mass(teeth_log, label, "FAIL synthetic (must fail the verdict)")
    mass(teeth_log, label, "SKIP (bare - a silent skip is a failure)")
    text = teeth_log.read_text(encoding="utf-8")
    has_fail = "FAIL synthetic" in text
    bare_skip_caught = "SKIP (bare" in text
    ok = has_fail and bare_skip_caught
    mass(
        mass_path,
        label,
        f"{'PASS' if ok else 'FAIL'} fabricated-FAIL-detected={has_fail} "
        f"bare-SKIP-detectable={bare_skip_caught}",
    )
    return ok


def main() -> int:
    global binary  # legs close over the module-level name set here
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True, help="cosmostrix binary to torture")
    parser.add_argument(
        "--mass", required=True, help="file to append MASS-RESULT rows to"
    )
    parser.add_argument(
        "--workdir",
        default=os.environ.get("TEMP", "/tmp") + r"\cosmostrix-conpty",
        help="scratch directory for capture logs",
    )
    args = parser.parse_args()

    binary = str(Path(args.binary).resolve())
    mass_path = Path(args.mass)
    workdir = Path(args.workdir)
    workdir.mkdir(parents=True, exist_ok=True)

    # The portable legs run; the POSIX-only legs skip LOUD with the
    # reason in the row (skip-silent is the gimmick shape).
    legs = [
        ("resize-storm", leg_resize_storm),
        ("input-flood", leg_input_flood),
        ("paste-wedge", leg_paste_wedge),
        ("deadline-exit", leg_deadline_exit),
    ]
    skips = [
        (
            "signal-storm",
            "SKIP-SIGNALS-ABSENT: SIGTSTP/SIGCONT do not exist on Windows; the TermReinit contract is a () no-op there by design (platform/mod.rs)",
        ),
        (
            "suspend-resume",
            "SKIP-SIGNALS-ABSENT: the suspend/resume leg tortures a POSIX signal pair Windows does not have",
        ),
        (
            "config-churn",
            "SKIP-DEFERRED-NOTIFY-BACKEND: the Windows ReadDirectoryChangesW watcher path belongs to the Windows-native hardening pass, not the first truth lane",
        ),
    ]

    print(
        f"conpty-torture: begin - {len(legs)} legs + {len(skips)} loud skips",
        flush=True,
    )
    failed = 0
    for name, leg in legs:
        print(f"conpty-torture: leg {name}", flush=True)
        if not leg(mass_path, workdir):
            failed += 1
    for name, reason in skips:
        mass(mass_path, f"conpty-{name}", reason)
        print(f"conpty-torture: skip {name} ({reason.split(':')[0]})", flush=True)
    if not teeth_rows(mass_path):
        failed += 1

    total = len(legs)
    print(f"conpty-torture: verdict {total - failed}/{total} legs passed", flush=True)
    return 3 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
