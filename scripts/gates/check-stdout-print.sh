#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# PLATFORM: UNIX-only (Linux, macOS, BSD). Optimal for Unix-like
#   systems only; not for Windows cmd.exe or PowerShell (use WSL or
#   Git Bash on Windows).
#
# COSMOSTRIX STDOUT PRINT GATE (night-oQs-1)
#
# Every byte the binary writes to stdout goes through the safe print
# macros - println_safe! for a line, print_safe! for a bare fragment -
# never through std's print!/println!.
#
# Why (a crash class, found live): Rust ignores SIGPIPE by design, so
# when a reader closes the pipe early (`cosmostrix --list-scenes | head
# -n 1`), the next stdout write returns EPIPE. std's print! macro
# PANICS on a failed write (exit 101, a panic trace on stderr); the
# safe macros discard the write error, the report is silently truncated
# at the pipe boundary, and the process exits with its intended code -
# the standard Unix CLI behavior for a closed reader. The owner's hunt
# of 2026-09-04 (v100.0.0-nightly.1) introduced println_safe! for every
# piped surface and named the law in its doc comment; eight raw print!
# calls survived it because nothing enforced the law. This gate is the
# enforcement, so the class cannot come back one call at a time.
#
# Scope: every .rs file under src/ (recursive). build.rs is out of
# scope on purpose - its println! calls are cargo: directives, the
# build-script protocol itself. Test modules are in scope too: a test
# that prints to stdout pollutes the harness output and has the same
# EPIPE shape under `cargo test -- --nocapture | head`.
#
# A raw print is std's print!/println!, bare or std-qualified, anywhere
# in a line's code. The character before the macro name must not be an
# identifier character, so eprintln!/eprint! (stderr's own family) and
# identifiers such as sprint! never match. Comment lines are skipped -
# prose may NAME the macro it bans.
#
# Exemptions: none. The safe macros live in src/output/mod.rs, which
# defines them with write_fmt (not print!), so the law's own home is
# clean by construction.
#
# Usage:
#   bash scripts/gates/check-stdout-print.sh            # scan (exit 1 on a hit)
#   bash scripts/gates/check-stdout-print.sh --self-test  # fixture matrix
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

RAW_PRINT_RE='(^|[^A-Za-z0-9_])(std::)?(print|println)!\('

# scan_paths <file>...: one grep pass over the files (always
# filename-prefixed, so one file and many files print the same shape);
# comment lines are dropped by one awk pass. A no-match grep exits 1,
# which is the clean case here, not a failure. Prints one FAIL row per
# raw print: "FAIL STDOUT-PRINT <file>:<line>: <code>".
scan_paths() {
	{ grep -nHE "$RAW_PRINT_RE" -- "$@" || true; } |
		awk -F: '
			{
				text = $0
				sub(/^[^:]*:[0-9]+:/, "", text)
				if (text ~ /^[[:space:]]*\/\//) next
				sub(/^[[:space:]]+/, "", text)
				print "FAIL STDOUT-PRINT " $1 ":" $2 ": " text
			}'
}

# count_rows: the number of FAIL rows on stdin (0 when there are none).
count_rows() {
	grep -c '^FAIL STDOUT-PRINT ' || true
}

# print_with_remedy: each FAIL row followed by the fix.
print_with_remedy() {
	local row
	while IFS= read -r row; do
		echo "$row"
		echo "      a raw print! panics on EPIPE (exit 101) when a pipe reader exits early;"
		echo "      use println_safe! (a line) or print_safe! (a bare fragment) from crate::output"
	done
}

self_test() {
	local tmp f i got
	tmp="$(mktemp -d)"
	trap 'rm -rf "$tmp"' RETURN
	f="${tmp}/fixture.rs"

	# Every fixture is a full file body; expected is 0 (pass) or
	# non-zero (reject).
	local -a names expect bodies
	names=()
	expect=()
	bodies=()
	add() {
		names+=("$1")
		expect+=("$2")
		bodies+=("$3")
	}
	add "safe macros only" 0 'fn main() {
    println_safe!("{}", 1);
    print_safe!("{}", 2);
    eprintln_safe!("{}", 3);
}'
	add "raw println!" 1 'fn main() {
    println!("{}", 1);
}'
	add "raw print!, indented" 1 'fn main() {
    if true {
        print!("{}", 2);
    }
}'
	add "raw println! after code on the same line" 1 'fn main() {
    if true { println!("x"); }
}'
	add "std-qualified raw print" 1 'fn main() {
    std::println!("x");
}'
	add "comment naming the banned macro" 0 '// println! panics on EPIPE; use println_safe!.
/// print! is banned here.
fn main() {}'
	add "stderr eprint family is not stdout" 0 'fn main() {
    eprint!("{}", 1);
    eprintln!("{}", 2);
    if true { eprintln!("x"); }
}'
	add "macro invocation with a bang-like identifier" 0 'fn main() {
    let _ = sprint!("x");
    let _ = my_println!("y");
}'

	local passed=0 failed=0
	for i in "${!names[@]}"; do
		printf '%s\n' "${bodies[$i]}" >"$f"
		got=0
		got="$(scan_paths "$f" | count_rows)"
		if { [ "${expect[$i]}" -eq 0 ] && [ "$got" -eq 0 ]; } ||
			{ [ "${expect[$i]}" -ne 0 ] && [ "$got" -ne 0 ]; }; then
			passed=$((passed + 1))
			echo "  PASS  ${names[$i]}"
		else
			failed=$((failed + 1))
			echo "  FAIL  ${names[$i]} (expected $([ "${expect[$i]}" -eq 0 ] && echo pass || echo reject), got $([ "$got" -eq 0 ] && echo pass || echo reject))"
		fi
	done
	echo "stdout print gate fixture matrix: ${passed} passed, ${failed} failed"
	[ "$failed" -eq 0 ]
}

case "${1:-}" in
--self-test)
	self_test
	;;
--help | -h)
	sed -n '/^# Usage:/,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
	;;
-*)
	echo "ERROR: unknown option '${1}' (expected --self-test or --help)" >&2
	exit 2
	;;
*)
	mapfile -t files < <(find src -name '*.rs' -type f | sort)
	rows="$(scan_paths "${files[@]}")"
	total="$(printf '%s' "$rows" | count_rows)"
	if [ "$total" -gt 0 ]; then
		printf '%s\n' "$rows" | print_with_remedy
		echo "FAIL: ${total} raw stdout print! call(s) under src/ - every stdout write rides println_safe! / print_safe! (night-oQs-1)"
		exit 1
	fi
	echo "OK: no raw stdout print! under src/ - every stdout write rides the safe print macros"
	;;
esac
