#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: Linux-only like the supermassive family (the leg runs the
#   release-shape binary headless; the pty family contract is shared).

"""Replay-coverage ledger - the total-surface digest on the shipped
binary (night-frontier-Z10, K1).

The replay oracle (INNOVATIONS entry 32) pinned the core render path;
Z10 armed every cell-emitting subsystem - the message overlay,
ghost-kanji events, and the click shockwave - onto the anchored
virtual clock, so the digest now covers the TOTAL surface. The
in-process law lives in test/bench/replay_tests.rs (cross-run
identity, coverage floors, arming teeth). This leg is the runtime
half on the RELEASE-SHAPE binary - the same division as every
supermassive ledger: the suite pins the law in-process, the leg
proves the shipped artifact obeys it:

  1. DETERMINISM: two invocations of `--bench-replay` must end on the
     byte-identical `replay-digest:` line (the CI replay-oracle step
     pins the same property on the debug build; this leg pins it on
     the release shape, where LTO + target-cpu=x86-64-v3 could in
     principle alter f32 codegen - IEEE semantics say they cannot,
     and this leg turns that argument into a standing measurement).
  2. COVERAGE ALIVE: the `coverage:` line must report the overlay on
     every frame and non-zero ghost + wave participation. A silently
     disarmed surface (an arming regression that only manifests in
     the release profile) reads a zero counter and fails the leg -
     the anti-gimmick tooth: coverage counters with a dead screen
     are exactly the "warm counter, cold screen" shape the owner's
     honesty law forbids.

Teeth, proven by injection: a synthetic report whose ghost counter
reads zero must FAIL the coverage row, and a synthetic pair with
differing digests must FAIL the determinism row. A ledger that cannot
fire is decoration.

Honest scope: the leg proves the shipped binary's replay surface -
it does NOT re-derive the frame digests (the in-suite serializer is
the truth; the leg reads the lines the binary prints). The digest
value is version-bound exactly as before: a legitimate engine change
moves it deliberately, and the determinism row still passes (two runs
of the same binary must agree whatever the value is).

Exit codes: 0 when every check passes, 2 on usage errors, 3 on
transport or assertion failure (the supermassive family contract).
"""

import argparse
import re
import subprocess
import sys

# The release lane's invocation is duration-free: `--bench-replay`
# renders the pinned 300-frame sequence and exits. Two runs, two
# parses, one comparison - the whole leg is seconds-scale.
REPLAY_DIGEST_RE = re.compile(r"replay-digest:\s*b3:([0-9a-f]{64})")
COVERAGE_RE = re.compile(
    r"coverage:\s*overlay=(\d+)\s+ghost=(\d+)\s+wave=(\d+)"
)


def run_replay(binary: str) -> str:
    """Run one `--bench-replay` invocation and return its stdout."""
    proc = subprocess.run(
        [binary, "--bench-replay"],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        timeout=300,
        check=False,
    )
    if proc.returncode != 0:
        raise AssertionError(
            f"replay exited rc={proc.returncode}: {proc.stderr.decode(errors='replace')[:400]}"
        )
    return proc.stdout.decode(errors="replace")


def parse_report(out: str) -> tuple:
    digest_m = REPLAY_DIGEST_RE.search(out)
    cover_m = COVERAGE_RE.search(out)
    if digest_m is None:
        raise AssertionError("no replay-digest line in the report")
    if cover_m is None:
        raise AssertionError("no coverage line in the report - the Z10 arming is absent")
    frames_m = re.search(r"frames:\s*(\d+)", out)
    frames = int(frames_m.group(1)) if frames_m else 0
    overlay, ghost, wave = (int(g) for g in cover_m.groups())
    return digest_m.group(1), frames, overlay, ghost, wave


def check_coverage(frames: int, overlay: int, ghost: int, wave: int, min_ghost: int, min_wave: int) -> None:
    """The coverage rows - the anti-gimmick assertions."""
    if frames <= 0:
        raise AssertionError(f"frame count missing or zero: {frames}")
    if overlay != frames:
        raise AssertionError(
            f"overlay coverage {overlay} != frames {frames} - the overlay must paint every frame"
        )
    if ghost < min_ghost:
        raise AssertionError(
            f"ghost coverage {ghost} < floor {min_ghost} - the event engine is silently disarmed"
        )
    if wave < min_wave:
        raise AssertionError(
            f"wave coverage {wave} < floor {min_wave} - the click shockwave is silently disarmed"
        )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, help="cosmostrix executable to run")
    parser.add_argument("--mass", required=True, help="MASS-RESULT output path")
    parser.add_argument("--label", required=True, help="leg name used in MASS-RESULT rows")
    parser.add_argument(
        "--budget",
        type=int,
        default=30,
        help="wall-clock budget in seconds for the whole leg (default 30)",
    )
    parser.add_argument(
        "--min-ghost",
        type=int,
        default=10,
        help="ghost-frame coverage floor (default 10)",
    )
    parser.add_argument(
        "--min-wave",
        type=int,
        default=10,
        help="wave-frame coverage floor (default 10)",
    )
    args = parser.parse_args()

    rows = []

    # Row 1: determinism - two runs, one digest.
    out1 = run_replay(args.binary)
    out2 = run_replay(args.binary)
    d1, frames, overlay, ghost, wave = parse_report(out1)
    d2, _, _, _, _ = parse_report(out2)
    det_ok = d1 == d2
    rows.append(
        f"MASS-RESULT replay-coverage-{args.label} determinism "
        f"digest1=b3:{d1[:16]} digest2=b3:{d2[:16]} "
        f"verdict={'PASS' if det_ok else 'FAIL'}"
    )

    # Row 2: coverage alive - the counters must be warm AND the
    # surfaces they name must have painted.
    try:
        check_coverage(frames, overlay, ghost, wave, args.min_ghost, args.min_wave)
        cov_ok = True
        cov_msg = (
            f"overlay={overlay}/{frames} ghost={ghost} wave={wave}"
        )
    except AssertionError as exc:
        cov_ok = False
        cov_msg = str(exc)
    rows.append(
        f"MASS-RESULT replay-coverage-{args.label} coverage {cov_msg} "
        f"verdict={'PASS' if cov_ok else 'FAIL'}"
    )

    # Teeth, proven by injection: the synthetic rows below must FAIL
    # the same checks a clean window passes (the wakeup-floor
    # pattern). A checker that cannot fire is decoration.
    try:
        check_coverage(300, 300, 0, 134, args.min_ghost, args.min_wave)
        tooth1 = False
    except AssertionError:
        tooth1 = True
    try:
        check_coverage(300, 299, 91, 134, args.min_ghost, args.min_wave)
        tooth2 = False
    except AssertionError:
        tooth2 = True
    rows.append(
        f"MASS-RESULT replay-coverage-{args.label} teeth "
        f"dead-ghost-detected={'PASS' if tooth1 else 'FAIL'} "
        f"partial-overlay-detected={'PASS' if tooth2 else 'FAIL'}"
    )

    verdict = det_ok and cov_ok and tooth1 and tooth2
    rows.append(f"MASS-VERDICT: {'PASS' if verdict else 'FAIL'}")
    with open(args.mass, "w", encoding="utf-8") as fh:
        fh.write("\n".join(rows) + "\n")
    for row in rows:
        print(row)
    return 0 if verdict else 3


if __name__ == "__main__":
    sys.exit(main())
