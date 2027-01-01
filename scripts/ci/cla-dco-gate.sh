#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: UNIX-only (Linux, macOS, BSD) - cosmostrix is a terminal tool,
# and this gate rides only POSIX curl/jq/python3.
#
# THE CLA/DCO ACCEPTANCE GATE (night-master-hardening-1)
#
# The legal foundation the dual-license offer stands on is the CLA
# (CLA.md section 6): every contribution must carry ONE of the two
# acceptance options - a Signed-off-by: line on every commit (DCO
# style), or the author's own "I have read the CLA and I agree"
# comment on the pull request. Before this lane the acceptance was
# verified by nothing - a PR without either could merge, leaving a
# chain-of-title hole in the commercial relicensing of that code.
# The zelynic sibling runs the same gate
# (github.com/oxyzenQ-systems/zelynic, night-master-hardening-1):
# the estate-wide standard, transplanted onto this repo's curl-only
# CI style (no gh CLI dependency - the lane-expiry and lane-janitor
# passes set the pattern).
#
# Exemptions, by design (the verdict function documents each):
#   - the owner's own PRs (the licensor needs no CLA with itself),
#   - bot-authored PRs (a bot cannot accept legal terms),
#   - the cla-exempt label (the owner-granted lane - grant it
#     deliberately: a labeled PR rides without the CLA check).
#
# Two modes, one verdict function:
#   live (CI):   PR_NUMBER + GITHUB_TOKEN (+ GITHUB_REPOSITORY) in the
#                environment; curl fetches the PR, its commits, and
#                its comments into a work dir, then the verdict runs
#                over the same JSON shapes the self-test drives.
#   --self-test: builds the fixture matrix in a temp dir and runs the
#                identical verdict function over every case - the
#                gate's own proof it is not vacuous (11 cases: the
#                three exemptions, the DCO pass, the comment pass,
#                the body pass, and the red shapes).
#
# Usage:
#   scripts/ci/cla-dco-gate.sh              # live mode (CI)
#   scripts/ci/cla-dco-gate.sh --self-test  # the verdict matrix
#
# Environment:
#   GITHUB_TOKEN       the Actions job token (pull-requests:read and
#                      issues:read are granted by the calling
#                      workflow; the gate reads, never writes)
#   GITHUB_REPOSITORY  the 'owner/name' repository
#   PR_NUMBER          the pull request being gated
#
# Exit codes: 0 the PR is accepted (or exempt); 1 the PR carries no
# acceptance - the gate is red; 2 usage or the API was refused.

set -Eeuo pipefail

# The acceptance comment CLA.md names - matched case-insensitively
# with whitespace squeezed (the contributor's phrasing must carry
# the exact words, never the exact casing).
ACCEPTANCE="i have read the cla and i agree"

# Exempt owner logins - the licensor party of the CLA itself.
OWNER_LOGINS="rezky_nightky oxyzenQ"

# The exemption label - the owner-granted lane.
EXEMPT_LABEL="cla-exempt"

# The live-mode EXIT trap runs after `live()` returns. Keep its path at
# script scope so `set -u` cannot invalidate a function-local variable
# before cleanup runs (the zylaxium night-cla-dco lesson, fc1b8a0: a
# function-local temp path left the EXIT trap an unbound variable - a
# passing verdict exited 1 and the temp dir leaked).
CLA_DCO_TMP_DIR=""

# ── the verdict function ────────────────────────────────────────────
# Reads pr.json, commits.json, comments.json from $1 and decides.
gate_verdict() {
	local dir="$1"
	local author body unsigned count i msg sha

	author="$(jq -r '.user.login' "${dir}/pr.json")"

	# Exemption 1: the owner is the licensor.
	for owner in $OWNER_LOGINS; do
		if [ "$author" = "$owner" ]; then
			echo "[PASS] owner PR (${author}): the licensor needs no CLA with itself"
			return 0
		fi
	done

	# Exemption 2: bots cannot accept legal terms.
	if [[ "$author" == *'[bot]' ]]; then
		echo "[PASS] bot PR (${author}): a bot cannot accept legal terms"
		return 0
	fi

	# Exemption 3: the owner-granted label lane.
	if jq -e --arg label "$EXEMPT_LABEL" \
		'.labels | map(.name) | index($label) != null' \
		"${dir}/pr.json" >/dev/null; then
		echo "[PASS] ${EXEMPT_LABEL} label: the owner-granted exemption lane"
		return 0
	fi

	# Acceptance option 1: the DCO sign-off on every commit.
	count="$(jq 'length' "${dir}/commits.json")"
	unsigned=0
	for ((i = 0; i < count; i++)); do
		msg="$(jq -r ".[${i}].commit.message" "${dir}/commits.json")"
		if ! grep -qE '^Signed-off-by: .+ <.+@.+>$' <<<"$msg"; then
			sha="$(jq -r ".[${i}].sha" "${dir}/commits.json")"
			echo "  missing Signed-off-by: commit ${sha:0:12}"
			unsigned=$((unsigned + 1))
		fi
	done
	if [ "$unsigned" -eq 0 ]; then
		echo "[PASS] DCO sign-off: every commit carries a Signed-off-by line"
		return 0
	fi

	# Acceptance option 2: the author's own agreeing comment or body.
	body="$(jq -r '.body // ""' "${dir}/pr.json")"
	if [ -n "$(normalize <<<"$body" | grep -F "$ACCEPTANCE" || true)" ]; then
		echo "[PASS] CLA acceptance: the PR body carries the agreeing words"
		return 0
	fi
	if author_commented_acceptance "${dir}" "$author"; then
		echo "[PASS] CLA acceptance: the author commented the agreeing words on the PR"
		return 0
	fi

	echo "::error::CLA/DCO acceptance missing on ${author}'s PR: ${unsigned} commit(s) lack Signed-off-by and no agreeing comment by the author"
	echo "[FAIL] no CLA/DCO acceptance - add one of the two options CLA.md section 6 names:"
	echo "       1. git commit --amend -s on every unsigned commit (git rebase --signoff <base> for a series)"
	echo "       2. comment exactly: I have read the CLA and I agree"
	return 1
}

normalize() {
	tr '[:upper:]' '[:lower:]' | tr -s '[:space:]' ' '
}

author_commented_acceptance() {
	local dir="$1" author="$2" n i commenter text
	n="$(jq 'length' "${dir}/comments.json")"
	for ((i = 0; i < n; i++)); do
		commenter="$(jq -r ".[${i}].user.login" "${dir}/comments.json")"
		[ "$commenter" = "$author" ] || continue
		text="$(jq -r ".[${i}].body" "${dir}/comments.json")"
		if [ -n "$(normalize <<<"$text" | grep -F "$ACCEPTANCE" || true)" ]; then
			return 0
		fi
	done
	return 1
}

# ── self-test mode: the fixture matrix ──────────────────────────────
self_test() {
	local tmp fail_count=0 pass_count=0
	tmp="$(mktemp -d)"
	trap 'rm -rf "$tmp"' RETURN

	fixture() { # name author labels_json body commits_json comments_json expect
		local name="$1" author="$2" labels="$3" body="$4" commits="$5" comments="$6" expect="$7"
		local dir="${tmp}/${name}"
		mkdir -p "${dir}"
		printf '{"user":{"login":"%s"},"body":%s,"labels":%s}\n' \
			"$author" "${body:-null}" "$labels" >"${dir}/pr.json"
		printf '%s' "$commits" >"${dir}/commits.json"
		printf '%s' "$comments" >"${dir}/comments.json"
		local out rc=0
		out="$(gate_verdict "$dir")" || rc=$?
		if [ "$rc" -eq 0 ] && [ "$expect" = pass ]; then
			echo "  PASS-case ${name}: $(echo "$out" | head -1)"
			pass_count=$((pass_count + 1))
		elif [ "$rc" -ne 0 ] && [ "$expect" = fail ]; then
			echo "  FAIL-case ${name}: verdict red as expected"
			pass_count=$((pass_count + 1))
		else
			echo "  UNEXPECTED ${name}: expected ${expect}, got rc=${rc}"
			fail_count=$((fail_count + 1))
		fi
	}

	local signed='[{"sha":"aaaa1111aaaa","commit":{"message":"fix: one\n\nSigned-off-by: Dev <dev@example.com>"}}]'
	local unsigned='[{"sha":"bbbb2222bbbb","commit":{"message":"fix: no sign-off here"}}]'
	local mixed='[{"sha":"cccc3333cccc","commit":{"message":"fix: signed\n\nSigned-off-by: Dev <dev@example.com>"}},{"sha":"dddd4444dddd","commit":{"message":"fix: unsigned"}}]'
	local empty_comments='[]'
	local accepted='[{"user":{"login":"dev"},"body":"I HAVE READ the CLA and I agree"}]'
	local stranger='[{"user":{"login":"someone-else"},"body":"I have read the CLA and I agree"}]'

	fixture owner-pr rezky_nightky '[]' 'null' "$unsigned" "$empty_comments" pass
	fixture owner-pr-2 oxyzenQ '[]' 'null' "$unsigned" "$empty_comments" pass
	fixture bot-pr 'dependabot[bot]' '[]' 'null' "$unsigned" "$empty_comments" pass
	fixture label-pr dev '[{"name":"cla-exempt"}]' 'null' "$unsigned" "$empty_comments" pass
	fixture signed-pr dev '[]' 'null' "$signed" "$empty_comments" pass
	fixture mixed-comment-pr dev '[]' 'null' "$mixed" "$accepted" pass
	fixture unsigned-fail dev '[]' 'null' "$unsigned" "$empty_comments" fail
	fixture comment-pr dev '[]' 'null' "$unsigned" "$accepted" pass
	fixture body-pr dev '[]' '"please merge, I have read the CLA and I agree"' "$unsigned" "$empty_comments" pass
	fixture stranger-fail dev '[]' 'null' "$unsigned" "$stranger" fail
	fixture mixed-no-comment-fail dev '[]' 'null' "$mixed" "$empty_comments" fail

	echo "self-test: ${pass_count} passed, ${fail_count} failed (11 cases)"
	[ "$fail_count" -eq 0 ]
}

# ── live mode: fetch the PR shapes, then the same verdict ───────────
live() {
	for var in PR_NUMBER GITHUB_TOKEN GITHUB_REPOSITORY; do
		if [ -z "${!var:-}" ]; then
			echo "::error::live mode needs ${var} in the environment (the CI workflow sets all three)"
			exit 2
		fi
	done
	CLA_DCO_TMP_DIR="$(mktemp -d)"
	trap 'rm -rf "$CLA_DCO_TMP_DIR"' EXIT
	# The curl retry contract (the lane-expiry pattern): a refused
	# read is a dead gate, never a silent pass. The commit list pages
	# at 100; a PR beyond 250 commits is a shape this gate has never
	# seen and the length check below says so loudly.
	api() { # api <path> - one authenticated GET into stdout
		curl -sS --fail-with-body --retry 5 --retry-delay 5 \
			-H "Authorization: Bearer ${GITHUB_TOKEN}" \
			-H "Accept: application/vnd.github+json" \
			"https://api.github.com/repos/${GITHUB_REPOSITORY}${1}"
	}
	api "/pulls/${PR_NUMBER}" >"${CLA_DCO_TMP_DIR}/pr.json"
	api "/pulls/${PR_NUMBER}/commits?per_page=100" >"${CLA_DCO_TMP_DIR}/commits.json"
	api "/issues/${PR_NUMBER}/comments?per_page=100" >"${CLA_DCO_TMP_DIR}/comments.json"
	# night-oQs-1: one page is all this gate reads. A full page means
	# commits beyond it would go unchecked, so the gate refuses instead.
	if [ "$(jq 'length' "${CLA_DCO_TMP_DIR}/commits.json")" -ge 100 ]; then
		echo "CLA/DCO gate: PR #${PR_NUMBER} reaches the 100-commit page limit - the gate reads one page and will not pass a PR it has not read. Split the pull request."
		exit 1
	fi
	echo "CLA/DCO gate: PR #${PR_NUMBER} - $(jq 'length' "${CLA_DCO_TMP_DIR}/commits.json") commit(s), $(jq 'length' "${CLA_DCO_TMP_DIR}/comments.json") comment(s)"
	gate_verdict "$CLA_DCO_TMP_DIR"
}

case "${1:-}" in
--self-test)
	self_test
	;;
"")
	live
	;;
*)
	echo "usage: $0 [--self-test]" >&2
	exit 2
	;;
esac
