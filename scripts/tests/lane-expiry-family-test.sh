#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
#
# lane-expiry family filter unit tests (night-master-infra-1, the
# honest proof battery): synthetic queue shapes against the exact
# family predicate the lane-expiry engine carries, the exact
# fail-closed age clock, and the expiry-comment JSON construction.
set -uo pipefail

LANE_FAMILY_REGEX='chore/(rust-)?deps-[0-9]{4}-[0-9]{2}-[0-9]{2}'
PASS=0
FAIL=0

check() {
    local name="$1" expected="$2" got="$3"
    if [ "$expected" = "$got" ]; then
        echo "PASS  $name"
        PASS=$((PASS + 1))
    else
        echo "FAIL  $name  expected=$expected got=$got"
        FAIL=$((FAIL + 1))
    fi
}

# The exact family predicate from scripts/ci/lane-expiry.sh, verbatim.
family_filter() {
    local queue="$1"
    printf '%s' "$queue" |
        python3 -c '
import json, re, sys
family = re.compile(sys.argv[1])
for pr in json.load(sys.stdin):
    if family.fullmatch(pr["head"]["ref"]):
        print(pr["number"], pr["head"]["ref"], pr["draft"], pr["created_at"])
' "$LANE_FAMILY_REGEX"
}

# The exact fail-closed age clock from scripts/ci/lane-expiry.sh,
# verbatim.
age_of() {
    python3 -c '
import datetime, sys
try:
    created = datetime.datetime.fromisoformat(
        sys.argv[1].replace("Z", "+00:00"))
    print(int((datetime.datetime.now(datetime.timezone.utc) - created).total_seconds()))
except Exception:
    pass
' "$1" 2>/dev/null
}

old=$(date -u -d '30 hours ago' +%Y-%m-%dT%H:%M:%SZ)
fresh=$(date -u -d '2 hours ago' +%Y-%m-%dT%H:%M:%SZ)

queue="[
  {\"number\": 101, \"head\": {\"ref\": \"chore/deps-2026-12-13\"}, \"draft\": false, \"created_at\": \"$old\"},
  {\"number\": 102, \"head\": {\"ref\": \"chore/rust-deps-2026-12-13\"}, \"draft\": false, \"created_at\": \"$old\"},
  {\"number\": 103, \"head\": {\"ref\": \"night-master-infra-1\"}, \"draft\": false, \"created_at\": \"$old\"},
  {\"number\": 104, \"head\": {\"ref\": \"chore/deps-2026-12-13\"}, \"draft\": false, \"created_at\": \"$fresh\"},
  {\"number\": 105, \"head\": {\"ref\": \"dev\"}, \"draft\": false, \"created_at\": \"$old\"},
  {\"number\": 106, \"head\": {\"ref\": \"chore/deps-typo-2026-13-01\"}, \"draft\": false, \"created_at\": \"$old\"},
  {\"number\": 107, \"head\": {\"ref\": \"chore/deps-2026-12-13\"}, \"draft\": true, \"created_at\": \"$old\"}
]"

# 1: the family predicate matches every family member (both
# namespaces, fresh or old, draft or not) - the age and draft guards
# are the engine's separate seats, proven below.
got=$(family_filter "$queue" | awk '{print $1}' | paste -sd, -)
check "family predicate matches every family member" "101,102,104,107" "$got"

# 2: the matched refs are exactly the two weekly namespaces.
got=$(family_filter "$queue" | awk '$1 == 101 || $1 == 102 {print $2}' | paste -sd, -)
check "matched refs are the weekly namespaces" "chore/deps-2026-12-13,chore/rust-deps-2026-12-13" "$got"

# 3: the draft flag rides the row (the engine's parking-brake guard
# keeps an expired draft).
got=$(family_filter "$queue" | awk '$1 == 107 {print $3}')
check "the draft flag rides the row for the parking-brake guard" "True" "$got"

# 4: the age clock proves the old rows past the one-day TTL.
got=$(age_of "$old" | awk '{print ($1 >= 86400) ? "expired" : "fresh"}')
check "30-hour-old creation time reads past the 86400s TTL" "expired" "$got"

# 5: the age clock keeps a fresh row inside its day.
got=$(age_of "$fresh" | awk '{print ($1 < 86400) ? "kept" : "expired"}')
check "2-hour-old creation time stays inside the TTL" "kept" "$got"

# 6: an unparsable clock reads as empty - never expire what cannot
# be proven old (the fail-closed law).
got=$(age_of "not-a-timestamp" | wc -l)
check "unparsable clock reads empty (fail-closed)" "0" "$got"

# 7: the expiry-comment JSON construction is valid JSON.
comment_json="$(python3 -c '
import json, sys
print(json.dumps({
    "body": (
        "The weekly lane expired: open for {age}s, past the {ttl}s expiry"
        " TTL, with no green merge and no red close."
    ).format(age=sys.argv[1], ttl=sys.argv[2]),
}))
' 108000 86400)"
got=$(printf '%s' "$comment_json" | jq -r '.body' | grep -c "open for 108000s")
check "expiry comment JSON round-trips" "1" "$got"

echo ""
echo "passed: $PASS, failed: $FAIL"
[ "$FAIL" -eq 0 ]
