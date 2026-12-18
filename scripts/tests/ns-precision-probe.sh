#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
#
# The nanosecond-precision probe battery (night-master-infra-1 /
# night-masterclass-branding-1, the 2026-12-18 verification pass):
# compiles scripts/tests/ns-precision-probe.rs with the pinned
# toolchain (no dependencies, no repo build required) and runs it.
#
# What it proves, live on the machine it runs on:
#   - consecutive Instant readings differ by real nanosecond-scale
#     values with many distinct results - a microsecond- or
#     millisecond-granular clock fails the two assertions (the
#     "gimmick" discriminator);
#   - Duration::as_nanos round-trips exactly;
#   - the f64 nanos conversion the repo's math uses is integer-exact
#     over seconds-scale deltas (inside the 2^53 ns wall);
#   - the io_recovery write-latency pattern (Instant -> elapsed ->
#     as_nanos as u64) yields real sub-microsecond values.
#
# Exit 0 = nanosecond precision is real; nonzero = the claim is a
# gimmick on this platform (the assertions name the failure).

set -Eeuo pipefail

# The pinned toolchain may live outside PATH on a runner or a fresh
# shell - the standard rustup env hook first, then a plain PATH ride.
if [ -f "${HOME}/.cargo/env" ]; then
	# shellcheck disable=SC1091
	. "${HOME}/.cargo/env"
fi

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
out="$(mktemp /tmp/ns-precision-probe.XXXXXX)"
trap 'rm -f "$out"' EXIT

if ! rustc -O "$script_dir/ns-precision-probe.rs" -o "$out" 2>"$out.err"; then
	cat "$out.err" >&2
	echo "::error::the nanosecond-precision probe failed to compile"
	exit 1
fi
rm -f "$out.err"

"$out"
