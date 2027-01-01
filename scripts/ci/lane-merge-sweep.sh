#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: UNIX-only (Linux, macOS, BSD) - cosmostrix is a terminal tool,
# and this script rides only POSIX curl/python3.
#
# THE LANE MERGE SWEEP (night-independent-10, the PR #29 lesson,
# 2026-12-15): the event-driven seat that deletes a merged lane
# branch within minutes of the merge, whatever outlived the ship's
# watchdog. The ship deletes the branch with its own hand when its
# watchdog observes the merge inside the ship run
# (night-independent-9), and night-independent-10 raised that
# window to the lane's measured arming-to-merge latency - but a
# window is still a window: an Actions queue delay or a cold cache
# can push the merge past even the raised one, and a merge that
# lands with no ship run alive used to linger until the janitor a
# day later, while the owner reads GitHub's "the branch can be
# safely deleted" banner as a broken promise.
#
# This sweep rides the CI run's completion event - the same event
# whose required check conclusion feeds the auto-merge evaluator -
# so it fires within seconds of the check that decides the lane,
# and again on every rerun the owner clicks afterwards. One rule,
# the janitor's own, judged at merge speed:
#   - the merged path: a lane branch whose pull request is merged
#     is debris now, not tomorrow - delete it (idempotent: an
#     already-deleted branch is success, the law holds);
#   - the red path: a lane whose required check concluded non-green
#     with no live ship run is the watchdog's red verdict nobody
#     executed - close the pull request, delete the branch, CALL
#     OWNER. The judgment is byte-for-byte the ship's: green beats
#     failure across every check run of the required name, so a
#     failed dispatched backstop run never closes a lane whose
#     pull_request check is green, and a rerun in progress (no
#     conclusion yet) means the lane is still being judged;
#   - everything else (an open lane still in flight, an arming that
#     never fired, an empty head) exits quietly - the watchdog owns
#     the live lane, the expiry pass owns the dark day-scale state,
#     this sweep never races a healthy ship.
#
# Two guards keep the rule from ever biting a live ship:
#   - the lane-family guard: the calling workflow filters the event
#     at the job level, and this script re-proves the same family
#     for a direct run - only the chore/deps-<date> and
#     chore/rust-deps-<date> families are ever judged;
#   - the merged-path poll: the auto-merge evaluator lands the merge
#     within seconds of the check conclusion, but the check-completed
#     event and the merge are not ordered - the sweep polls the
#     lane's pull requests for SWEEP_MERGE_WAIT_SEC (default 180)
#     before handing the verdict to the watchdog or the expiry pass.
#
# Zero secrets, zero checkout content: the sweep rides the job token
# alone (contents:write deletes the branch, pull-requests:write
# closes and enumerates the lane's pull requests) through the REST
# API - it judges pull requests and check runs, not trees.
#
# THE SCHEDULED SEAT (night-master-infra-1, the PR #32 lesson,
# 2026-12-18): the event delivery this sweep rides is not
# guaranteed - on PR #32 neither lane CI completion that day (the
# dispatched backstop's failure, the pull_request success) produced
# a sweep run, and a merge under the github-actions bot identity
# fires no push lanes on main for the sweep to ride. An empty
# RUN_HEAD_BRANCH (the workflow's ten-minute schedule) runs the
# orphan pass instead: the janitor's own sweep script (the
# open-pull guard, the tip-age guard tightened to ten minutes)
# deletes every lane branch no open pull request claims. The event
# path stays the merge-speed fast path; the schedule is the
# deterministic floor under the within-minutes promise.
#
# Usage:
#   scripts/ci/lane-merge-sweep.sh
#
# Environment:
#   GITHUB_TOKEN          the Actions job token (contents:write and
#                         pull-requests:write are granted by the
#                         calling workflow)
#   GITHUB_REPOSITORY     the 'owner/name' repository
#   RUN_HEAD_BRANCH       the completed run's head branch (the event);
#                         EMPTY on the scheduled pass - the orphan
#                         sweep mode instead of the event verdict
#   RUN_HEAD_SHA          the completed run's head commit (the event;
#                         the red path falls back to the lane pull
#                         request's head when the event omits it)
#   RUN_CONCLUSION        the completed run's conclusion (the event;
#                         evidence only - the verdict is read from
#                         the required check, never trusted from here)
#   SWEEP_MERGE_WAIT_SEC  optional merged-path poll budget in seconds
#                         (default 180)
#   POLL_INTERVAL         optional poll interval in seconds
#                         (default 15)
#
# Exit codes: 0 the sweep concluded (branch deleted, red pull request
# closed, or nothing to do); 1 the sweep cannot run (the enumeration
# was refused - the never-linger law is dark, CALL OWNER); 2 usage.

set -Eeuo pipefail

if [[ $# -gt 0 ]]; then
	echo "error: this script takes no arguments" >&2
	exit 2
fi

: "${GITHUB_TOKEN:?GITHUB_TOKEN must be set}"
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY must be set}"
# The event path requires the completed run's head branch; the
# scheduled path carries no event at all (an empty
# RUN_HEAD_BRANCH) and owns the orphan sweep instead - there is no
# event branch to name.

# The scheduled seat (night-master-infra-1, the PR #32 lesson,
# 2026-12-18): a merge the ship's window did not observe can
# outlive every event delivery - on PR #32 neither lane CI
# completion (the dispatched backstop's failure, the pull_request
# success) delivered a sweep run, and a merge under the
# github-actions bot identity fires no push lanes on main for the
# sweep to ride. The clock is the one trigger GitHub always
# delivers, so the scheduled pass rides the janitor's orphan sweep:
# every lane branch no open pull request claims is debris, and the
# tip-age guard keeps a mid-flight ship untouchable - tightened
# here to ten minutes (SWEEP_MIN_TIP_AGE_SEC), because the
# push-to-pull-request race it guards is seconds wide and the
# janitor's day-scale 90-minute default would delay the
# within-minutes promise it exists to keep. A delivered event run
# is still the merge-speed fast path; this pass is the
# deterministic floor.
if [[ -z "${RUN_HEAD_BRANCH:-}" ]]; then
	echo "== Scheduled lane orphan sweep (no workflow_run event) =="
	MIN_TIP_AGE_SEC="${SWEEP_MIN_TIP_AGE_SEC:-600}" bash "$(dirname "$0")/lane-janitor.sh"
	exit 0
fi

API="https://api.github.com/repos/${GITHUB_REPOSITORY}"
# The lane family the ship passes (--head, ship-dependency-lane.sh)
# and the janitor sweeps: the same spelling, the same family, one
# definition each side. The exact dated shape, so a human branch can
# never collide with the family by prefix luck (night-master-infra-1,
# the zylaxium lane law).
LANE_FAMILY_REGEX='chore/(rust-)?deps-[0-9]{4}-[0-9]{2}-[0-9]{2}'
# The quality ruleset's one required status check - the check job's
# display name in ci.yml, byte-for-byte the ship's REQUIRED_CHECK
# (a reader can copy the name into a terminal). The red path reads
# this context off the lane's head commit, exactly like the ship.
REQUIRED_CHECK="build.sh check-all -q"
SWEEP_MERGE_WAIT_SEC="${SWEEP_MERGE_WAIT_SEC:-180}"
POLL_INTERVAL="${POLL_INTERVAL:-15}"
[[ "$SWEEP_MERGE_WAIT_SEC" =~ ^[0-9]+$ ]] || SWEEP_MERGE_WAIT_SEC=180
[[ "$POLL_INTERVAL" =~ ^[0-9]+$ ]] || POLL_INTERVAL=15

api() { # api <method> <path> [json-data]
	local method="$1" path="$2" data="${3:-}"
	local args=(
		-sS --fail-with-body --retry 5 --retry-delay 5
		-X "$method"
		-H "Authorization: Bearer ${GITHUB_TOKEN}"
		-H "Accept: application/vnd.github+json"
	)
	if [[ -n "$data" ]]; then
		args+=(-H "Content-Type: application/json" -d "$data")
	fi
	curl "${args[@]}" "${API}${path}"
}

# The lane-family guard: the calling workflow filters the event at
# the job level; a direct run re-proves the same family here.
if ! [[ "${RUN_HEAD_BRANCH}" =~ ^${LANE_FAMILY_REGEX}$ ]]; then
	echo "head branch ${RUN_HEAD_BRANCH} is not a lane - nothing to sweep"
	exit 0
fi

echo "== The lane merge sweep on ${RUN_HEAD_BRANCH} (run conclusion: ${RUN_CONCLUSION:-unknown}) =="

# The merged path. The auto-merge evaluator lands the merge within
# seconds of the check conclusion this very event reports, but the
# two are not ordered - poll the lane's pull requests for the merged
# verdict before handing everything to the watchdog and the expiry
# pass. Every rerun of the lane's CI run re-fires this sweep, so a
# merge that landed hours ago is still found here (the owner's
# rerun-after-the-merge shape, PR #29, 2026-12-15).
deadline=$(($(date +%s) + SWEEP_MERGE_WAIT_SEC))
prs_json=""
merged_pr=""
while :; do
	prs_json="$(api GET "/pulls?state=all&sort=updated&direction=desc&per_page=50")" || {
		echo "::error::the lane pull request enumeration was refused - the never-linger law is dark. CALL OWNER"
		exit 1
	}
	# The first merged pull request of the lane family on this head;
	# python breaks after the first match (never a pipe into head -
	# the SIGPIPE law).
	merged_pr="$(printf '%s' "$prs_json" | python3 -c '
import json, sys
for pr in json.load(sys.stdin):
    if pr["head"]["ref"] == sys.argv[1] and pr["head"]["repo"]["full_name"] == sys.argv[2] and pr.get("merged_at"):
        print(pr["number"])
        break
' "" "")"
	if [[ -n "$merged_pr" ]]; then
		# The git refs endpoint owns the nested-name law (the
		# janitor's header documents the fact; proven live on the
		# sibling estate, zejtron run 48813091625, and re-proven
		# here on 2026-12-15: DELETE /branches/<nested> answers 404
		# for the lane's nested name while
		# DELETE /git/refs/heads/<nested> answers 204).
		if api DELETE "/git/refs/heads/${RUN_HEAD_BRANCH}" >/dev/null 2>&1; then
			echo "lane branch ${RUN_HEAD_BRANCH} deleted (pull request #${merged_pr} merged)"
		else
			# Already deleted - the ship's own hand, an earlier sweep,
			# or the janitor. Success, not refusal: the law holds.
			echo "lane branch ${RUN_HEAD_BRANCH} is already gone (pull request #${merged_pr} merged)"
		fi
		exit 0
	fi
	(($(date +%s) >= deadline)) && break
	sleep "$POLL_INTERVAL"
done

# The red path. No merged lane pull request within the poll budget:
# judge the required check on the lane's head commit, byte-for-byte
# the ship's verdict logic, before touching anything. An open lane
# with a green or pending required check is a live lane - the
# watchdog's direct-merge fallback or auto-merge owns it.
echo "no merged lane pull request within ${SWEEP_MERGE_WAIT_SEC}s - judging the required check"
open_pr="$(printf '%s' "$prs_json" | python3 -c '
import json, sys
for pr in json.load(sys.stdin):
    if pr["head"]["ref"] == sys.argv[1] and pr["head"]["repo"]["full_name"] == sys.argv[2] and pr["state"] == "open":
        print(pr["number"])
        break
' "" "")"
if [[ -z "$open_pr" ]]; then
	echo "no open lane pull request on ${RUN_HEAD_BRANCH} - the expiry pass owns the dark states"
	exit 0
fi
head_sha="${RUN_HEAD_SHA:-}"
if [[ -z "$head_sha" ]]; then
	head_sha="$(printf '%s' "$prs_json" | python3 -c '
import json, sys
for pr in json.load(sys.stdin):
    if pr["head"]["ref"] == sys.argv[1] and pr["head"]["repo"]["full_name"] == sys.argv[2]:
        print(pr["head"]["sha"])
        break
' "" "")"
fi
if [[ -z "$head_sha" ]]; then
	echo "no head commit to judge on ${RUN_HEAD_BRANCH} - the expiry pass owns the dark states"
	exit 0
fi
verdict="$(api GET "/commits/${head_sha}/check-runs" |
	python3 -c '
import json, sys
required = sys.argv[1]
runs = [r for r in json.load(sys.stdin)["check_runs"] if r["name"] == required]
conclusions = [r.get("conclusion") for r in runs]
if "success" in conclusions:
    print("GREEN")
elif any(c in ("failure", "cancelled", "timed_out", "startup_failure") for c in conclusions):
    print("RED")
else:
    print("PENDING")
' "$REQUIRED_CHECK")"
case "$verdict" in
RED)
	# The watchdog's red verdict nobody executed: close, delete,
	# CALL OWNER - loud, and the sweep itself stays a hygiene exit
	# (the red fast-lane run is the verdict the owner reads, the
	# expiry close carries the comment, the janitor carries the
	# debris rule; the sweep only removes the dead time between
	# them).
	api PATCH "/pulls/${open_pr}" '{"state":"closed"}' >/dev/null || true
	if api DELETE "/git/refs/heads/${RUN_HEAD_BRANCH}" >/dev/null 2>&1; then
		echo "lane branch ${RUN_HEAD_BRANCH} deleted"
	else
		echo "lane branch ${RUN_HEAD_BRANCH} is already gone"
	fi
	echo "::error::the lane pull request #${open_pr} failed its required check - closed and the branch deleted by the lane merge sweep (no ship run was alive to execute the watchdog's verdict). CALL OWNER: read the red fast-lane run, decide the sweep."
	exit 0
	;;
GREEN)
	echo "required check green on ${head_sha:0:10} - the watchdog's direct-merge fallback or auto-merge owns the merge"
	;;
*)
	echo "required check still being judged on ${head_sha:0:10} - nothing to sweep"
	;;
esac
exit 0
