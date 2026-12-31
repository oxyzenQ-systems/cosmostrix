#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: UNIX-only (Linux/macOS). Requires python3 only.
"""CI runtime law (owner rule, night-audit-2; docs/workflow/ABOUT_CI.md
"The ten-minute CI law" is the rule's home).

Three laws, one gate (ported from the zyntralium reference's gate of
the same name, adapted to this repo's own caps):

1. Every workflow job declares a timeout-minutes cap - an uncapped job
   hangs to the platform default (hours) instead of failing loudly.
2. No cap sits below the five-minute law of night-T-1 (the supermassive
   battery legs carry exactly five; a cap under it kills honest work on
   runner jitter) or above the fifteen-minute ceiling of the micro-split
   rule (night-depth-cleanup-2: anything that would run past fifteen
   minutes is split into micro runs, never raised). The publish
   pipelines (release.yml, crates-io.yml), the Sunday soak lane (its
   long window IS the test) and the maintenance-critical dependency
   lane keep their larger caps by the law's own exception.
3. No test lane rides a schedule: every test fires on the commit. Only
   the maintenance-class lanes keep one - the dependency maintenance,
   the soak, the daily lane janitor and the ten-minute lane merge
   sweep, all hygiene over queue state no commit event carries.

The parser is dependency-free: jobs are the two-space keys under
`jobs:`, a job block ends at the next two-space key or the first dedent,
the cap is the block's `timeout-minutes:` line, and a schedule trigger
is the two-space `schedule:` key under `on:`. The tree's yamllint
config holds the workflows to that shape.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WF_DIR = ROOT / ".github" / "workflows"
MIN_CAP = 5
MAX_CAP = 15
CEILING_EXEMPT = {
    "release.yml",
    "crates-io.yml",
    "soak.yml",
    "maintenance.yml",
}
SCHEDULE_OK = {
    "maintenance.yml",
    "soak.yml",
    "lane-janitor.yml",
    "lane-merge-sweep.yml",
}

JOBS_RE = re.compile(r"^jobs:\s*$")
JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
CAP_RE = re.compile(r"^\s+timeout-minutes:\s*(\d+)\s*$", re.MULTILINE)
SCHEDULE_RE = re.compile(r"^  schedule:\s*$", re.MULTILINE)


def parse_jobs(text: str) -> dict[str, str]:
    """Return {job_id: job_block_text} for the keys under `jobs:`."""
    jobs: dict[str, str] = {}
    current: str | None = None
    block: list[str] = []
    in_jobs = False
    for line in text.splitlines():
        if JOBS_RE.match(line):
            in_jobs = True
            current = None
            block = []
            continue
        if not in_jobs:
            continue
        m = JOB_RE.match(line)
        if m:
            if current is not None:
                jobs[current] = "\n".join(block)
            current, block = m.group(1), []
        elif line and not line.startswith(" "):
            if current is not None:
                jobs[current] = "\n".join(block)
            current, block, in_jobs = None, [], False
        elif current is not None:
            block.append(line)
    if current is not None:
        jobs[current] = "\n".join(block)
    return jobs


def main() -> int:
    failures: list[str] = []
    rows: list[str] = []
    scheduled: list[str] = []
    for wf in sorted(WF_DIR.glob("*.yml")):
        text = wf.read_text(encoding="utf-8")
        jobs = parse_jobs(text)
        if not jobs:
            failures.append(f"{wf.name}: no jobs parsed - parser evidence needed")
            continue
        for name in sorted(jobs):
            m = CAP_RE.search(jobs[name])
            if m is None:
                failures.append(
                    f"{wf.name}: job '{name}' declares no timeout-minutes cap"
                )
                continue
            cap = int(m.group(1))
            rows.append(f"  {wf.name}:{name}: {cap}m")
            if cap < MIN_CAP:
                failures.append(
                    f"{wf.name}: job '{name}' cap {cap}m sits below the five-minute floor {MIN_CAP}m"
                )
            elif cap > MAX_CAP and wf.name not in CEILING_EXEMPT:
                failures.append(
                    f"{wf.name}: job '{name}' cap {cap}m exceeds the {MAX_CAP}m ceiling "
                    "(the micro-split rule: split the lane, never raise the cap)"
                )
        if SCHEDULE_RE.search(text):
            if wf.name in SCHEDULE_OK:
                scheduled.append(f"  {wf.name}")
            else:
                failures.append(
                    f"{wf.name}: a test lane rides a schedule - tests fire on the commit "
                    "(drop the schedule: block)"
                )
    print("\n".join(rows))
    if scheduled:
        print("\nscheduled workflows (the maintenance-class set only):")
        print("\n".join(scheduled))
    if failures:
        print(f"\nFAIL: {len(failures)} runtime-law violation(s):")
        for f in failures:
            print(f"  - {f}")
        return 1
    print(
        f"\nOK: {len(rows)} jobs across the estate, every one capped, "
        f"no cap below the {MIN_CAP}-minute floor, no cap above the {MAX_CAP}-minute "
        "ceiling outside the exempt set, no schedule on a test lane"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
