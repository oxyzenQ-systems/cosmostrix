#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: UNIX-only (Linux, macOS, BSD) - cosmostrix is a terminal tool,
# and this script rides only POSIX curl/git/python3.
#
# THE SHIP LANE ORCHESTRA (night-independent-4): the zero-secret
# replacement for the retired MAINTENANCE_PAT bypass push. The owner
# emptied the ruleset bypass list and deleted the stored PAT, so the
# old direct push to main can never evaluate as an allowed actor
# again - and it must not, that was the whole point. This script
# ships the validated dependency lane through the same wall every
# human ships through: a lane pull request.
#
# The design is the zejtron night-independent-4 contract, ported to
# this repository's names (the required check this repo's ruleset
# pins, the lane branch family, and the merge method the estate's
# ruleset allows).
#
# The two GitHub facts the design rides:
#
# 1. A pull request the job token (GITHUB_TOKEN) opens lands its
#    pull_request events in the APPROVAL-REQUIRED state - a user
#    with write access would have to click "Approve workflows to
#    run" before any pull_request lane starts. That click is exactly
#    the manual step this lane exists to remove, so the ship
#    approves the pending run itself - and it MUST: the ruleset
#    counts a required check only when it comes from the pull
#    request's own check suite, so a dispatched green run alone
#    leaves the pull request blocked. The dispatched run stays as
#    the backstop that reports even when the approval is refused.
#
# 2. Auto-merge (armed below, MERGE - one of the two methods the
#    ruleset allows) is evaluated server-side: it fires the moment
#    the required check on the pull request concludes green, with no
#    human in the loop. The owner's Sunday verdict is then: green
#    merges (and the watchdog deletes the branch the moment it
#    observes the merge - night-independent-9, the PR #28 lesson:
#    GitHub's "Automatically delete head branches" setting never
#    fires for a job-token merge; night-independent-10, the PR #29
#    lesson: the window must cover the lane's full arming-to-merge
#    latency - the approved check STARTED ten minutes late and the
#    merge landed 15-20 minutes after arming, so the old 720s window
#    died before the merge it exists to observe, and the lane merge
#    sweep watcher now deletes the branch within minutes of any
#    merge that lands after even the raised window), red closes,
#    nothing waits.
#
# The never-linger law: a failed pass may leave a lane pull request
# or a lane branch behind - the supersede step closes and deletes
# every stale one before this pass ships, so at most one lane pull
# request exists at any time and a red Sunday never stacks debris.
# The third state - a pull request that is neither merged nor red -
# has a daily owner since night-independent-8: the lane janitor
# (lane-janitor.yml, scripts/ci/lane-expiry.sh +
# scripts/ci/lane-janitor.sh) closes any open lane pull request past
# its TTL (one day by default) and sweeps every lane branch no open
# pull request claims, so nothing waits for the next Sunday.
#
# The script must run from the repository root of the checked-out
# default branch with the lane commit already made (it pushes the
# committed HEAD); the workflow owns the git plumbing on the tree,
# this file owns the shipping lifecycle.
#
# Usage:
#   scripts/ci/ship-dependency-lane.sh \
#     --head <lane branch> --base <default branch> \
#     --title <pull request title> --body-file <path>
#
# Environment:
#   GITHUB_TOKEN      the Actions job token (contents/pull-requests/
#                     actions write are granted by the calling job)
#   GITHUB_REPOSITORY the 'owner/name' repository
#
# Exit codes: 0 merged or armed; 1 the lane failed its required check
# (pull request closed, branch deleted, CALL OWNER); 2 usage.

set -Eeuo pipefail

head_branch=""
base_branch=""
pr_title=""
body_file=""
while [[ $# -gt 0 ]]; do
	case "$1" in
	--head)
		head_branch="${2:?}"
		shift 2
		;;
	--base)
		base_branch="${2:?}"
		shift 2
		;;
	--title)
		pr_title="${2:?}"
		shift 2
		;;
	--body-file)
		body_file="${2:?}"
		shift 2
		;;
	*)
		echo "error: unknown argument: $1" >&2
		exit 2
		;;
	esac
done

if [[ -z "$head_branch" || -z "$base_branch" || -z "$pr_title" || -z "$body_file" ]]; then
	echo "error: --head, --base, --title and --body-file are all required" >&2
	exit 2
fi

: "${GITHUB_TOKEN:?GITHUB_TOKEN must be set}"
: "${GITHUB_REPOSITORY:?GITHUB_REPOSITORY must be set}"

API="https://api.github.com/repos/${GITHUB_REPOSITORY}"
# The lane family every supersede step treats as its own - the same
# regex the expiry pass and the janitor judge (the branch spelling
# belongs to this script; the workflow passes it through). The exact
# dated shape, so a human branch can never collide with the family
# by prefix luck (night-master-infra-1, the zylaxium lane law).
LANE_FAMILY_REGEX='chore/(rust-)?deps-[0-9]{4}-[0-9]{2}-[0-9]{2}'
# The quality ruleset's one required status check - the check job's
# display name in ci.yml (a reader can copy the name into a
# terminal). The watchdog reads this context off the lane commit.
REQUIRED_CHECK="build.sh check-all -q"
# The watchdog window must cover the lane's whole arming-to-merge
# latency, not just the check's own run time. Measured on this
# estate (night-independent-10, the PR #29 lesson, 2026-12-15): the
# approved pull_request run STARTED ten minutes after the pull
# request opened (the Actions queue, not the check), and the same
# day's three lanes merged 15-20 minutes after arming - while the
# old default window (720s) died at minute 12, three minutes before
# the merge it exists to observe, so the merged-path delete
# (night-independent-9) never ran and the branch lingered until the
# janitor a day later. 2400s (40 minutes) covers the PR #29-day
# measured worst (20.5 minutes) with queue-delay and cold-cache
# margin; the ship job's timeout-minutes rides to 45 with it. The
# window is still a window, and the PR #32 lesson (2026-12-18) rode
# the far tail: the required check concluded about two hours after
# arming, the watchdog died at minute 40, and the merge landed
# unobserved. The residual - a merge that lands after even this
# window - is the lane merge sweep watcher's (night-independent-10)
# and the janitor's to own: the sweep deletes the branch from its
# workflow_run event when GitHub delivers one, its ten-minute
# scheduled orphan pass when it does not (night-master-infra-1,
# the PR #32 fix), and the daily janitor is the last seat - the
# branch never outlives the day.
WATCHDOG_TIMEOUT="${WATCHDOG_TIMEOUT:-2400}"
POLL_INTERVAL="${POLL_INTERVAL:-30}"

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

json_value() { # json_value <python-expression> - reads JSON on stdin
	python3 -c "
import json, sys
try:
    data = json.load(sys.stdin)
    print($1)
except Exception:
    pass
" 2>/dev/null
}

echo "== The supersede pass (the never-linger law) =="
# Close every open lane pull request a previous pass left behind,
# then delete every stale lane branch on the remote. The current
# pass's branch has not been pushed yet, so it can never supersede
# itself.
api GET "/pulls?state=open&per_page=100" |
	python3 -c '
import json, re, sys
family = re.compile(sys.argv[1])
for pr in json.load(sys.stdin):
    if family.fullmatch(pr["head"]["ref"]):
        print(pr["number"])
' "$LANE_FAMILY_REGEX" |
	while read -r stale_pr; do
		echo "closing stale lane pull request #${stale_pr}"
		api PATCH "/pulls/${stale_pr}" '{"state":"closed"}' >/dev/null || true
	done

git ls-remote --heads origin |
	awk -v re="^refs/heads/${LANE_FAMILY_REGEX}$" '$2 ~ re {print $2}' |
	while read -r stale_ref; do
		echo "deleting stale lane branch ${stale_ref#refs/heads/}"
		git push origin --delete "${stale_ref#refs/heads/}" >/dev/null 2>&1 || true
	done

echo "== Pushing the lane branch ${head_branch} =="
git push origin "HEAD:refs/heads/${head_branch}"

echo "== Opening the lane pull request =="
pr_json="$(python3 -c '
import json, sys
print(json.dumps({
    "title": sys.argv[1],
    "head": sys.argv[2],
    "base": sys.argv[3],
    "body": open(sys.argv[4]).read(),
    "maintainer_can_modify": True,
}))
' "$pr_title" "$head_branch" "$base_branch" "$body_file")"
created="$(api POST /pulls "$pr_json")"
pr_number="$(printf '%s' "$created" | json_value 'data["number"]')"
pr_node="$(printf '%s' "$created" | json_value 'data["node_id"]')"
head_sha="$(printf '%s' "$created" | json_value 'data["head"]["sha"]')"
if [[ -z "$pr_number" || -z "$pr_node" || -z "$head_sha" ]]; then
	echo "error: the pull request was created but the answer could not be read" >&2
	exit 1
fi
echo "lane pull request #${pr_number}: ${GITHUB_REPOSITORY} head ${head_sha:0:10}"

echo "== Approving the pending pull_request run =="
# The required check must come from the pull request's OWN check
# suite: a check run on the head SHA from any other event (a
# dispatch, a push) is ignored by the ruleset's evaluation - proven
# live in the zejtron fleet: a dispatched green run left the lane
# pull request blocked with 'Required status check "build.sh
# check-all -q" is expected'. The pull_request events a job-token
# pull request creates land in the APPROVAL-REQUIRED state, so the
# ship approves them itself - the one actions:write use that turns
# the pending run into the check the ruleset counts. The dispatched
# run below stays as the belt-and-braces backstop that reports even
# when the approval is refused.
api GET "/actions/runs?branch=${head_branch}&per_page=20" |
	python3 -c '
import json, sys
for run in json.load(sys.stdin).get("workflow_runs", []):
    if run["event"] == "pull_request" and run["status"] == "action_required":
        print(run["id"])
' |
	while read -r pending_run; do
		if api POST "/actions/runs/${pending_run}/approve" >/dev/null 2>&1; then
			echo "approved pending pull_request run ${pending_run}"
		else
			echo "approval of pull_request run ${pending_run} was refused - the dispatched run below is the backstop"
		fi
	done

echo "== Dispatching the fast lane on ${head_branch} =="
# workflow_dispatch always creates runs (the documented exception to
# the job-token recursion rule); the run is the same check-all gate
# on the exact lane tree, and its job name is the required check.
# ci.yml carries the workflow_dispatch trigger for exactly this
# call (night-independent-4: the trigger was absent in cosmostrix
# before this contract landed - the fast lane could not be
# dispatched at all).
api POST "/actions/workflows/ci.yml/dispatches" "{\"ref\":\"${head_branch}\"}" >/dev/null
echo "fast lane dispatched on ${head_branch}"

echo "== Arming auto-merge (MERGE) =="
# Armed server-side: GitHub merges the pull request by itself the
# moment the required check on the head commit concludes green. If
# arming is refused (a race the watchdog's direct-merge fallback
# owns), the lane still ships - the error is loud, not fatal.
if ! curl -sS --fail-with-body --retry 5 --retry-delay 5 -X POST \
	-H "Authorization: Bearer ${GITHUB_TOKEN}" \
	-H "Content-Type: application/json" \
	-d "$(python3 -c '
import json, sys
print(json.dumps({
    "query": """mutation {
      enablePullRequestAutoMerge(input: {pullRequestId: "%s", mergeMethod: MERGE}) {
        pullRequest { number autoMergeRequest { enabledAt } }
      }
    }""" % sys.argv[1],
}))
' "$pr_node")" https://api.github.com/graphql; then
	echo "::warning::auto-merge arming was refused - the watchdog direct-merge fallback owns the merge"
fi

echo "== The watchdog (green merges, red closes) =="
# Polls the lane pull request: merged means done; a green required
# check that auto-merge somehow did not merge means merge directly
# (the ruleset evaluates a direct merge identically); a concluded
# non-green required check means close the pull request, delete the
# branch, and fail the lane loudly (CALL OWNER - the owner decides
# the sweep, never the bot). A timeout leaves the armed pull request
# standing: auto-merge is server-side and needs no live workflow.
#
# The merged-path delete (night-independent-9, the PR #28 lesson,
# 2026-12-15): GitHub's "Automatically delete head branches" repo
# setting never fires for a merge the job token performs (the
# janitor's own header documents the fact - an app installation
# token is not a user), so a green Sunday leaves the lane branch
# standing until the next janitor pass a day later, and the owner
# reads it as manual work owed. The watchdog deletes the branch
# with its own hand the moment it observes the merge - both merged
# exits (auto-merge observed, direct-merge fallback) run the same
# delete_branch helper as the red path. The timeout exit does NOT:
# there the pull request is still open, the branch is still its
# head, and the janitor owns everything once the pull request
# concludes (the tip-age guard protects a young branch from any
# racing pass).
delete_branch() { # delete_branch - removes the lane head branch
	# The git refs endpoint owns the nested-name law (the janitor's
	# header documents the fact; proven live on the sibling estate,
	# zejtron run 48813091625, and re-proven here on 2026-12-15:
	# DELETE /branches/<nested> answers 404 for the lane's nested
	# name while DELETE /git/refs/heads/<nested> answers 204 - the
	# old /branches/ shape never deleted anything, so even a merge
	# the watchdog did observe could not clean up after itself).
	if api DELETE "/git/refs/heads/${head_branch}" >/dev/null 2>&1; then
		echo "lane branch ${head_branch} deleted after the merge"
	else
		# Loud, not fatal: the merge already landed on the base, so
		# the branch is debris the merge sweep and the janitor own -
		# a refused delete must never fail a green Sunday.
		echo "::warning::lane branch ${head_branch} delete was refused - the lane merge sweep and janitor sweep it"
	fi
}
deadline=$(($(date +%s) + WATCHDOG_TIMEOUT))
green_polls=0
while :; do
	state="$(api GET "/pulls/${pr_number}")"
	if [[ -n "$(printf '%s' "$state" | json_value 'data.get("merged_at") or ""')" ]]; then
		echo "the lane pull request #${pr_number} is merged"
		delete_branch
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
	GREEN)
		green_polls=$((green_polls + 1))
		if ((green_polls >= 3)); then
			merge_attempt="$(api PUT "/pulls/${pr_number}/merge" \
				'{"merge_method":"merge"}' 2>&1 || true)"
			if printf '%s' "$merge_attempt" | json_value 'bool(data.get("merged"))' | grep -q True; then
				echo "merged the lane pull request #${pr_number} directly (auto-merge did not fire)"
				delete_branch
				exit 0
			fi
			echo "direct merge deferred (auto-merge still pending): ${merge_attempt}"
		else
			echo "required check is green, waiting for auto-merge (poll ${green_polls})"
		fi
		;;
	RED)
		api PATCH "/pulls/${pr_number}" '{"state":"closed"}' >/dev/null || true
		delete_branch
		echo "::error::the lane pull request #${pr_number} failed its required check - closed and the branch deleted. CALL OWNER: read the red fast-lane run, decide the sweep."
		exit 1
		;;
	PENDING)
		echo "required check pending on ${head_sha:0:10}"
		;;
	esac
	if (($(date +%s) >= deadline)); then
		echo "watchdog timeout after ${WATCHDOG_TIMEOUT}s - auto-merge stays armed server-side;"
		echo "pull request #${pr_number} merges itself when the required check concludes"
		exit 0
	fi
	sleep "$POLL_INTERVAL"
done
