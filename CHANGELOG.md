# Changelog
<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

cosmostrix uses [SemVer](https://semver.org/). Git tags use a leading `v` (e.g. `v50.0.0`).

The changelog is split into per-era files so this one stays navigable
(first pass plus completion, both in NIGHT-docs-1; the former
monolith carried every entry since v50.0.0-beta.6 inside a single
Unreleased section, and the stable bump of 2026-09-14 never cut it):

- Unreleased (post-v100.0.6 work, 2026-10-10 onward) — this file, below.
- [CHANGELOG-V100.0.6-ERA.md](docs/archive/CHANGELOG-V100.0.6-ERA.md) — the v100.0.x patch line that carried v100.0.0 stable through v100.0.6: the post-stable maintenance arc (2026-09-14 to 2026-10-10).
- [CHANGELOG-V100-ERA.md](docs/archive/CHANGELOG-V100-ERA.md) — the v100 line that built v100.0.0 stable: the nightly.1 hunts (2026-09-04 to 2026-09-10), the beta.1 long-horizon hardening (2026-09-10 to 2026-09-14), and the rc.1 candidate (2026-09-14).
- [CHANGELOG-V80-ERA.md](docs/archive/CHANGELOG-V80-ERA.md) — the v80 line: S-master hunts, the crystal dragon, and the Z-master harmony campaigns (2026-08-30 to 2026-09-03).
- [CHANGELOG-V50-ERA.md](docs/archive/CHANGELOG-V50-ERA.md) — the v50.0.0 pre-release line plus the condensed v13-v25 releases.
- [Pre-v13 archive](docs/archive/CHANGELOG_PRE_V13.md) — pre-v13 history (v2 to v12).

All four era files moved under `docs/archive/` (the first three in
NIGHT-dinner-4, the v100.0.6 patch era in night-improve-5 — the root
stays a single live `CHANGELOG.md`, exactly like every other
historical record).

The condensed origin story stays at the bottom of this file. The
`## v4.0.0` and `## v3.9.0` headings are tripwire-locked by
`test/docs_tests/metadata.rs` and must remain in this file (see the
tripwire note in the pre-v13 archive).

---

## Released

v100.5.0

v100.4.0

v100.3.3

v100.3.2

v100.3.1

v100.3.0

v100.2.2

v100.2.1

v100.2.0

v100.2.0-rc.1

v100.1.4

v100.1.4-rc.1

v100.1.3

v100.1.3-dragon.2

v100.1.3-dragon.1

v100.1.2

v100.1.2-night.2

v100.1.2-night.1

v100.1.1

v100.1.0

v100.1.0-night.2

v100.1.0-night.1

v100.0.17
v100.0.16
v100.0.15
v100.0.14
v100.0.13
v100.0.12
v100.0.11
v100.0.10
v100.0.10-night.1
v100.0.9
v100.0.8

## Unreleased

The next release cycle starts here: entries land in this section as
they merge, and move to a per-era archive file under `docs/archive/`
when the version line closes.

### branding: night-roundmaster-1 - the owner's upgraded artwork takes the master seat with the house rounding (2027-01-01)

The owner picked and uploaded the upgraded logo artwork and directed
the rounded-corner production refresh ahead of the LTS release: the
conversion follows the documented house recipe (`assets/tools.md`),
and the mask is the selected master's own alpha channel reused
verbatim, so the corner geometry is byte-identical to the state it
replaces (3,824 transparent pixels, 956 per corner, no intermediate
alpha) and no artwork byte was redrawn. The refreshed master (blob
`6abde57e5ef4c5090383ac58deac2469d0a357c8`) takes over the active
asset and its byte-identical evidence mirror in one commit; the
finalized 2026-11-01 master retires verbatim into
`IP-EVIDENCE/01-design-iterations/cosmostrix-original-logo-2026-finalized.png`
(blob `5c6404b35e56dc1775b0227dd29dcccac324d003`, the lineage table's
own pin). The asset signature registry carries the refreshed digest
row, the three evidence manifests were regenerated through the one
recipe after the bytes and the provenance records landed, and the
detached OpenPGP signature is withdrawn: the 2026-12-15 signature
belongs to the superseded bytes, the owner re-signs on their local
machine, and the fresh `.asc` lands as its own commit. The
verification, regeneration and lineage claims in this entry were
recomputed mechanically before landing.

### branding: night-roundmaster-1 - the active master carries the current year in its name (2027-01-01)

The owner corrected the year marker on the refreshed master's name:
the active asset is `assets/cosmostrix-original-logo-2027.png` (its
evidence mirror in `IP-EVIDENCE/02-selected-master/` renamed with it)
- a pure rename, blob `6abde57e5ef4c5090383ac58deac2469d0a357c8`
unchanged. Every living reference moved with it: the README's logo
render and frozen-master sentence, the trademark policy's signature
clause, the branding doc's official-logo path, the governance table,
the signature registry's digest row, the evidence gate's selected and
active constants, and the regenerated sidecar and manifests. The 2026
spelling stays where it is history: the three archived states, the
dated records, and the lineage table - and the retired 2026 active
name joined the archive law's sentinel list, so the old name can never
reappear in `assets/` unnoticed. The fresh detached signature the
owner cuts locally will carry the refreshed name.

### fix: night-cleaning-1 - the dependency lane commit step builds its body by append (2027-01-01)

The weekly lane's commit step (night-engrave-1, the house commit
style) assigned its body as one quoted string followed by four more
quoted words on continuation lines. Bash does not concatenate those:
the second word ran as a command name, and under set -e the step
exited 127 on every ship, so no dependency lane could land. A dry-run
that extracts the exact step block from the workflow and executes it
in a scratch copy of the tree proved the failure and, after the fix
(body+= per piece), proved the three lane shapes: locks with the
address catalog, locks alone, and the catalog alone. Each commit is
authored as the owner, committed by the platform bot, carries the
oQs-BW1 sign-off, and passes the commit trailer gate. The same step
now publishes its subject as a step output and the ship step titles
the lane pull request from it, so a catalog-only week no longer opens
a pull request titled as a lock refresh.

### docs: night-cleaning-1 - one truth per anchor, per flag and per figure in the living corpus (2027-01-01)

A depth sweep over the living documents and the comment tree (the
dated records under docs/archive, docs/research and docs/audits stay
frozen) ran the repository's own engines plus a link, anchor, flag
and count hunt. Findings and fixes: the documentation index linked
the README chroma engine section through an anchor the engine rename
had left behind; the stale-reference hunter flagged curl's
--disable first argument in two update-checker comments as a
cosmostrix flag, and the flag now sits in the hunter's external-tool
table with its reason, so the hunter's verdict reads zero stale
references with a negative control that still reports the two hits
without the entry; the measurable figures in COMMERCIAL_LICENSE.md's
pricing-philosophy section had moved with the tree's growth and were
re-measured with cloc 2.12 under the exclusions the document states.
Verified clean without change: no commented-out code and no
TODO-class marker in the source, scripts or tests; no retired bot or
engine name in any living surface; no current-tense test or file
count outside the dated recount records.

### license: night-twilight-1 - a publication policy names the official channels (2027-01-01)

PUBLICATION_POLICY.md states what the estate's documents already
implied and none said in one place: which channel owns which inbound
request, and which solicitations are declined by design. Channel
ownership is routed, not restated: commercial licensing to the
commercial license's contact section, security reports to
SECURITY.md, conduct reports to CODE_OF_CONDUCT.md, trademark
inquiries to TRADEMARK.md section 6 (which accepts a GitHub issue,
so the policy never lists issues as an ignored channel), and every
other business matter to the owner's Proton Mail address. Declined
by design: unsolicited investment, acquisition or equity offers;
physical visits, lab tours and location inquiries; partnership or
representation claims made outside the channels; and business
solicitations through DMs, Telegram, Discord or social media. The
README, CONTRIBUTING.md and the documentation index point at it
once each.

### change: night-engrave-1 - the ident tiers are 6, 12 and 24 rows (2027-01-01)

The owner revised the size ladder: the smallest ident is 6 rows, the
medium one 12, the large one 24 (the first cut had 12/24/48). The
6-row tier renders the same twelve-row letterforms two font rows per
cell through the half-block glyphs (U+2580 upper half, U+2584 lower
half, the full block where both rows are lit), so every size shows
the same letters and the font pixels come out square on a real
terminal (a cell is roughly twice as tall as it is wide). The
wordmark fits from 120 columns at the 6- and 12-row tiers and 236
columns at the 24-row tier; narrower terminals play the compact mark
oQs at the largest tier that fits, and a terminal too small for the
6-row compact mark (under 27 columns or 10 rows) falls back to the
one-line text. Unit tests pin the half-block cell pattern against
the font bitmaps for the wordmark and the compact mark, the tier
chosen for nine reference sizes, and the largest-fit rule over
10x5..300x70; a pseudo-terminal replay at nine window sizes confirmed
every cell, character and color, against the reference grid.

### change: night-engrave-1 - the intro value is spelled oQs; the ident scales 12, 24 or 48 rows with the terminal (2027-01-01)

The intro selector value is `oQs` (capital Q), not the all-lowercase
`oqs` the first cut shipped with: `--intro oQs` on the command line and
`intro = "oQs"` in config.toml. The command line is exact-match as
before (`--intro oqs` is rejected with the possible values listed); the
config validator keeps its case-insensitive match, so an existing
lowercase config value still loads.

The ident is adaptive. The wordmark is drawn in a twelve-row pixel
font (one block cell per font pixel) at one of three scales, so the
letter height follows the terminal: 48 rows where the wordmark fits
with its two-cell margin, 24 rows from 240 columns, 12 rows from 120
columns. A narrower terminal plays the compact mark `oQs` at the
largest of the same three sizes that fits (80x24 shows it at 12 rows).
A terminal under sixteen rows cannot hold the smallest tier, so the
plain one-line wordmark plays there, and the one-line compact mark
under nineteen columns; the name is never clipped. The capital Q keeps
the brand purple #a855f7 at every size, every other block is white,
the fade is unchanged (about 3.5 seconds) and the frame stays a pure
function of size and time.

Proof: the unit suite pins the font (twelve rows, equal row widths, a
shared baseline), the hand arithmetic of the measure (116 font pixels
for the wordmark, 23 for the compact mark), the tier chosen for
reference sizes, and for every terminal from 10x5 to 520x64 that the
shape fits with balanced margins, is the largest tier that fits, and
never drops the wordmark while it fits. A run under a pseudo-terminal
at seven window sizes (80x24, 120x30, 240x32, 100x56, 480x60, 40x12,
10x5) replayed the emitted escape stream cell by cell: every block of
the reference grid lit with the exact brand color, no block outside
the grid, 97 to 109 distinct shades across the fade.

### ci: night-engrave-1 - the dependency lane commits in the house style: the weekly lock refresh (2027-01-01)

The maintenance workflow's weekly bot commit follows the zenictra
dependency lane's shape: the subject `chore(deps): the weekly lock
refresh` (or `chore(addresses): the weekly address refresh` when only
the address catalog moved), a body that states what the lane proved
(every tracked Cargo.lock refreshed and validated before staging, the
repos-for-ci catalog re-probed when it moved) and what the pull
request decides (the pull_request triggers give every oQs Guard lane
the verdict; a green required check merges automatically, a red one
closes the lane with one decision left to the owner), and the trailer
`Signed-off-by: oQs-BW1 <130107241+oxyzenQ@users.noreply.github.com>`.
The commit is authored as oxyzenQ and committed by github-actions[bot];
the refresher's per-family summaries still join the body when the
catalog moved, and the pull request title carries the same subject. A
throwaway-clone probe replayed the exact commit command: author and
committer as above, the three-paragraph message, no vendor attribution
line, and the commit-msg hook plus the trailer range scan accept it.

### fix: night-oQs-1 - baseline save keeps its missing-directory contract on every platform (2027-01-01)

The atomic writer behind --save-baseline also creates a missing parent
directory (the right behavior for a first --dump-config). On the
FreeBSD build lane, which runs as root, that turned the
"unwritable path" test into a successful write. A missing parent
directory is now checked first and reported as the unwritable path it
always was for baselines, whatever the process may create.

### fix: night-engrave-1 - testconf tests list the oqs style; update checker keeps its census site (2027-01-01)

Two testconf tests still asserted the pre-oqs error text
(cosmic/logo/none) and failed once the validation message named the
new style; they assert cosmic/logo/oqs/none now. The scope census
counts process::Command lines per file to pin the child-process
surface; the bounded update-check runner spells the type at its one
real spawn line and its test no longer spawns a child, so the
platform/update.rs pin is re-landed from 2 to 1 (the capability is
unchanged: one spawn site).

### security: night-oQs-1 - build script bounds its children, isolates its keyring, stamps a dirty tree (2027-01-01)

The build-time git and gpg calls ran without a timeout (a hung child
hung every build); each now runs under a 10 s cap and a missing answer
stays a missing answer. git was found by walking up from the manifest
directory, so a registry tarball unpacked under a git-managed home
borrowed an unrelated repository's sha and signature state; the search
now stops at the manifest directory's parent. The throwaway GNUPGHOME
used a predictable PID-only name and adopted whatever sat there; it
now has an unpredictable name and is created exclusively. A verified
signature binds HEAD, not the tree being built: when tracked files
carry uncommitted changes the stamp now reads dirty, the sig report
refuses it by name, and build.rs reruns on source changes so the stamp
describes the tree it was built from (untracked files are not counted;
compiling one needs a tracked change that declares it).

### security: night-oQs-1 - release gates fail closed; third-party rustup mirror removed; tool installs pinned (2027-01-01)

scripts/ci/wait-for-ci.sh passed any tagged SHA for which no ci.yml run
appeared within its 90 s grace period, on a rationale (a paths filter
that no longer exists) that predated ci.yml running on every push; a
branch commit or a cancelled run could therefore reach packaging,
signing and publishing without a verdict. The gate now fails closed.
The required check build.sh check-all -q ran in a job without
cargo-audit, so its audit lane skipped itself and a red Security
audit job elsewhere never blocked a lane merge; the lane now refuses
to skip under CI and the check job installs cargo-audit. The rustup
catalog carried a third-party mirror (rsproxy.cn) that a FreeBSD
release lane could pipe to sh; the catalog lists official hosts only
now. b3sum (1.8.9), kani-verifier (0.69.0) and pywinpty (3.1.2) are
pinned where they were installed unpinned, the CLA/DCO gate refuses a
pull request that reaches its 100-commit page, the kernel-floor
verdict reads the last sentinel line, an expired signing subkey fails
its maintenance check, the strict-build warning scan strips ANSI
escapes before matching (it matched nothing under forced colour), the
lock-suite and loom filters assert that at least one test ran, the
gate-keepers --fix mode re-checks markdownlint before passing, and the
soak dispatch input reaches its step through env instead of direct
expression interpolation.

### security: night-oQs-1 - commit trailer gate rejects non-ASCII attribution values; new branches are scanned whole (2027-01-01)

The vendor-name rule accepts space, dot, underscore and hyphen as the
separator inside a name such as "Z CLI", so a zero-width or non-ASCII
separator could slip a vendor name past it; an attribution value that
carries any byte outside printable ASCII is now rejected outright
(fixture added, matrix 27/27). A push that creates a new branch made
the gate-keepers trailer scan look at the tip alone, because the push
range was empty; it now scans the branch's own commits, everything
after its merge base with the default branch.

### stability: night-oQs-1 - intro drain bounded, reclaim repaint forced, idle path honours an armed re-emit (2027-01-01)

The intro's event drain had no time budget and kept looping on a read
error that was not a terminal-gone condition; it now runs under the
main loop's 2 ms budget and ends on such an error. Page reclaim
(MADV_DONTNEED) re-blanks the zeroed cells directly in the frame
model without bumping any generation, so the dirty list stayed empty
and the terminal shadow kept the pre-reclaim glyph until a droplet
happened to pass over it; the reclaim now forces the repaint its doc
already promised. The idle fast path in the terminal diff returned
early even when a suppressed flush or an RIS reset had armed a full
re-emit, which then waited for the next cell change; the armed flag
is now honoured. Backpressure-suppressed frames are no longer counted
in the written-bytes and flush statistics (--perf-stats), while the
reader-cost model keeps receiving the frame volume by design.

### security: night-oQs-1 - clap error contexts escape control bytes (2027-01-01)

clap renders the offending argument or value verbatim in its error
output, so a control byte in argv (cosmostrix --fps followed by an
OSC 52 payload) reached the terminal raw while every cosmostrix-rendered
diagnostic already escaped it. The string contexts of a clap error now
pass through escape_ctrl before formatting; the formatter's own styling
is untouched. Verified live: the payload prints as escaped text and the
error stream carries no ESC byte.

### fix: night-oQs-1 - lorenz caps its integration step; physarum wraps in one step (2027-01-01)

The lorenz scene took one uncapped RK4 step per frame; the interactive
loop clamps the frame delta but the bench drivers do not, and at
--fps 1 --speed 100 the step reaches about 0.5, where the integrator
diverges and the non-finite motes were cast to the top-left corner. The
step is capped at 0.02 and a non-finite mote is not drawn. The physarum
scene wrapped a particle's position with one add or subtract per
frame, which left a fast particle out of range on a tiny viewport; it
now uses rem_euclid.

### fix: night-oQs-1 - three type_rain scenes stop erasing their own output (2027-01-01)

The neural, murmuration and quasar scenes size their generation-tag
cleanup grid from the pool totals but index it as col * lines + line.
Every cell at a column at or above the pool count was painted, left
untagged, and erased by the cleanup on the very next frame, so on a
wide terminal the scene rendered blank apart from first-frame
flickers (murmuration at density 0.3 on 80 columns lost every column
from 50 on; quasar lost everything right of its pool count on wide
terminals). The three grids are now sized from the viewport, as the
vortex and dragon scenes already did.

### security: night-oQs-1 - gate tools are checksum-verified; API tokens leave curl argv (2027-01-01)

gate-keepers.yml installed shellcheck, shfmt and actionlint from their
release downloads without checking the bytes; each download is now
verified against a pinned sha256 before it is extracted and installed
(the actionlint pin is the publisher's own checksums value, the other
two were computed from the official release assets). The actions-pin
gate and the version sweep passed the GitHub token to curl as an -H
argument, where other local users could read it from /proc/<pid>/cmdline;
the shared curl_auth helper in scripts/lib/github_token.sh feeds the same
header to curl through a config file on stdin instead.

### security: night-oQs-1 - config path whitelist sees symlinks; baselines write atomically (2027-01-01)

is_safe_path compared the normalized path against the whitelist
lexically, so a symlink inside a cosmostrix directory (a file linking
to /etc/shadow, a linked subdirectory pointing at ~/.ssh) passed the
check and the open that followed reached the link's target. The path's
longest existing ancestor is now resolved through symlinks and must
sit inside the same whitelisted root; a cosmostrix directory that is
itself a symlink stays accepted. --save-baseline writes through a temp
file and rename instead of a blind write, so a symlink planted between
the check and the write is replaced rather than followed. The baseline
and config paths the bench and the verbose log echo on screen pass
through escape_ctrl like every other diagnostic value. Two tests cover
the rejected and the accepted symlink shapes.

### security: night-oQs-1 - update checker bounds the fetch and ignores fetcher rc files (2027-01-01)

The release check spawned curl or wget through Command::output, which
buffers everything the child prints and waits however long the child
runs, and both tools read their startup rc files. curl now starts with
--disable (the only argument position curl honors for it) and wget
runs with WGETRC on an empty owner-only file created for the run, so a
hostile ~/.curlrc or ~/.wgetrc cannot add a URL, an output file or
switch TLS verification off (GNU wget refuses /dev/null and a missing
path as WGETRC; both were verified live on wget 1.25). The parent keeps
at most 1 MiB of the response and kills the child at 20 s whatever it
is doing, which also closes the documented wget retry gap. The latest
tag shown on the report is reduced to its numeric core plus a
pre-release suffix made of version characters, so the network-supplied
string that reaches the terminal always has a version shape. Tests run
the bounded runner against real children (plain, oversized, timed out,
missing tool, non-zero exit, environment) and pin the tag shaping; a
local echo server confirmed the rc-file isolation for both tools.

### security: night-oQs-1 - report renderer escapes control bytes in every field value (2027-01-01)

--doctor prints environment variables and the --config path through
the shared Report renderer, which passed section names, field values
and advice through unchanged; a control byte in LANG, TERM or a path
reached the terminal raw (verified live with an OSC 52 clipboard
payload). The renderer now passes all three through escape_ctrl,
covering every Report consumer at once.

### security: night-oQs-1 - lane merge sweep ignores pull requests from forks (2027-01-01)

The sweep runs on workflow_run and judged any completed CI run whose
head branch carried a lane name, matching pull requests by head ref
alone; a fork pull request on a branch named like a lane could steer
it to close the owner's pull request and delete the owner's lane
branch. The job now requires the run's head repository to be this
repository, and the script matches pull requests by head ref AND head
repository before any close or delete. The job condition as first
pushed lacked one closing parenthesis and failed actionlint in CI;
this commit also fixes that.

### fix: night-oQs-1 - cross-platform check calls the defined log_warning helper (2027-01-01)

scripts/lib/quality.sh called log_warn, a name no library defines, so
the rustup-target warning was replaced by a shell command-not-found
line and the message never reached the user. The call now uses
log_warning from scripts/lib/common.sh.

### feat: night-engrave-1 - the oQs intro plays the oxyzenQ-systems wordmark (2027-01-01)

--intro oqs (also intro = "oqs" in config.toml) adds a third intro
style: the wordmark oxyzenQ-systems fades in at the terminal center,
holds, and fades out over about 3.5 seconds. The capital Q carries the
brand purple (the engine's existing LOGO_COLOR_RGB constant, #a855f7)
and every other glyph is white. The position is computed from the
terminal size on every frame, so the wordmark stays centered on any
terminal; below nineteen columns the compact mark oQs plays instead, so
the name is never clipped. The frame is a pure function of size and
elapsed time (no randomness) and writes at most fifteen cells per
frame. The style follows the one-file-per-style layout of intro_style/
(oqs.rs holds the timeline and the painter) and
test/intro_style/oqs_tests.rs pins the centering on every terminal size
from 10x5 to 300x100, the symmetry, bounds and monotonicity of the
brightness curve, and the two exact RGB colors. A run under a
pseudo-terminal at four window sizes (80x24, 120x40, 61x13, 10x5) drew
the wordmark at the computed center with the Q in its own color on
every lit frame, the full-brightness frame at the exact brand values,
and intermediate shades across the fade. The value surfaces list the
new style: --help, config validation, --testconf, the verbose startup
label, the bench enrichment map, the README and the docs. Two stale
doc sentences that still described the intro as auto-skipped on
low-detail terminals now state the NIGHT-hunter-18 rule (the terminal
class never gates the intro).

### license: night-engrave-1 - copyright year range grows to 2025-2027 (2027-01-01)

The first release year since the range was written is 2027, so the
back year moves per the rule documented at COPYRIGHT_YEAR in
src/diagnostics/signature.rs: the -V report now renders
Copyright (c) 2025-2027, and the 983 SPDX headers plus 18 in-body
copyright footers across the tree carry the same range. Two kinds of
files stay byte-identical on purpose: the hash-anchored evidence
(IP-EVIDENCE/, whose manifests cover every file inside it, and
BRAND_ORIGIN.md with its sha256 sidecar and OpenTimestamp stamp) and
the two older CHANGELOG entries that quote the previous range as
history. The masked provenance words are untouched because the
embedded manifest carries its own frozen year, which -V never
renders. Verified on a build: cosmostrix -V prints the new range with
status=verified, the diagnostics tests pass, and the evidence hash
gate stays green.

### hygiene: night-oQs-1 - seventeen byte-identical rain-style helpers become two shared functions (2026-12-31)

A mechanical clone scan of src/ (function bodies compared after
whitespace and comment normalization) found the two largest duplicate
groups in the tree: step_down_level copied byte for byte into eight
rain-style families, and the per-cell draw routine copied into nine
under nine names. Both now live once in monolith_helpers.rs and each
former copy site imports the shared function under the name its call
sites already read. Proof of a pure move: the replay digests of all
26 scenes are byte-identical before and after, the full suite passes
(3137 tests), and clippy is clean under -D warnings.

### stability: night-oQs-1 - every stdout write rides the safe print macros; a gate keeps the class out (2026-12-31)

cosmostrix --list-scenes | head -n 1 exited 101 with a panic trace:
Rust ignores SIGPIPE, so a reader that exits early turns the next
stdout write into EPIPE, and std's print! panics on a failed write.
The println_safe! macro has existed for exactly this class since
v100.0.0-nightly.1 and its doc comment names the law for every piped
surface, but eight raw print! calls survived it (the theme, scene and
charset lists, --show-scene, --dump-config, --help) because nothing
enforced the law. A print_safe! macro (the no-newline twin) now
carries those eight sites; the six outputs are byte-identical before
and after, and eighty pipe-into-head runs across eight surfaces exit 0
where the panic was. scripts/gates/check-stdout-print.sh enforces the
law as gate-keepers section 29 (one grep pass over src/, no
exemptions, fixture matrix first); the law is stated once in
docs/RULES.md ("Pipe-safe stdout").

### ux: night-cybermaster-1 - the help reference documents every public flag and splits under the cap (2026-12-31)

--bench-replay was the one long flag of the 58 the CLI declares that
the --help manual never named, although the manual documents
--bench-frames, the knob that only matters with it; the row now sits
beside --bench-frames with the facts from its own doc comment. The
thirteen rows the manual renders as a two-column flag table sat at
five different description columns; they share one computed column
now, the reference's rule, so -h, -V and --check-update land on the
same byte positions as the reference's Global options block (only
the spaces between a flag and its description moved). The manual had
outgrown the 800-line source cap: it is two static string halves
(src/cli/help_text.rs, src/cli/help_text_tail.rs) joined once through
a std LazyLock, and the rendered --help output is byte-identical
before and after the split.

### ci: night-cybermaster-1 - the maintenance lane carries the oQs-BW1 name (2026-12-31)

The weekly dependency-and-address lane is the oQs-BW1 lane; its
display name now reads "oQs Guard - oQs-BW1 Supply-Chain Sentinel",
the reference's name for the same lane, in the workflow and in
docs/oQs-BW1.md.

### ux: night-cybermaster-1 - --check-update fails with the runtime exit class (2026-12-31)

A network or GitHub-API failure of --check-update printed an extra
"update check failed:" prefix and exited 2, the config-error class.
It now prints the bare reason under "error:" and exits 1, the
reference's shape: the invocation and the config were fine, the
outside world failed. Scripts that matched on exit code 2 for a
failed update check should match on 1. The root refusal block keeps
its own security contract.

### ux: night-cybermaster-1 - the -V depth line, the doctor title and the sig D5 detail match the reference (2026-12-31)

The -V Depth-matrix line closes on the d5 commit-sig state word
(commit-sig=verified or commit-sig=unsigned, never the evidence fpr),
the tail the reference's -V line carries; the state was stamped at
build time since night-netrunner-Z1 and only sig rendered it. The
doctor report title carries the reference's middle dot
("cosmostrix diagnostics report · doctor"); the two CI lanes that
grep the literal follow. The sig D5 unsigned detail rides the em dash
every other depth row rides. The three-state status word (pass /
unavailable / refused) is unchanged.

### docs: night-cybermaster-1 - docs/RULES.md carries the reference's law sections (2026-12-31)

Nine laws the reference states and this project enforced, or did not
enforce at all, are written down with this tree's facts and gate
numbers: Source Tree Layout, CI Runtime Caps, Rust Toolchain Pin,
Build Law, Documentation Disclaimer, Tell Once, Language Discipline,
Manual Workflow and Release Honesty. check-rs-loc.sh now checks the
src/ root layout first (only main.rs may sit there). The Source file
size section names the reference's 600-line no-marker cap as the
direction the cap follows once the tree fits under it.

### docs: night-cybermaster-1 - the README Philosophy section takes the reference shape (2026-12-31)

"Natural growth, No marketing, No hype" leads the Philosophy section
as a bold statement right under the heading, followed by the
not-a-toy-and-not-a-campaign paragraph; the section then runs What
cosmostrix IS, What cosmostrix is not (with the never-be contract
nested under it), and Branches as its own section. No claim was
added, moved or removed.

### branding: night-cybermaster-1 - the name-case gate sees a line-wrapped engine name (2026-12-31)

The second branding law failed on the two-word Dragon engine names,
but its scan was line-based, so a name broken by a markdown reflow
passed unflagged; two living documents carried exactly that shape.
A whole-text pass now catches the wrapped form, and the two sites,
the README Branches row and the security audit's title read the
oQs-ZADC wording.

### ci: night-cybermaster-1 - the commit trailer gate collapses blank runs before the vendor-name match (2026-12-31)

A vendor name written with a widened separator (two spaces or a tab
between Z and CLI) slipped a name rule written for one separator
character, because git's trailer parser keeps the value verbatim.
Every blank run inside a trailer value collapses to one space before
the name match, the sibling product name of the same vendor joins the
denylist, and a fixture pins all four shapes (the matrix is 26
passed, 0 failed).

### branding: night-cybermaster-1 - the architecture and engine name is oQs-ZADC, machine-enforced (2026-12-31)

The three-engine Dragon branding moves under the owner's one name,
oQs-ZADC (Zenlysium Adaptive Dynamic Curiosity), with a lowercase
surface word per part: the oQs-ZADC architecture, render engine,
chroma engine, ambient engine and power engine. The law's one home is
docs/BRANDING.md section 2.1; the four engine docs are the
docs/OQS_ZADC_*.md family; the `-V` line reads `Engine: oQs-ZADC
(Zenlysium Adaptive Dynamic Curiosity)`; the masked provenance
manifest rotates to "oQs-ZADC - Official Build by ..." through the
generator (the manifest seed rotated one step because the first
candidate leaked a printable run). The lowercase functional contracts
(module paths, CLI flags, config keys, scene and benchmark keys) and
the dated record trees keep their spelling; check-name-case.py now
fails on a retired Dragon engine name in any living surface.

### branding: night-cybermaster-1 - the bot is oQs-BW1 and the CI lanes are oQs Guard (2026-12-31)

AXP1-ZnQ is oQs-BW1 (oxyzenQ-systems Bot Work 1) in every living
surface (docs/oQs-BW1.md, scripts/dev/oqsbw1_*.py, the catalog
headers, the workflow identities), and every "Cosmic Dragon Guard"
workflow is an "oQs Guard" lane (gate-keepers.yml and audit.yml are
the renamed workflow files; the lane-merge-sweep trigger follows the
CI lane's new name). The proof lanes take the product form
(cosmostrix - Fuzz, - Loom, - Kani). The github-actions[bot]
committer identity and the historical records are untouched.

### ci: night-cybermaster-1 - every Rust build path denies warnings (2026-12-31)

An env RUSTFLAGS replaces the -D warnings of .cargo/config.toml
wholesale, and the release matrix (unix and Windows), the
reproducible crosscheck, the Android build and the kani steps set one
without it. Each composition now leads with -D warnings
(scripts/release/repro-build.sh moves in lockstep with the publish
lane; -D warnings is a lint level and changes no codegen, so the
byte-identity contract holds).

### ci: night-cybermaster-1 - every gate tool is pinned; the markdown gate rides markdownlint-cli2 (2026-12-31)

The gate-keepers workflow installed its tools as whatever "latest"
resolved to (shfmt through a run-time API lookup). Every tool is now
pinned to the version the owner's local gate is verified with:
shellcheck v0.10.0, shfmt v3.10.0, actionlint v1.7.7,
markdownlint-cli2 0.18.1, yamllint 1.38.0, codespell 2.4.3, ruff
0.17.8. Two scripts the pinned shfmt reformats are reflowed by shfmt
itself; the two section headers of gate-keepers.sh that had been
pasted over themselves (36 and 38 copies on one line) are single
lines again.

### ci: night-cybermaster-1 - the kernel frontier leg anchors to the mainline 7.4 family and witnesses the booted release (2026-12-31)

kernel.org on 2026-12-31 lists mainline 7.4 (2026-12-20) with no 7.5
or 7.5-rc, so the supermassive kernel lane's upper leg stays on the
7.4 family: KERNEL_FAMILY is one line in the fetch step, the resolver
walks only the family's release tags, the family glob rides the kernel
command line into the guest (microvm-init.sh gates on uname -r and
exits before the payload on a mismatch), and the Verdict step asserts
the same release from the serial log. The first CI run of the leg
booted 7.4.0-070400-generic and exposed a lost else keyword that put
the witness on the floor lane; fixed and re-proven on the whole lane
block.

### build: night-cybermaster-1 - Rust 1.101.0 is the pinned toolchain and the MSRV (2026-12-31)

The pin and the MSRV move from 1.98.1 to 1.101.0 (2026-12-24) through
scripts/dev/rust-version-to.sh; the newer clippy turns ten
needless_range_loop findings into errors under -D warnings, so those
loops are rewritten as iterator loops with the same bounds and panic
behaviour. The SYSTEM_REQUIREMENTS table's Edition row now reads 2024,
the value Cargo.toml carries.

### ci: night-cybermaster-1 - the commit trailer gate: a tool vendor's attribution line never rides a commit (2026-12-31)

scripts/gates/check-commit-trailers.sh (ported from the zyntralium
reference with the same fixture matrix, 25 cases) runs as the
commit-msg hook (.githooks/, self-installed by gate-keepers.sh as
core.hooksPath) and as gate-keepers section 27 over every commit a
push carries (the CI lane computes the range and checks out the full
history). The owner's oQs- agent family and human co-authors pass.
No commit on main ever carried a vendor line.

### repo: night-cybermaster-1 - the ignore wall covers secrets, caches and build junk (2026-12-31)

The owner's ignore law's secret patterns (.secret, *.secret,
secrets/, *.pem, *.key, id_rsa*, id_ed25519*) join the wall, with the
Python, Node, CMake, Rust, editor and AI-workdir junk classes behind
them; every rule that was there stays, the *.txt* wall and its four
tracked re-includes included.

### docs: night-cybermaster-1 - the README philosophy states the growth principle (2026-12-31)

### ux: night-cybermaster-1 - the update check paints "newer than latest" plain (2026-12-31)

--check-update reported an install newer than the latest release in
the healthy green of an up-to-date install; a development build ahead
of the tag is neither verdict, so the row is plain text now, the
zyntralium reference's verdict grammar (green up to date, yellow
update available, plain newer). The report's shape, the exit codes
and every other row are unchanged. The change rode the changelog
commit of this batch (ed3b02c) by a packaging slip; this entry is its
record.

"Natural growth, No marketing, No hype" opens the Philosophy section.

### tests: night-master-infra-1 + night-masterclass-branding-1 - the nanosecond-precision claim verified live, the probe battery landed in-tree (2026-12-18)

The standing verification ask - is the nanosecond precision real or a
gimmick - answered with evidence, honestly:

- The code audit: all 17 `as_nanos()` sites across the engine, the
  bench, the HUD, the sensor, and the incubator consume
  seconds-scale deltas or sub-uptime latencies - inside the 2^53 ns
  f64 wall the NIGHT_XENRIC_1 audit documented, no uptime-scale
  conversion, no millisecond truncation wearing nanosecond clothing.
  The wall-clock module (`src/clock/`) is second-precision by design
  (display stamps), and claims nothing finer.
- The live platform probe (new `scripts/tests/ns-precision-probe.sh`
  and `ns-precision-probe.rs`, zero dependencies, compiles with the
  pinned toolchain): 200,000 consecutive `Instant` pairs measured
  28 ns minimum, ~30 ns median, 533 distinct delta values - a
  microsecond- or millisecond-granular clock fails the battery's two
  assertions, so a quantized clock cannot pass as nanosecond
  precision. The `Duration::as_nanos()` round trip is exact, the f64
  conversion is integer-exact over seconds-scale deltas, and the
  io_recovery write-latency pattern (`Instant` -> elapsed ->
  `as_nanos as u64`) measured real 1-999 ns latencies on 9,999 of
  10,000 probes.
- The live product bench (release binary, 120x40, 5 s, this
  sandbox's shared 2-core VM): `total_ns_per_cell` 152.07 ns
  (sim 108.34 + render 39.37 + io 3.13), 173.2 dirty cells per
  frame, avg 37,731 FPS, determinism digest verdict IDENTICAL.
  The nanosecond metrics are the engine's actual measurement
  surface, and they move at nanosecond scale because the clock does.
- Verdict: real, not a gimmick. Re-run the battery anywhere with
  `bash scripts/tests/ns-precision-probe.sh`; nonzero exit names the
  failure (quantized clock, lost precision, empty measurement path).

### ci: night-master-infra-1 - the scheduled lane orphan sweep: the never-linger law no longer trusts event delivery (2026-12-18)

The PR #32 live lesson (the merge landed 80 minutes after the ship's
watchdog window died and the merged branch lingered until the owner
saw it): the lane merge sweep's `workflow_run` trigger is a promise
GitHub does not always keep - neither of PR #32's lane CI
completions that day (the dispatched backstop's failure at
11:11:41Z, the pull_request success at 12:59:23Z) delivered a sweep
run at all, while every push-completion event did, and a merge
performed under the github-actions bot identity fires no push lanes
on main for the sweep to ride. The event path is kept (it is the
merge-speed fast path when delivery works), but the law now stands
on the one trigger GitHub always delivers - the clock:

- `lane-merge-sweep.yml` carries a ten-minute schedule beside its
  `workflow_run` trigger; the job guard passes scheduled runs
  (no event branch to name) and keeps the lane-family filter for
  event runs.
- `scripts/ci/lane-merge-sweep.sh` grew the scheduled mode: an
  empty `RUN_HEAD_BRANCH` rides the janitor's orphan sweep
  (`scripts/ci/lane-janitor.sh`, the open-pull guard and the
  fail-closed age clock) with the tip-age guard tightened to ten
  minutes (`SWEEP_MIN_TIP_AGE_SEC=600` - the push-to-pull-request
  race it guards is seconds wide, and the day-scale 90-minute
  default would delay the within-minutes promise). Every lane
  branch no open pull request claims now dies within ten minutes
  of any merge the ship does not observe, event delivery or not.
- Live proofs recorded before the port (honesty over assumption):
  the scheduled mode ran the real orphan pass green against this
  repository (0 lane branches, exit 0), the event path re-proved
  its idempotency on the merged PR #32 lane (`already gone (pull
  request #32 merged)`, exit 0), and the janitor's instant-cleanup
  dispatch deleted the lingering `chore/deps-2026-12-18` branch
  during the diagnosis (run 50303845118, the branch answered 404
  seconds later).
- Docs synced: maintenance.yml (the ship header, the lane pull
  request body), lane-janitor.yml (the shared-script cross
  reference), ship-dependency-lane.sh (the watchdog-window residual,
  the PR #32 far tail), docs/MAINTENANCE.md, docs/workflow/
  ABOUT_CI.md (the merge-sweep row's trigger column).

### docs: night-masterclass-branding-1 - the cosmostrix brand origin record: the signed-name declaration, its deterministic hash, and its Bitcoin-anchored timestamp (2026-12-18)

The origin-declaration law (the zyntralium sibling record) completed
for this repository:

- `BRAND_ORIGIN.md`: the creator, maintainer, and first-documented-
  adoption record (2025-12-22, the platform repository creation date,
  API-verifiable) with the origin statement and the estate's evidence
  map (the DCO-carrying commit, the IP-EVIDENCE vault, the signature
  assets and the pinned maintainer fingerprint, TRADEMARK.md policy).
- `BRAND_ORIGIN.md.sha256sum`: the deterministic SHA-256 sidecar
  (`sha256sum -c` verified).
- `BRAND_ORIGIN.md.ots`: the OpenTimestamps receipt, now anchored —
  `ots upgrade` embedded the Bitcoin attestation the same day it was
  stamped: **Bitcoin block 980667** (block time 2026-12-18T11:56:05Z,
  hash 0000000000000000000191b5bcf5996026d8ceab84250d3e7f3eb3bba02ce27c,
  merkle root 10dd67b940dee94a9a9923448590f87783878aaf86c30a8dc7b89e
  acaf57074a), verified independently of the ots client by fetching the
  real block header from public APIs and walking the receipt's op tree
  from the document SHA-256 to the attested merkle-root digest. The
  declaration provably existed no later than 2026-12-18T11:56:05Z,
  independent of this repository's operators. `ots verify` against a
  local Bitcoin node reads the same verdict. The anchored document is
  now hash-pinned: the "(when present)" wording inside BRAND_ORIGIN.md
  is immutable by design — any edit changes the hash and breaks the
  chain, so an edit requires a fresh stamp.
  The GPG-signed origin tag remains an owner action by design (the
  version-control law reserves tags for the owner, and the signing
  key never leaves the owner's control).
- `TRADEMARK.md` section 1 now points at the origin record, so the
  trademark chain and the authorship chain read as one.
- The `*.bak` ignore law was already in force (the .gitignore
  Temporary files block) - verified, no change needed.

### ci: night-master-infra-1 - the zylaxium lane law ported bit-to-bit: the exact dated lane family, the queue-reset second seat, the honest delete proofs (2026-12-18)

The maintenance deps bot's lane hygiene is now byte-identical with
the mature zylaxium reference (cmp-verified: lane-expiry.sh,
lane-janitor.sh, lane-expiry-family-test.sh), closing the last
behavioral divergence between the estates:

- The lane family moved from the old `chore/deps-weekly-` prefix to
  the exact dated namespaces `chore/deps-<date>` /
  `chore/rust-deps-<date>` (regex fullmatch everywhere: the expiry
  pass, the janitor sweep, the ship's supersede pass, and the merge
  sweep's guard) - a human branch can never collide with the family
  by prefix luck. The ship opens `chore/deps-<date>` now.
- `maintenance.yml` carries the queue-reset second seat
  (night-master-infra-1's janitor engine): the same two hygiene
  passes run on EVERY maintenance dispatch, so the never-linger law
  holds even on a scheduler-silent day. The daily janitor rides the
  03:30 UTC slot and a SHA-pinned checkout (v7.0.1) with
  fetch-tags: false, matching the reference workflow byte-for-byte
  except the guard's name line.
- The lane merge sweep judges the same family (job-level filter
  plus the script's regex guard) and keeps its minutes-scale
  merged-branch deletion - the seat zylaxium does not carry.
- Live proofs recorded before the port (honesty over assumption):
  DELETE /git/refs/heads/&lt;raw nested name&gt; answers 204 and the
  %-encoded shape answers 204 on an existing ref on this repository
  (both delete shapes work; the port takes the reference's encoded
  shape), and PR timelines prove the merged-path branch delete lands
  seconds after the merge on both estates (zylaxium #96: 11 s;
  cosmostrix #31: 16 s). The expiry law's own live proof stands
  (2026-12-11 expiry-proof pull request) and the daily janitor has
  run green every day.
- New `scripts/tests/lane-expiry-family-test.sh` (the reference's
  proof battery, byte-identical): 7/7 PASS locally - the family
  predicate, the fail-closed age clock, and the expiry-comment JSON.
- Docs synced: docs/workflow/ABOUT_CI.md (the janitor row, the
  merge-sweep row, the maintenance row, the schedule law section).

### docs: night-depth-cleanup-Z-2 - the master depth cleanup: broken links healed, stale depth figures re-measured, the census entry restored (2026-12-16)

The end-to-end sweep over every living doc and the comment tree
(source code is truth; frozen archive records untouched; nothing
told twice - each fact keeps its single home):

- Two research docs pointed at bench-labs through a dead relative
  path (`../bench-labs/` resolves to the repo root, not
  `benchmark/`): NIGHT_DINNER_5 and NIGHT_DINNER_8 now reference
  `../../benchmark/bench-labs/` - the repo-wide local-link sweep
  now finds ZERO broken local links across all 214 living markdown
  documents.
- COMMERCIAL_LICENSE.md's "measurable from this repository" depth
  figures had drifted with the repo's growth: re-measured with
  cloc 2.12 under the stated exclusions - 117,667 Rust code lines
  across 553 .rs files plus 64,498 comment lines (55% ratio),
  214 markdown documents with 36,604 content lines, tooling depth
  23,445 (8,281 shell + 10,717 Python + 4,447 YAML); README.md's
  documentation depth follows (81,000+ lines across 290+
  documents, measured 81,712 across 296).
- INNOVATIONS.md entry 61 (the quantizer optimality census,
  night-frontier-Z10 K3) was missing while PROOF_ATLAS.md carried
  row 61 - a broken truth-inheritance (the atlas's own law: a row
  inherits its number's truth from INNOVATIONS.md). The entry is
  restored from the measured record (CHANGELOG K3, the Z10
  research doc, the atlas row); the stale "the sixty" heading (61
  numbered sections at last count) is now "The innovations, in
  dependency order", and the atlas range heading reads 49-62.
- The 48 remaining backtick file references in dated audit and
  research records are verified as self-describing historical
  records (each notes its own dead-script cleanups or
  "preserved as a record" status) - intentionally left, per the
  frozen-record law.
- Comment tree: no TODO/FIXME/debug/dbg!/todo!/unimplemented!
  residuals in src/; the flagged bench_report block is
  documentation prose, not commented-out code. No duplicate
  400+ character paragraphs exist across living docs.

Local gates at landing: markdownlint, codespell, check-name-case
(4031 tokens, 0 violations), check-permissions (1315 files,
644/755, shebang parity) all pass.

### fix: night-cla-dco - the gate's live temp cleanup trap (2026-12-16)

The zylaxium sibling caught it first (fc1b8a0, night-cla-dco) and
this repo carries the same lineage: `live()` held its work dir in a
function-local `tmp` while the EXIT trap referenced it in single
quotes - the trap runs AFTER `live()` returns, so under the gate's
own `set -Eeuo pipefail` the variable was already gone. Proven live
here before the fix (bogus-credential run against the real script):
`tmp: unbound variable`, the temp dir leaked, and - the part that
matters - a PASSING verdict exited 1, because the failing EXIT trap
overrides the exit status: the gate would have gone red on the
first DCO-compliant pull request it ever judged. The fix is the
zylaxium shape: the path moves to script scope
(`CLA_DCO_TMP_DIR`), the trap and every reference in `live()` read
the script-scope variable. The self-test's RETURN trap keeps its
function-local `tmp` on purpose - a RETURN trap fires inside the
function's own scope, where the local is still bound.

Teeth (all rerun at landing): the bogus-credential live run exits
22 (curl's own refusal code, the fail-closed shape) with zero
unbound-variable lines and zero leaked temp dirs (the bug leaked
one dir per run); a script-scope-variable repro of the pass path
exits 0; `--self-test` passes its 11-case matrix; the usage path
keeps exit 2 (verified: `rm -rf ""` is a silent no-op, so the
pre-mktemp exit path is clean). shellcheck, shfmt -d, and the
permissions gate pass. Honest note: the sibling estate still
carries the bug in zelynic's `cla-dco-gate.sh` (line 189, the same
`live()` shape) - zejtron has no such gate; fixing zelynic is its
own lane, flagged to the owner.

### feat: night-master-hardening-1 - the CLA/DCO acceptance gate, the versioned trademark policy, and the versioned notice (2026-12-16)

The legal hardening the zelynic sibling received under the same
lane name (github.com/oxyzenQ-systems/zelynic,
night-master-hardening-1, 2026-12-16) lands here, on this repo's
curl-only CI style. Three pieces:

- The CLA/DCO gate (`.github/workflows/cla-dco.yml` plus
  `scripts/ci/cla-dco-gate.sh`): a pull request must carry ONE of
  the two acceptance options CLA.md section 6 names - a
  Signed-off-by line on every commit (DCO style), or the author's
  own "I have read the CLA and I agree" comment. Before this lane
  the acceptance was verified by nothing: a PR without either
  could merge, leaving a chain-of-title hole in the commercial
  relicensing of that code. The verdict function is fixture-proven
  rootless (11-case self-test: the owner and bot exemptions, the
  cla-exempt label lane, the DCO pass, the comment pass, the body
  pass, and the red shapes - `scripts/ci/cla-dco-gate.sh
  --self-test`, 11 passed 0 failed at landing). CLA.md section 6
  now documents the gate and the three exemption lanes.
- The trademark policy is versioned (TRADEMARK.md, policy version
  1.0, 2026-12-16): the estate standard - each revision carries a
  date and change note, git history is the revision record, the
  version in force is the version published at the time of use.
  The permitted-uses section now carries the mechanically
  checkable "unchanged" definition this repo's evidence actually
  supports: the BLAKE3 sidecar (`b3sum -c assets/signature.b3sum`)
  plus the master logo's detached OpenPGP signature
  (`cosmostrix-original-logo-2026.png.asc`, night-signature-1).
- The NOTICE is versioned alongside it (revision 1.0, same date),
  and its forking-policy summary points at the renumbered
  sections (TRADEMARK.md 2.3 and 3.1, was 4a/4b).

Honest scope: the pricing ladder, tiers, and COMMERCIAL_LICENSE.md
are untouched (already current); the SECURITY.md posture keeps its
project-appropriate shape (a terminal renderer, not a root eBPF
tool - zelynic's deeper sections describe surfaces this codebase
does not have). The 24h lane expiry (night-independent-8) already
stood; the auto-merge arming this gate complements is
night-master-infra-1's lane, documented there.

### fix: night-independent-10 - the lane merge sweep deletes a merged branch at merge speed, not day speed (2026-12-15)

The PR #29 lesson (the second automated Sunday): the watchdog
window raised to the lane's measured arming-to-merge latency still
died before a merge that an Actions queue delay pushed past it, and
a merge landing with no ship run alive lingered until the janitor a
day later - while the owner reads GitHub's "the branch can be
safely deleted" banner as a broken promise. The new event-driven
seat (lane-merge-sweep.yml, scripts/ci/lane-merge-sweep.sh) rides
the CI run's completion event - the same conclusion that feeds the
auto-merge evaluator - so it fires within seconds of the check that
decides the lane, and again on every owner-clicked rerun. One rule,
the janitor's own, judged at merge speed: a merged lane branch is
debris now, not tomorrow (delete, idempotent); a red lane whose
required check concluded non-green with no live ship run gets the
watchdog's verdict executed (close, delete branch, CALL OWNER);
everything else (an open lane still in flight, an arming that never
fired) exits quietly - the sweep never races a healthy ship. The
lane-prefix guard rides twice (the workflow job-level filter, the
script's own re-proof) and the merged-path poll waits out the
check-completed/merge ordering before any verdict. The
docs/MAINTENANCE.md dormant-mode contract and the
docs/workflow/ABOUT_CI.md workflow table now carry the third seat
alongside the watchdog and the janitor.

### fix: the merged lane branch now deletes itself in the same breath (night-independent-9, 2026-12-15)

The first fully-automated green Sunday (lane PR #28, 2026-12-15)
exposed the gap: the ship's watchdog exited green the moment it
observed the merge but never deleted the lane branch, GitHub's
"Automatically delete head branches" setting never fires for a
merge the job token performs (an app installation token is not a
user - the janitor's header has carried the fact since
night-independent-8), so the branch stood until the next janitor
pass a day later and read as manual work owed. The watchdog now
deletes the branch with its own hand on every concluded exit: the
merged-observed path, the direct-merge fallback, and the red path
share one `delete_branch` helper (a refused delete is a loud
warning, never a failed green Sunday - the merge already landed);
the timeout exit still leaves the armed pull request to auto-merge
server-side, and the janitor owns everything once it concludes.
Teeth: all four exit paths trained against a stubbed API (13
assertions, MERGED/DIRECT/RED delete, TIMEOUT deliberately does
not while the pull request is open).

### research: night-frontier-Z11 - the Windows ConPTY truth lane and the transition-floor ledger (2026-12-15)

- **The Windows ConPTY truth lane (K4, landed, scoped by its three
  calibration runs).** The honest limit entries 37/38 each named twice
  - "Windows ConHost cannot be exercised in this repo's CI" - is
  narrowed: `cargo check --target x86_64-pc-windows-msvc` passes clean
  from Linux (the platform story already compiled; what was missing
  was evidence), and the new `windows_conpty_torture` CI job
  (windows-2025, pywinpty, 12-minute ceiling) runs torture contracts
  on Windows silicon. Run-3 (job 152691839365) proved the quiet
  contracts: the Z5a paste-wedge regression (quit-through-wedge
  rc=0) and the deadline exit (clean rc=0), with the paste-off and
  focus-off restore sequences crossing the transport verbatim (the
  alt-leave and mouse-off sequences are rewritten by the Windows
  console layer itself; the Linux pty twin keeps asserting all
  four). The storm legs (resize, input flood) ride as
  DEFERRED-CONPTY-STORM-PATH rows carrying their run-3 measurement -
  the same binary that quit cleanly on the quiet legs died under
  the watchdog on the storm legs, and that path needs Windows-side
  debugging (open in FUTURE_BACKLOG 5c). The POSIX-only legs
  (signal-storm, suspend-resume, config-churn's notify backend)
  skip LOUD with the reason in the MASS row - never silent. Termux
  remains unexercised; the residue is now "Termux only" plus the
  registered ConPTY storm path.
- **The transition-floor ledger (K5, landed, green).** Entries 35/56
  pinned the steady state and named the transition residue; the new
  `transition_floor` supermassive leg prices it and PASSES in CI:
  three pinned strace windows (the torture resize cadence, 5 config
  applies, 4 palette switches), each pinned as a BAND per transition
  event - measured on the first runs and calibrated to the real
  kernel numbers: writes per resize flip [3,16] (measured 5.87),
  syscalls per config apply [50,2000], writes per palette switch
  [32,96] (measured 76.25 - the 300 ms chroma wave repaints per
  frame). The floors keep entry 35's one-write law; the ceilings
  catch the K-repaint and quadratic-cascade classes no steady-state
  ledger can see. Four injection teeth beside the band checkers;
  unparsable strace lines are findings, never skipped. The full
  record is
  docs/research/NIGHT_FRONTIER_Z11_WINDOWS_TRANSITION.md.

### research: night-frontier-Z10 - the total-surface replay oracle, the quantizer optimality census, and the scoped minimality seat (2026-12-15)

- **Total-surface replay determinism (K1, landed).** The replay
  oracle now covers every cell-emitting subsystem: the message
  overlay, ghost-kanji events, and the click shockwave, all on the
  anchored virtual clock. Ghost spawns take the frame instant (the
  event engine's last real-clock read); the overlay reveal derives
  from the frame instant instead of `start.elapsed()`;
  `anchor_virtual_clock` re-instantiates the engrave/scorch sidecars
  (their wall-clock stamps were a live-caught divergence source at
  frame 7 of the first cross-run test); the click injects at a pinned
  mid-sequence frame (a pre-loop inject is voided by frame-1 semantic
  invalidation on structured styles - probe-measured, documented at
  the constant). The report grows a coverage certificate
  (`coverage: overlay=300 ghost=91 wave=134` on the pinned sequence)
  with test floors and an armed-vs-core-path digest separation tooth;
  the supermassive battery grows the `replay_coverage` leg. The D4
  engine-oracle vector is deliberately unchanged - the D4 row keeps
  certifying the lean release-lane core render; the replay oracle
  certifies the total surface.
- **The quantizer optimality census (K3, landed).** Every one of the
  16,777,216 sRGB u8 inputs swept against an independent f64 OKLab
  reference (transcribed from the spec inside the test module - zero
  code shared with the shipped f32 path) under two laws:
  never-worse-than-true-nearest beyond f32 rounding (1e-5), and flip
  COST under one JND. Measured verdicts: the 256 search's 62 f32/f64
  flips are all sub-JND in cost; the classic-16 anti-collapse floor's
  250,913 interventions are each priced within one JND of the best lit
  candidate; zero non-floor visible flips. The first census run
  corrected the law's own shape - the gap between two palette slots is
  the palette's resolution (measured 0.041 in the green cube rungs),
  not a quantizer defect; the law binds the flip cost instead.
  Release-mode supermassive lane added; the debug suite keeps the
  golden subset and the reference anchors.
- **The emission-minimality Kani seat (K2, scoped not landed).** The
  bounded-domain for-all over `encode_diff_emission` needs its own
  session (harness tuning against the solver's container inputs under
  kani's limits, the Z12 decomposition to stay inside the documented
  OOM wall). The full design - seam, domain, lemma decomposition,
  calibration tooth, and the honest kill condition - is recorded in
  docs/research/NIGHT_FRONTIER_Z10_TOTAL_SURFACE.md so the next
  session starts at the seat, not the whiteboard.

### fix: night-signature-1 - the logo's detached signature lane documented and the registry sig verdict contract written once

- The owner's local pass (commit `f3483c9`) landed the detached
  OpenPGP signature for the master logo but the evidence docs had
  not learned it: `assets/signature-assets.md` described the
  five-row signed set and said nothing about the `.asc`. The gap
  was documentation-only — the signed-set law already keeps the
  `.asc` outside the sidecars (a signature is evidence about the
  PNG, not an image or a trust anchor) — so the fix is a dated
  paragraph, not a set change: which key cut it (the
  tag-and-commit subkey `825D1B98FC8233A21FDF33266CB3A1E31A796990`,
  expiring 2028-12-01), the two-command verification against the
  repo-pinned public half (no keyserver trip), the provenance (the
  owner's console, 2026-12-15, commit `f3483c9`), and the
  re-signing rule. Verified live before the commit: `gpg --verify`
  answers Good in an isolated throwaway keyring against
  `assets/gpg/maintainer-9877FF11433117A3.asc` (primary
  fingerprint `42A3798A67CAA831A6B3A9269877FF11433117A3`), and the
  project's own regenerator reproduces `assets/signature.b3sum`
  byte-identically over the unchanged five-file signed set.
- The registry channel's sig verdict contract is now written once
  (the night-registry-verdict-1 shape ported from the zelynic
  sibling): a cargo-installed binary answers `cosmostrix sig` with
  5/6 depths, TAMPERED, exit 1 — by design, never a defect. D5
  `commit-signature` refuses because a crates.io source tarball
  carries no `.git` for the build-time verifier to bind to;
  D0-D4 pass. `docs/VERIFY_RELEASE.md` section 4 gains the
  contract subsection, and the README's crates.io section carries
  the one-expectation pointer so a registry reader meets the
  contract before running sig, not after. The contract is proven
  against the exact published crate, not assumed: v100.2.1 was
  installed from the registry with `--locked`, `-V` names
  v100.2.1, and `sig` answered 5/6 TAMPERED with D5's refusal
  naming the missing VCS evidence (2026-12-15, on the record). No
  version bump, no re-release: the v100.2.1 tag and its published
  artifacts are untouched — main-branch docs sync.

### fix: night-depth-cleanup-Z-1 third pass - the sentinel census, truth notes, and sibling-estate links re-verified at the sign-logo head

- The mechanical floor held at the post-sign-logo head before any
  change: docs-audit, stale-hunt, codespell, shfmt, bash -n, and
  yamllint all PASS clean; the depth hunt then found the residuals
  below (source code = truth; dated records keep the spelling of
  their day, per the blade-6 law).
- `test/engine/chroma_dragon_engine/tests/lock_inv13_19.rs`: the
  sentinel tripwire read 23 invariants where the chroma lock family
  has 22 (INV-01 through INV-22). The Z4a pass added INV-20/21 and
  bumped the counter from 19 to 23 — one over; the Z5b pass added
  INV-22 without touching it; the night-depth-cleanup-2 census then
  reconciled the docs to 22 but missed the sentinel, so the assert
  that demands "INV_COUNT must match the actual invariant count"
  mismatched for 27 days. The status line, the comment, the
  constant, and the assert all read 22 now.
- `scripts/gates/docs-audit.py`: the truth-note constants are
  recounted at this head — 3160 `#[test]` fns (2546 in `test/` +
  603 in `src/` + 11 in `build.rs`) and 552 tracked `.rs` files,
  recounted 2026-12-15 (the prior 3145 / 550 values from 2026-12-08
  had drifted behind the latest test additions); the "Phase 9-D
  (final form)" note corrected to Phase 9-E, the value the pinned
  `CHROMA_DRAGON_ENGINE_VERSION` constant actually carries. The
  22-invariants note is re-verified live against the lock tree.
- The sibling-estate references follow the organization move:
  `oxyzenQ/zelynic` and `oxyzenQ/zejtron` answer 301 redirects to
  `oxyzenQ-systems/*` (the repos transferred off the personal
  account), so the blade-6 exemption's premise — they live on the
  personal account — no longer holds. The two live carriers take
  the organization-canonical spelling (`fuzz/Cargo.toml` lane
  provenance comment, `scripts/ci/supplychain-verdict.py`
  sentinel-identity comment); dated records (`docs/research/`,
  `docs/audits/`, CHANGELOG history) keep their day's spelling, and
  the owner profile links (`github.com/oxyzenQ`,
  `github.com/oxyzenQ.gpg`) stay as they are — the profile itself
  never moved (verified live, HTTP 200).
- `benchmark/.gitignore`: the regeneration note drops the deleted
  `scripts/run_scaling_benchmarks.py` mention — the script is gone;
  `benchmark/benchmark.sh` is the regenerator.
- `docs/FUTURE_BACKLOG.md`: the standing triage census refreshes to
  the 2026-12-15 recount (3160 / 552 / 82 shell+python scripts:
  47 `.sh` + 35 `.py`), and the header ledger gains this
  third-pass outcome record.

### fix: night-depth-cleanup-Z-1 second pass - the cleanup floor re-baselined at the org-move head

- The mechanical floor held at the post-blade-6 head before any
  change: language-audit, stale-hunt, emoji-audit, scope-census,
  codespell, shfmt, bash -n, and yamllint all PASS clean; the depth
  hunt then found three drifts the gates either mis-parse or
  self-carry.
- `scripts/gates/docs-audit.py`: the negation-context trailing
  window widens from 2 to 4 lines — the aur.yml dated record's "was
  removed" verb sat four wrapped-prose lines below its citation, so
  a correctly-kept historical record read as a defect
  (night-depth-cleanup-Z-1 finding, registered in
  docs/FUTURE_BACKLOG.md).
- The same gate's truth-note constants are recounted (the
  stale-count hunter carried stale counts): 3145 `#[test]` fns
  (2546 in `test/` + 599 in `src/` + 11 in `build.rs`) and 550
  tracked `.rs` files, both recounted 2026-12-08; the prior values
  (3138 / 547, recounted 2026-11-20) had drifted behind the
  blade-4/5 test additions.
- `docs/FUTURE_BACKLOG.md`: section 3's triaging guidance mirrors
  the recount (3145 / 550 / 79 shell+python scripts in `scripts/`,
  44 `.sh` + 35 `.py`), and the header ledger gains the dated
  second-pass outcome record. Standing policy recorded with it:
  re-count the truth-note constants at every depth pass, not just at
  every corpus rule change.

### fix: night-cyber-blade-6 - the repository references move to the oxyzenQ-systems organization end to end

- The repository moved to `github.com/oxyzenQ-systems/cosmostrix`
  (the personal-account URL still answers with a 301 redirect, so
  no shipped link ever broke), but the tree still carried the old
  personal-account spelling everywhere. This pass rewrites every
  live reference to the organization owner: the update lane
  (`src/platform/update.rs` API/releases URLs and its 404 message,
  `src/platform/root_guard.rs` refusal text), the metadata surface
  (`Cargo.toml` repository field, `NOTICE`, `README.md` raw asset
  and badge URLs plus the install-from-source `REPO` variable,
  `CONTRIBUTING.md`, `TRADEMARK.md`, `KNOWN_ISSUES.md`, the live
  docs under `docs/`), the AXP1-ZnQ probe path
  (`repos-for-ci/github-web.txt`), and the canonical-URL assertions
  in `test/tests/loc.rs`, which now pin the organization URL.
- Intentionally unchanged: the owner profile links
  (`github.com/oxyzenQ` in README/TRADEMARK/COMMERCIAL_LICENSE and
  the VERIFY_RELEASE GPG key surface) and every sibling-repo
  reference (`github.com/oxyzenQ/zelynic`, `github.com/oxyzenQ/zejtron`)
  — those live on the personal account and resolve live. Historical
  records (`docs/archive/`, `docs/audits/`, `docs/research/`,
  the released CHANGELOG eras) keep the spelling of their day.
- `.github/FUNDING.yml` already carried `open_collective:
  oxyzenQ-systems` from the blade-2 support-channel pass; verified,
  not re-touched.

### feat: night-cyber-blade-5 - the AUR support retires end to end

- Owner decision: the AUR packaging lane carries a maintenance burden
  with no remaining gains investment, so the support is removed with
  zero residual. `aur/cosmostrix-bin/` (PKGBUILD + .SRCINFO) and
  `.github/workflows/aur.yml` are deleted from the tree, and
  release.yml no longer posts the `aur-sync` repository_dispatch
  after a GitHub Release publishes.
- The version pipeline sheds the AUR surfaces with it:
  `version-to.sh` drops the PKGBUILD/pkgver/.SRCINFO sync and
  verification steps (Cargo.toml, Cargo.lock, the README install tag,
  the ride-along crates, and the release ledger remain the full
  surface), `rust-version-to.sh` and `check-rust-version-sync.sh`
  drop the aur.yml skip entries, `gate-keepers.sh` yamllint lints
  only `.cargo` under the relaxed inline config, and Cargo.toml's
  publish exclude list loses the `aur/*` line.
- The live docs stop describing a lane that no longer exists: the
  README AUR install section, the ABOUT_CI workflow row and publish-
  channel exception, the SUPPLY_CHAIN AUR verification section and
  permissions list, the RELEASE_GUARD Gate 11, the RELEASE_CANDIDATE
  metadata check and rollback bullet, the RULES PKGBUILD assertion
  examples, the MAINTENANCE dormant-channel list, and the AXP1-ZnQ
  resolver-pool note. `test/docs_tests/metadata.rs` drops the two
  PKGBUILD/.SRCINFO include_str tests (the tautology-guard and
  install-tag guards stay), and the config search-order doc comment
  names the system package instead of the retired channel.
- Dated records keep their history per the frozen-record law: era
  archives, dated audits and research notes, HIST_BENCH, and the
  INNOVATIONS entry that names the archive layout the PKGBUILD
  depended on are not rewritten. The FUTURE_BACKLOG change-note
  gains the retirement framing so the stale-path scan reads it as
  intentional history.
- Owner-side follow-up outside this repository: the
  `cosmostrix-bin` package page on aur.archlinux.org must be deleted
  (or orphaned) by the owner account - no repo-side change can
  remove a published AUR package.

### feat: night-cyber-blade-4 - the realtime resource contract test pins the runtime resource envelope

- The new lane (`.github/workflows/resource-contract.yml`, push +
  dispatch) builds the release shape once and then measures the
  compiled binary end to end with `scripts/bench/resource_contract.py`:
  cold start under a real pty (`--duration 6`), warmup
  (`--duration 20`), and the sustained full-rate benchmark shape
  (`--bench-duration 180s --bench-io`, the same dispatch the soak lane
  rides), all sampled at 10 Hz from /proc (VmRSS, VmHWM, threads, fds,
  major faults, context switches, wchar) with CPU accounting closed by
  the children rusage delta at reap.
- The contract verify turns any measured violation red: peak RSS
  <= 8192 KiB, sustained RSS drift <= 512 KiB (the 3-minute leak
  canary; the soak lane stays the slow-window authority), startup
  first tty byte <= 2.0 s, interactive CPU <= 110% and full-rate
  <= 125% of one core, threads <= 2, fd delta <= 2, major faults
  <= 4 after warmup, emitted bytes > 0, and a total measurement
  window <= 300 s (the owner's five-minute law for this lane).
- Threshold derivation is measured, not aspirational: the calibration
  run peaked at 6472 KiB (the owner's 5 MiB example does not hold
  against the real binary and is deliberately not shipped as a
  failing contract), the pty-fork children rusage ru_maxrss reads the
  interpreter's fork-COW image (18.9 MiB) rather than the renderer,
  so VmHWM - the kernel's monotone high-water counter - is the peak
  metric, and the sustained plateau is flat (drift 0 KiB) on the
  calibration shape.
- Reports land in `logs/resource_contract_*` (.txt, .json, and a
  per-phase 10 Hz samples csv), uploaded as the run artifact; the
  sentinel rows mirror the supermassive MASS-RESULT shape
  (CONTRACT-RESULT + CONTRACT-VERDICT, exit 1 on any FAIL). The
  harness, the workflow table row, and the scripts inventory carry
  the reference chain.

### fix: night-cyber-blade-3 - the IP-EVIDENCE triple-hash manifests recalculate after the SPDX header pass

- The license strength pass headed the five evidence prose files
  (HUMAN-RECORD.md, DECISIONS.md, CONVERSION.md, README.md,
  timeline.md) without recalculating the evidence manifests, so the
  gate-keepers BLAKE3/SHA-512/SHAKE256 lanes read a mismatch and
  blocked main (run 47757942472). All three lanes regenerated with
  the one recipe (scripts/dev/generate-evidence-manifests.sh, the
  in-repo pure-Python BLAKE3 mirror writer); the local gate reports
  9/9 OK per lane with the frozen master intact.

### feat: night-cyber-blade-3 - every SPDX header carries the valid LicenseRef-Commercial expression

- The license strength pass the header gate demanded:
  `scripts/gates/check-headers.sh` pins
  `EXPECTED_LICENSE="AGPL-3.0-only OR LicenseRef-Commercial"` while
  170 tracked files still carried the bare-word
  "AGPL-3.0-only OR Commercial" form in their headers - a shape the
  SPDX spec does not define (the manifest already documented that
  cargo-deny rejects it as an unknown term). All 962 SPDX-carrying
  files now express "AGPL-3.0-only OR LicenseRef-Commercial", and the
  gate reports 952 checked / 0 wrong.
- The single human surface stays in the clean form by design
  (night-ux-orion-2): the -V License line renders
  "AGPL-3.0-only OR Commercial" from the diagnostics LICENSE_LINE
  constant, and the Cargo.toml manifest comment now states the
  machine/human split accurately instead of claiming the headers
  render the clean form.
- Dated history keeps its prose mentions: the era archives and the
  changelog entries describing past releases were not rewritten -
  only the machine-readable header regions moved.

### docs: night-cyber-blade-2 - the support channel moves from Ko-fi to Open Collective

- The financial support policy consolidates on one door:
  opencollective.com/oxyzenQ-systems. The README top badge and the
  Support section badge now render the Open Collective shields mark
  in the brand purple #A855F7 (the retired Ko-fi badge carried the
  stale violet #7C3AED - the last non-brand purple on a public
  surface), and the one-support-channel sentence, the trademark tip
  paragraph, and the COMMERCIAL_LICENSE.md donation paragraph name
  the new door.
- Ko-fi references in the dated 2026-12-01 history notes stay as
  history; nothing live points there anymore.

### feat: night-cyber-blade-1 - the release lane moves to the LTS SIGN-CI subkey behind a hardened three-stage signing gate

- The maintainer trust anchors migrated to the new LTS key: the
  pinned primary fingerprint is now
  `42A3798A67CAA831A6B3A9269877FF11433117A3` (ed25519, certify-only,
  no expiry) and the armored public half under `assets/gpg/` was
  re-exported, cross-verified against keyserver.ubuntu.com,
  keys.openpgp.org, and the GitHub gpg_keys channel, and re-recorded
  through the project's own BLAKE3 regenerator (the image digests
  stayed byte-identical, proving the mirror). The retired
  `F5324E0967F104D58CE025F347A50AEF4B65AAC2` pin lives on in the
  docs as the legacy key for pre-migration artifacts only.
- Release signing now uses the dedicated SIGN-CI subkey
  `04A4E2E83F008DB5EDD3E3C8FE651912005874A7` (expires 2029-12-05),
  selected explicitly by full fingerprint - never "whatever imports".
  The old `GPG_PRIVATE_KEY` / `GPG_PASSPHRASE` secret names are
  retired for `GPG_SUBKEY_SEC` / `GPG_SUBKEY_PW`, and the export's
  keyring census refuses anything but exactly one usable signing
  subkey: a locally stored primary secret (`+` on the sec record) is
  a hard refusal, the verified `sec#` stub shape is the only primary
  accepted.
- The release workflow is now a three-stage trust boundary -
  ci_gate / build lanes -> `sign_artifacts` -> `publish_release` -
  with the signing secrets reachable only inside the protected
  `release-signing` environment on a dedicated ephemeral job: the
  build jobs never see them, the publish job never sees them. The
  signing job validates the tag-to-source-commit binding, verifies
  the build stage's mandatory sha512 sidecars (provenance gate),
  signs every archive detached, verifies every signature against the
  repo's pinned public key, and stages only the `.asc` files; the
  publish job re-verified each pair with the public key alone before
  anything reaches the release page. The old
  skip-signing-when-secret-missing path that shipped checksums-only
  releases silently is retired: signing is fail-closed now.
- The signing grammar lives in one locally provable implementation,
  `scripts/release/sign-release-artifacts.sh` (sign + verify modes,
  isolated 0700 GNUPGHOMEs, cleanup trap, no passphrase export into
  the step environment); the local proof harness ran 11/11 - happy
  path, wrong-pin refusal, usable-primary refusal, missing-secret
  refusal, tampered-artifact refusal, verify-mode missing-signature
  and foreign-key refusals, and zero leftover keyring dirs.
- Swept the stale key references: the D5 commit-signature lane
  (`build/gpg.rs`, `src/diagnostics/sig_commit_sig.rs`,
  `scripts/release/prove-d5-lane.py`), the maintenance.yml key
  expiry lane, the keyserver probe catalog, the AUR PKGBUILD header,
  `docs/VERIFY_RELEASE.md`, and the README release-verification
  section all name the new key now.

### fix: night-ci-kernel-best-3 - the kernel-best rootfs container stops talking to the ubuntu round-robin CDN entirely

- Attempt 4 (with the night-ci-kernel-best-2 host networking) failed
  with the identical signature: both apt ceilings consumed inside the
  container, exit 124, while the same job's own host-side steps stayed
  healthy - "Install qemu + cpio" (host apt) finished in 16 seconds
  four steps earlier, and the kernel pool fetch over curl took 3
  seconds. With host networking and shared DNS, the network path and
  the resolver are ruled out, and the evidence row leaves one
  surviving variable: the destination mirror. The host talks to the
  azure regional pin and the mirrors.edge.kernel.org rescue CDN; the
  container still talked to the archive.ubuntu.com and
  security.ubuntu.com round-robin CDN, which served only dead nodes
  to this runner class all afternoon.
- The fix routes the container's sources onto the same rescue CDN the
  host side already trusts: archive.ubuntu.com and security.ubuntu.com
  now rewrite to mirrors.edge.kernel.org after the azure/ec2 rules (so
  the container inherits byte-consistent mirror behavior with the
  host). The sed rules were verified locally against a mock ubuntu
  sources pair (list and deb822 forms, no double rewrite of the
  azure-pinned lines).
- The container exec also prints a two-row evidence probe (DNS row
  plus a TCP row against the rescue CDN) before apt, so any future
  failure of this step is diagnosed by reading two lines instead of
  guessing at a fifth hypothesis.

### fix: night-ci-kernel-best-2 - the kernel-best rootfs container moves onto host networking after the bridge egress died

- Attempt 3 (with the night-ci-kernel-best-1 IPv4 pin) failed with the
  same 45 s + 70 s double-ceiling signature: the container apt never
  reached any mirror through the docker bridge either. With the
  address family ruled out, the bridge egress itself was the next
  suspect layer, and the fix moved the rootfs assembly container onto
  --network host - the exact network path the host-side apt calls in
  the same workflow prove out. The --dns heal became moot under host
  networking (docker would ignore it) and was dropped rather than left
  as a lie; the mirror rescue, the IPv4 pin, and the ceilings stayed.
- Attempt 4 kept the signature (the mirror hypothesis in
  night-ci-kernel-best-3), so this change alone was not the cure - it
  stays in as the correct fallback layer of the zejtron law and one
  fewer moving part between the container and the healthy host path.

### fix: night-ci-kernel-best-1 - the kernel-best container apt rides the same ForceIPv4 pin every host apt call already carries

- The Supermassive Kernel lane's kernel-best job failed three times in
  a row on 2026-12-01 (13:46, 13:56, 14:02 UTC attempts) at "Assemble
  the kernel-best micro-VM rootfs", each with the same signature:
  exit 124 after exactly the 45 s + 70 s apt ceilings inside the
  rootfs container, zero output in between - apt never reached any
  mirror from the container, while the same step's host-side apt
  calls (all eight of them across both lanes) completed fine.
- The asymmetry: every host-side apt-get in supermassive-kernel.yml
  carries -o Acquire::ForceIPv4=true (the documented mirror-rescue
  law, night-T-2 / night-netrunner-Z2), but the two container-side
  docker exec apt calls were left without the pin. A broken
  docker-bridge IPv6 egress on the runner then consumed both ceilings
  with connection attempts that never succeed - the exact disease the
  container's --dns heal (night-T-2 follow-up 15) exists for on the
  resolver side.
- The fix is the missing pin on the two container apt calls (update
  and install), making the container twin byte-consistent with its
  host twin; ceilings and retry law unchanged. The supermassive-kernel
  CI lane itself is the verification bench for the fix.

### audit: night-internal-audit-1 - the malware, spyware and ransomware question answered with re-runnable evidence at the 2e0c552 head

- The owner asked the internal-trust question for the long-term
  record: does the project carry malware, spyware, ransomware, or any
  hidden harmful purpose? The answer is documented end to end in
  docs/audits/NIGHT_INTERNAL_AUDIT_1_AUDIT_2026-12-01.md, organized
  by capability class (network, telemetry, destructive filesystem,
  subprocess/persistence, obfuscation and embedded payloads, unsafe,
  dependencies, CI) with a file-and-line citation for every claim.
- The sweep evidence: zero network capability in src/ and build.rs
  (three raw hits, all "hyperbolic"/"hyperthreading" prose); the one
  network behavior is the opt-in --check-update GET that sends
  nothing back; the environment census reads terminal-identity and
  config-path variables only; the production write surface is the
  safepath-whitelisted config directory with the single
  remove_dir_all site sitting inside a test helper; the Command
  census holds the opt-in update check, the stty/reset/tput terminal
  repair ladder, and the build.rs metadata probes; zero encoded
  payloads and zero embedded blobs beyond inventoried brand assets,
  GPG keys, and fuzz seeds; the unsafe-census gate pins 61 unsafe
  lines across 17 files with the render core compiler-forbidden; all
  121 lockfile crates are recognized ecosystem names.
- The project's own enforcement gates were re-run live at this head
  and pass: scope-census (never-be contract holds), unsafe-census,
  emoji-audit, comment-style, and check-permissions (after the
  fresh-clone umask normalization the night-business-1 entry
  describes). docs/SECURITY_AUDIT.md and the README Security section
  now point at the trust audit so the standing references stay
  current.

### fix: night-business-1 - the public crypto receive addresses retire to the root: Ko-fi plus email contact is the whole policy

- README.md and COMMERCIAL_LICENSE.md carried three crypto receive
  addresses (Solana, Ethereum, Bitcoin Taproot) for tips and license
  payments, backed by three payment QR codes under assets/qr/. The
  owner withdrew the addresses and deleted the wallet behind them: no
  one controls those addresses anymore. Every payment surface now
  states the retirement in plain text - never send funds to the old
  addresses, however small; anything sent there is unrecoverable.
- Removed to the root: the README Crypto donations section (replaced
  by a dated public notice carrying the final Oxyzen public policy),
  the COMMERCIAL_LICENSE address blocks with their QR embeds and the
  CoinGecko/CoinMarketCap rate prose, the three qr images
  (assets/qr/ deleted), the three sidecar rows in
  assets/signature.b3sum (regenerated with the project's own
  byte-exact regenerator, 8 entries to 5, the five surviving digests
  byte-identical to the pre-edit sidecar), the matching table rows
  plus a dated retirement entry in assets/signature-assets.md, and a
  dated note in assets/tools.md.
- Payment is now private-by-contact: USD-pegged, settled through
  `oxyzenQ@proton.me` after an email exchange; COMMERCIAL_LICENSE
  (pricing intro, Payment, Verification Process, trademark
  relationship), docs/LICENSING_FAQ.md, and the README
  commercial-licensing section are synced to the same story. The
  policy, stated once in README Support and mirrored in
  COMMERCIAL_LICENSE.md: Ko-fi for financial support, Proton Mail for
  business and communication, no public crypto donation address,
  personal wallets stay separate from project infrastructure.
- The archived era changelog (docs/archive/CHANGELOG-V100.0.6-ERA.md)
  keeps its historical narrative verbatim: it contains no address
  strings and no payment instructions, and archive history is not
  rewritten.
- Docs, images, and the asset sidecar changed; no Rust code touched,
  so no benchmark A/B applies.

### fix: night-depth-cleanup-2C-1 - the scripts README tables claim every script and now list every script

- The gates, dev, ci and release directory rows omitted 11 tracked
  scripts while their purpose prose asserted full coverage: the
  census seats (cas-census.py, lock-census.py, scope-census.py,
  unsafe-census.py), the evidence-hash and package-size guards, the
  IP-EVIDENCE manifest generator, the workspace-wide update worker,
  and the release trio (repro-build.sh, prove-d5-lane.py,
  regenerate-signature-b3sum.py).
- Each row's purpose prose gained the one phrase that describes the
  additions; every name was checked against the tracked tree so the
  table and the directory now agree one-to-one.
- Verified: git ls-files per directory compared against the edited
  rows; docs-audit and markdownlint-clean formatting preserved.

### fix: night-depth-cleanup-2C-1 - version-to.sh stops pointing at a docs/examples directory that does not exist

- The update_docs section header and its call-site step comment both
  said "Update docs/examples"; no docs/examples directory exists in
  the tree and the function actually rewrites the TAG= line in the
  DOC_FILES pair (README.md, docs/workflow/ABOUT_CI.md). Both
  comments now say what the function does.
- Comment-only change: no behavior, no script body, no doc file
  touched. Verified with bash -n and the comment-style gate.

### fix: night-depth-cleanup-2C-1 - the visual preset switcher works again (the extractions had cut its legs off)

- scripts/depth/apply-visual-preset.sh still read all 17 battle
  constants from src/central_control_rains/mod.rs alone, but 12 of
  them moved to atmosphere.rs and parallax.rs since the battle, and
  PHOSPHOR_DECAY_RATE became calibration-derived
  (phosphor_calibration.rs: 1.0 / (0.025 tau x 5.0 scale) = 8.0), so
  every command died on the first missing constant and the tool was
  dead, not just its comment - while VISUAL_IDENTITY.md still
  instructed applying the champion with it.
- The switcher now reads and patches each constant in its real home
  file (mod.rs 5, atmosphere.rs 5, parallax.rs 6 - the 16 switchable
  parameters) and writes only the files that change; the derived
  17th constant left the tables and the header explains why. The
  champion labels caught up to the recorded 2026-08-23 verdict
  (Deep Focus is the identity, cinema-noir the revert seat).
- Verified end to end on the real tree: show detects deep-focus
  (16/16 values match the source), apply cinema-noir patches 15
  constants across the three files, show then detects cinema-noir,
  apply deep-focus restores, and git status comes back byte-identical
  to the pre-test tree.
- docs/VISUAL_IDENTITY.md synced: the truth sentence, the
  disambiguation row, the tune section and the constant locations now
  reflect the three-file layout, and the decay-rate row documents the
  derivation that preserves the same 8.0. No binary behavior changed
  (the committed tree is byte-identical to the pre-pass source), so
  no benchmark A/B applies to this batch.

### fix: night-depth-cleanup-2C-1 - the incubator README counts catch up to the engine they describe

- The subsystem table still carried the 2026-08-19 relocation-era
  figures (cloud ~6,000, frame.rs 404, terminal ~1,500, runtime.rs
  312) while the engine has tripled since: measured with wc -l,
  cloud/ is 33,913 lines, frame.rs 502, terminal/ 3,224, runtime.rs
  331, and the directory total is 38,032 - so the "~8K LOC" prose
  claim became "~38K LOC".
- The re-export call-site census drifted the same way: 54/44/17/109
  (= 224) became 49/61/31/70 (= 211) as call sites migrated; the
  sentence now carries the measured numbers.
- The incubator's own size claim at the top of the file (~200 LOC)
  was measured at 626 lines across four files and now reads ~630.
  The dated rename-history entries keep their era figures verbatim.
- Verified: every number re-measured with wc -l and grep counts in
  the same pass, not copied from the old text.

### fix: night-depth-cleanup-2C-1 - the doc registry admits the two live docs it missed

- docs/MASTER-ASSET-GOVERNANCE.md had no registry row despite the
  index law ("add to this index") and the root README citing it as
  the asset-governance standard; it joins the Licensing & Trademark
  table next to TRADEMARK.md.
- The meta-docs line lists the root-level policy docs but skipped
  SECURITY.md, the private vulnerability-reporting policy every
  GitHub repo surfaces; it is listed now.
- Verified: both rows point at tracked files, and the docs-audit
  reference and stale-path sections stay green.

### fix: night-depth-cleanup-2C-1 - the CI workflow table and the ten-minute law tell the whole truth

- The kani row enumerated three of the four proof harnesses; the
  density-calibration must-refute tooth (its own micro job, the red
  path proven live) was missing from the list. It is named now.
- The aur table row said the trigger is "release" while the workflow
  and the doc's own blind-trigger section say `repository_dispatch`
  [aur-sync] + manual dispatch; the row now matches the workflow.
- The ten-minute law paragraph excused only the `check` job from the
  10-minute cap but `macos_build` also carries a documented
  15-minute ceiling (night-depth-hardening-Z1, the cold aarch64
  release build); the law now names that lane alongside the
  model-checking ceiling.
- Verified against the workflows themselves: kani.yml runs exactly
  four micro jobs, aur.yml declares the two triggers, ci.yml:544 pins
  macos_build at timeout-minutes: 15.

### fix: night-depth-cleanup-2C-1 - the chroma lock phase catches up to its own version constant

- The source truth moved the chroma engine to 9-E
  (`CHROMA_DRAGON_ENGINE_VERSION = "9-E (locked)"`, the lock suite's
  INV-1 sentinel) but nine live-corpus doc sites still said
  "Phase 9-D" in present tense: the README engine tiers, the feature
  list, the verification table and the misconception section, the
  docs/README.md registry row, the INNOVATIONS intro line,
  FUTURE_BACKLOG's current-numbers line for triagers, and the chroma
  engine README header. All nine now read Phase 9-E.
- The chroma engine README header also described the lock suite in
  its pre-Z5b shape (two files, 23 invariants); it now names all four
  suite files (`lock.rs`, `lock_inv13_19.rs`, `lock_inv20_z4a.rs`,
  `lock_inv22_z5b.rs`) and the recounted 22 invariants, matching
  THREE_DRAGON_ENGINES.md's recount and PROOF_ATLAS's INV-01..INV-22.
- Dated records stay verbatim per the audit exemption set: the
  INNOVATIONS entry-11 title and the PROOF_ATLAS row keep their
  9-D-era heading, the phase-history table keeps its 9-D row, the
  2026-08-19 audit-findings section keeps its era phrasing, and the
  ENDURANCE Z9-D leg names are a different identifier entirely.
- Verified: a live-corpus grep shows zero present-tense 9-D claims
  left outside the dated records, and the docs-audit, language,
  emoji and hype-words gates stay green after the edit.

### audit: night-cafe-mclaren-6 - the registry tarball gets its own CI gate (the 413 refusal class fails in CI now) and the bench labs sweep refreshes on the current host

- The gate: scripts/gates/check-package-size.sh builds the real
  .crate (cargo package --locked --no-verify) and asserts its byte
  count against crates.io's documented hard upload cap of 10,485,760
  bytes - equality fails too, headroom is the contract. It is wired
  as its own package_size job in ci.yml (needs security +
  version-sync, its own 5-minute timeout) because cargo package needs
  the toolchain and the version-sync job above it is deliberately
  toolchain-free. The gate refuses dirty trees on purpose: untracked
  or modified files change the measured bytes, and a size verdict
  over a tree that will never publish is a lie. Measured on this
  tree: cosmostrix-100.1.3-dragon.2.crate = 2,724,062 bytes (2.60
  MiB, 7.40 MiB headroom). The gate joins the check-release-ledger
  family in shellcheck-clean form and carries the full incident story
  in its header, so the next reader knows which 413 it prevents.
- The sweep: ./benchmark/benchmark.sh sweep rebuilt the default
  release profile and re-swept 1x1 through 7680x4320 (monolith) on
  the current 2-vCPU Xeon host - the first fresh sweep since the
  stable cut. Metric formulas were independently re-verified
  (entropy exactly 1.0 at half-half, Gini exactly 0 on uniform and
  -> 0.8 on monopoly; 2000 random cases, zero mismatches), and the
  per-row consistency law avg_frame_ms x avg_fps = 1000 holds within
  rounding on every tier. The 80x24 tier reproduces the previous
  committed table within ~1% (65,775 vs 66,343 avg FPS). BENCH_LABS.md
  lines 11-36 were re-injected from the new CSV; the stale leftover
  oversized-tier rows from two older partial runs are gone, the
  8K memory prose now reads the fresh run (~2.0 GiB RSS, heap
  retained ~0, not the stale 538 MiB allocator figure), the
  regeneration note carries the fresh date and the 2026-09-14 CSV
  divergence (85,698 at 80x24 that day - machine- and load-dependent,
  per the doc's own disclaimer), and the Notes stability line states
  the fresh verdicts per tier. The new sweep CSV/MD pair rides the
  commit force-added, continuing the tracked-on-purpose precedent of
  the 2026-09-14 pair (the benchmark/.gitignore ignores sweep
  artifacts; the tracked ones were force-added around them). The
  sweep .md header now carries the multi-line SPDX spelling the
  header gate parses - the generator's single-line form glued the
  closing --> into the parsed expression and the gate called it
  malformed, so the generator emits the block form from now on.
- The inject script: the BENCH_LABS.md auto-inject ate the blank line
  between the intro prose and the ## Environment heading on this run
  (head -n 10 keeps the prose, the block opens with the heading) -
  benchmark.sh now emits the separator blank explicitly, and the
  shellcheck style finding that came with the first draft is settled
  by the grouped redirect.

### audit: night-cafe-mclaren-5 - the registry tarball drops the 9.2 MB demo webp (HTTP 413 fix) and the README media rides absolute GitHub raw URLs

- The failure: the v100.1.3-dragon.2 publish job died in 1m36s on
  crates.io's hard answer - `status 413 Payload Too Large: max upload
  size is: 10485760`. Root cause: commit d980fcc grew the demo asset
  assets/cosmostrix-video.webp from 4,703,808 to 9,217,878 bytes the
  same day the tag was cut, and the [package] exclude lane covered
  `assets/*.gif` and `assets/*.png` but not `*.webp` - the webp rode
  the tarball (dragon.1 shipped the 4.7 MB webp inside a
  7,285,202-byte crate; dragon.2 predicted ~11.25 MiB, over the cap by
  ~1.25 MiB). No gate watched package size, so nothing flagged the
  jump before the registry refused it.
- The fix keeps the asset untouched - full quality, full 30-second
  duration, blackhole scene intact, still tracked in git under its
  BLAKE3 signature row: the lane now excludes `assets/*.webp`, so the
  registry tarball drops to ~2.6 MB measured, and the README renders
  the showcase media from absolute raw.githubusercontent URLs instead
  of repo-relative paths. That also settles the crates.io showcase
  question with the facts: crates.io serves only the README HTML it
  renders from the tarball, never the tarball's other files, so
  repo-relative media srcs were broken on the crate page all along
  (the PNGs have been excluded since the lane existed). Absolute URLs
  make GitHub, crates.io and docs.rs render the same media, and the
  AI_AGENTS_READ_THIS.md gate link rides the same absolute form.
- Verified before push: cargo package --locked builds a
  cosmostrix-100.1.3-dragon.2.crate with no webp inside and README.md
  still aboard (the readme field), the tarball bytes measure under
  the 10 MiB cap with margin, and the release-ledger shape gate
  passes on the edited file.

### audit: night-cafe-mclaren-4 - the message family refuses attached values outright: space and equals are the only accepted forms (-m, -mb, -mfs)

- The gap: the owner's second probe after mclaren-3 - "masih bisa …
  aneh". mclaren-3 made `-mb<text>` expand to a CORRECT bordered
  message, but the token was still silently ACCEPTED as message data.
  The strict contract the owner is driving at is refusal, not
  reinterpretation: a flag-shaped token whose tail is message text
  must error, exactly like a typo'd long flag does (`--mbx` → clap's
  unknown-argument error). mclaren-3's expansion is superseded - both
  fixes kill the silent swallow, this one kills it harder.
- The full-flag audit that scoped the rule: 12 short flags exist
  (`-c -C -f -S -d -s -m -h -V -v -b -g -l -M`). Every value-taking
  short EXCEPT the message family already errors loudly on attached
  garbage, proven against the binary: `-fabc` → "invalid value for
  --fps: abc", `-czzz` → "unknown color", `-Czzz` → "unknown charset",
  `-bzzz`/`-Mzzz` → invalid value, `-gzzz` → expected NUM1,NUM2,
  `-dzzz`/`-Szzz` → invalid value, `-sfoo` → boolean cluster then
  loud fps error (prevalidation also pins the canonical grammar for
  the attached spellings). Free-form message text is the ONE value
  class that cannot be validated - garbage silently SUCCEEDS there
  and nowhere else - so the refusal lands exactly on the family:
  `-m<text>`, `-mb<text>`, `-mfs<style>` (valid style suffixes
  included) all exit 2 with a clap-format tip naming the accepted
  forms. The validated lanes keep their getopt attached convention
  (`-f60`, `-S12` verified end-to-end).
- The refusal retires the old attached side effects with it: an
  attached `-m` message starting with "fs" or "b" (`-mfss is my
  message`, `-mblaze`) no longer resolves to a shorthand - it is
  refused with the tip. Space and equals stay: `-m "hello"`,
  `-m=hello` (clap-native, verified), `-mb "hello"`, `-mb=hello`,
  `-mfs fade`, `-mfs=fade`. Bare `-mb`/`-mfs` keep their
  missing-value clap errors (night-dragon-fly-2 contract).
- Mechanics: one pure routing predicate
  (`message_attached_refusal_token`) + one branded error helper
  (`die_message_attached`, clap-format "unexpected argument … found"
  - why-tip via `ux::die_input_with_usage`), checked after the bare
  and equals arms so `-mb=x` still expands and never re-prefixes as
  "-mb" + "=x". The first predicate draft leaked `-mfs=fade`/`-mb=x`
  into the generic -m lane (their "-mf…"/"-mb…" prefix reads as
  attached there) - caught by the spares test before any commit; the
  generic lane now excludes every mfs/mb-lane token. The old
  `die_mfs_typo` + `is_valid_style_value` + the ValueEnum import are
  deleted (the attached lane no longer validates content - it refuses
  the class; the equals form hands garbage to clap's ValueEnum check).
- Ripple: the depthtest expansion-fuzz pool drops `-mhello`,
  `-mfsfade`, `-mfsradar` (the whole attached class is now a designed
  process exit - same reason the invalid-style suffixes were already
  excluded); the prevalidation test's comment now states the ownership
  handoff (prevalidation passes `-mhello`, argv_expand refuses it);
  `--help` documents the refusal on `-m` and `-mb`.
- Proof: 11/11 argv_expand tests (predicate covers the whole family +
  the bare/equals/validated spare list), 40/40 depthtest, full bin
  suite 3126/3126, clippy --all-targets clean, fmt clean. Binary:
  all five refusal probes exit 2 with per-lane tips
  (`-mbxxsaadadala`, `-msbg`, `-mhello`, `-mfsfade`, `-mblaze`); all
  accepted forms render correctly in the verbose dump (`-m sbg` →
  "sbg" border: false, `-m=sbg` → "sbg", `-mb hello`/`-mb=hello` →
  border: true, `-mfs fade`/`-mfs=fade` → fade, `-f60`/`-S12` →
  attached values on validated lanes untouched).

### audit: night-cafe-mclaren-3 - the -mb shorthand honors its own attached form: `-mb<text>` is a bordered message, never a silently unbordered one

- The gap: the owner's probe `cosmostrix -v -mbxxsaadadala` displayed
  message "bxxsaadadala" with border: false. The expansion table
  handled bare `-mb` + value and `-mb=<text>`, but the attached
  `-mb<text>` had no arm - the raw token leaked to clap, which parsed
  it as `-m` with the attached value "b<text>": both semantics of the
  shorthand silently lost (the border dropped AND the leading "b"
  eaten into the text), while a typo'd long flag (`--mbx`) gets
  clap's strict unknown-argument error - the exact asymmetry the
  owner flagged as "should be strict".
- The fix mirrors the lane's own precedents (night-dragon-fly-2 fixed
  the bare form's leak; the -mfs lane documents the principle: a
  shorthand-shaped token must honor the shorthand, never silently
  degrade into a different flag's semantics - "a silent footgun"):
  `-mb<text>` now expands to `--message-border -m <text>` - the token
  does exactly what it spells. Free-form text needs no validation
  (unlike the -mfs style enum), so the attached form is always a
  bordered message, and the equals form is checked first so `-mb=x`
  never re-prefixes as "-mb" + "=x".
- Documented side effect (same class as the -mfs one): an attached
  `-m` message starting with "b" (`-mblaze`) routes to the shorthand
  - bordered "laze". The space form (`-m "blaze …"`) or the equals
  form (`-m=blaze`) reaches a literal unbordered one. The module doc
  table, the side-effect paragraph, and `--help`'s `-mb` entry now
  carry both the form and the side effect.
- Proof: three new expansion tests (attached expansion, equals
  precedence plus "=" inside text, side-effect and pass-through
  guards covering the untouched `-m "blaze"` / `-m=blaze` /
  `--mblaze` lanes) and an end-to-end binary run: `-v -mbxxsaadadala`
  now reports `message: "xxsaadadala" (11 chars, border: true)` in
  the verbose dump (was `"bxxsaadadala"` border: false), while the
  space form `-mb hello` is byte-for-byte unchanged.

### audit: night-cafe-mclaren-2 - every quoted runtime value in verbose and the perf report tracks its engine constant (entry backfilled - the commit landed without its ledger line)

- The gap: two dishonesty-class ants from the owner's live `--verbose`
  session. First, `cadence_secs` quoted its default twice and
  hardcoded the value inside a string literal -
  `60.0s (default (unset — 60.0s); …)`: if
  `CRYSTAL_DRAGON_POLLING_SECS` ever changed, `--verbose` would keep
  claiming 60.0s (the same class as the V80 ambient-snapback audit).
  Second, the perf report showed two unlabeled frame-time averages
  that read as a contradiction: `Timing.rolling_avg_frame_time` is
  the mean WORK time of the last 60 frames (the tail window behind
  instant_fps) while `Latency.avg_frame_time` is the mean WORK time
  of the whole session - 0.144ms vs 0.069ms with no hint why.
- The fix: both cadence sites (startup `verbose.rs`, exit
  `final_state.rs`) use the sibling `ambient_snapback_secs`
  provenance label `default (unset in config)` - no value in the
  string, nothing to go stale, the effective value prints once up
  front. All three frame-time rows now name their window, and the
  `idle_throttle_share` row's hardcoded "after 30s" interpolates
  `IDLE_THRESHOLD_SECS` so it tracks the constant.
- Guardrail: the 11 `msg_fill_style` verbose labels quote pacing
  values as `&'static str` and cannot interpolate - all 11 verified
  against their engine constants, and a new lock test
  (`verbose_label_values_track_engine_constants`) pins every label
  fragment to its constant so a future constant change without a
  label update fails CI instead of lying in `--verbose`. The entry
  itself landed late (this backfill): the lane's own ledger
  discipline applies to the lane's author too.

### audit: night-cafe-mclaren-1 - the version bump goes adaptive: every [package] manifest rides the root version, zero stale on the line

- The gap: the ride-along lane was a hardcoded single-crate list -
  pgo-runner only. `cosmostrix-fuzz` sat at 0.0.0 beside a
  v100.1.3-dragon.1 binary (exactly the provenance hole the
  night-improve-9 lane was built to close), and any crate the owner
  added tomorrow would have drifted forever until a script edit
  taught the lane its path. The lane now discovers every
  `[package]` manifest under the repo root at run time
  (`scripts/lib/ridealong.sh`, the awk state machine parses the
  `[package]` table so a `[[bin]]` name or a dependency version
  never leaks into the crate identity): nested crates, test crates,
  future crates - wherever they live, the next bump adopts them and
  `version-sync` guards them with no script edit.
- The law got stricter, not looser: the pgo-runner birth-version
  courtesy (report 0.1.0 instead of failing) is retired. A
  ride-along crate at any version other than the root's fails
  `--check`, and the next `version-to.sh` run adopts it. The
  adoption landed in this same commit, so CI never sees a red tree:
  `cosmostrix-fuzz` rides 100.1.3-dragon.1 from here on.
- Bonus hunt (found while rewiring): `verify_version` incremented
  its error tally with `((errors++))`, and under `set -e` a
  post-increment from 0 returns nonzero status - the FIRST failed
  check killed the script instead of listing every desync (proven
  with `bash -ec 'e=0; ((e++))'` -> exit 1 before the echo). All
  nine call sites now use the safe `errors=$((errors + 1))` form,
  so a desync report lists the complete failure set.
- The entry script shrank (963 -> 871 lines, well under the 1000
  LOC cap) because the lane is a sourced module now, the same
  de-monolith shape as `scripts/lib/changelog-ledger.sh`.
- Proof, not vibes: a disposable git copy with two invented future
  crates (nested `tools/testlab` with its own lock, `lab/nolock`
  without one) bumped to 100.2.0-mclaren.1 - both adopted, the
  lock-less crate warned honestly and wrote nothing, the ledger
  downgrade gate still refuses a step-down, the post-bump check is
  green, and a hand-drifted crate fails the check with the adopt
  hint. Sim deleted after the run; the real tree carries only the
  fuzz adoption. The MSRV lane (`rust-version-to.sh`, the
  `rust-version` pair) is a different sync with its own gate and
  was deliberately not generalized here - fuzz carries no
  `rust-version` key today, and the owner decides when that lane
  follows.

### audit: night-cafe-2 + night-arc-2 - pins parity/determinism proof, the config verify hint is NOT stale, and the throttle audit verdict

- NIGHT-cafe-2 (actions-pin UX parity + determinism, zylaxion as the
  mature reference): the two-seat split here (check-actions-pins.sh
  gate reads; actions-version-sweep.sh heals) is the documented
  one-implementation design - the verdict grammar is the same lineage
  ("sweep verdict: N healed, N kept, N skipped (mode: M)"), the heal
  rules match (moving-major policy, SHA/local/docker/branch refs
  skipped-for-cause, guard_diff confines heals to .github/workflows/),
  and the mode names are MORE honest than the reference's own output
  (the zylaxion session printed "(mode: warn)" while its --apply run
  rewrote 4 pins; here apply mode prints "(mode: apply)" and warn mode
  never rewrites). Determinism PROVEN with authenticated twin runs:
  byte-identical output ("CI actions pins current - 137 kept, 27
  skipped-for-cause (checked just now)"), zero rewrites, zero tree
  churn - idempotent by construction (a current verdict changes
  nothing; the 6h cache makes repeats free). The anonymous-quota skip
  path is deterministic too (the twin-run diff caught the quota skip
  before the authenticated pass).
- NIGHT-arc-2a (the generated config hint
  `# verify full file: sha512sum <path> or --testconf`): verified NOT
  stale - it names the deliberate two-hash design from NIGHT-cafe-1:
  the --dump-config header template-fingerprint is blake3 (64-hex,
  the owner's zejtron "use blake3 for speed" mandate), while the
  full-file verification is sha512 BY DESIGN so the hint's `sha512sum
  <path>` interops with the standard tool and --testconf prints the
  identical digest. Proven live: `--testconf` file-sha512 ==
  `sha512sum` of the same config, byte-exact. No code change - the
  comment is accurate.
- NIGHT-arc-2b (the "micro lag saat throttle" audit): the power-dragon
  idle path is a deterministic PERIOD step, not a hidden stall -
  IDLE_FPS_FACTOR = 0.5 multiplies the frame period once at the phase
  transition (worst-case one added frame period, <= 6.9 ms at 144 fps,
  imperceptible), the adaptive resync redraw is bounded and periodic
  (adaptive_resync_interval), and the engine never backs up: pressure
  0.000, overshoot 0, budget headroom ~6.8 ms through the transition.
  The felt cadence change at idle engage is the documented power trade
  (arc-1's idle_throttle_share telemetry names the mix explicitly;
  the owner's session showed phase_transitions: 2 with a healthy
  score). No engine change: the sim is determinism-pinned (blake3
  frame digests + engine oracle), and a motion-ramping rewrite would
  churn the proof moat to chase an imperceptible single-frame step.

### fix: night-cafe-5 micro - the sig exit codes are fully documented (0 AUTHENTIC, 1 UNSIGNED, 2 tamper)

- The dragon.1 session audit surfaced the gap (`sig exit=1` on an
  unsigned-commit build with no documented meaning): the -h reference
  only said "Exit code 2 on tamper". The sig entry now states all
  three codes - 0 = AUTHENTIC (6/6), 1 = UNSIGNED (the honest 5/6
  verdict on a build whose commit carries no GPG signature), 2 =
  tamper - so scripts can gate on every outcome the tool emits.

### fix: night-cafe-5 follow-up - the version-sync tests learn the pre-release AUR law

- The cafe-5 script patch shipped, but CI caught the second half of the
  contract: test/docs_tests/metadata.rs asserted
  PKGBUILD/.SRCINFO pkgver == the Cargo version unconditionally, so the
  healed stable-base state (Cargo = 100.1.3-dragon.1, AUR = 100.1.2)
  failed the musl nextest shards. The two tests now branch on the
  pre-release shape (CURRENT_VERSION contains '-'): they assert the AUR
  pkgver stays a hyphen-free pacman version instead of equality, and
  keep the exact-match assertion for stable releases. docs_tests 21/21
  locally; clippy -D warnings clean.

### fix: night-cafe-5 micro - the sig exit codes are fully documented (0 AUTHENTIC, 1 UNSIGNED, 2 tamper)

- The dragon.1 session audit surfaced the gap (`sig exit=1` on an
  unsigned-commit build with no documented meaning): the -h reference
  only said "Exit code 2 on tamper". The sig entry now states all
  three codes - 0 = AUTHENTIC (6/6), 1 = UNSIGNED (the honest 5/6
  verdict on a build whose commit carries no GPG signature), 2 =
  tamper - so scripts can gate on every outcome the tool emits.

### fix: night-cafe-5 - pre-release bumps keep the AUR metadata at the last stable pkgver

- The audit of the owner's v100.1.3-dragon.1 bump session caught the
  ant: the pre-release branch of scripts/dev/version-to.sh ran
  update_pkgbuild unconditionally, writing pacman-ILLEGAL metadata —
  pkgver=100.1.3-dragon.1 into aur/cosmostrix-bin/PKGBUILD and its
  .SRCINFO. Pacman forbids hyphens in pkgver (the hyphen is the
  pkgver-pkgrel separator), so makepkg rejects the file and any manual
  AUR publish of that state would break the package metadata. The
  aur.yml lane was never at risk (its own guard rejects any hyphenated
  tag before sync — AUR only accepts stable packages), but the repo
  carried the invalid state between bumps.
- The law now matches the lane: a pre-release bump leaves the AUR
  files untouched (they keep the last stable pkgver, exactly what is
  live on the AUR), and verify_version's pre-release mode asserts the
  AUR pkgver stays a hyphen-free pacman version plus the .SRCINFO
  regen-sync, instead of expecting equality with the pre-release. The
  next STABLE bump writes the registry version again — no drift path.
- The v100.1.3-dragon.1 state healed: PKGBUILD/.SRCINFO restored to
  the stable 100.1.2 metadata (dual-license disclosure intact).
- Proven by two live runs: the idempotent check on v100.1.3-dragon.1
  now reports "PKGBUILD: pkgver=100.1.2 (stable base, untouched —
  pre-release 100.1.3-dragon.1 never syncs to AUR)" and passes; a real
  v100.1.3-dragon.2 bump moved Cargo/README/pgo-runner to dragon.2
  while the AUR files stayed at 100.1.2, with "All verification checks
  passed" — then the test mutation was wiped.

### fix: night-cafe-4 - the AUR package metadata carries the dual-license disclosure (zero license ants left)

- The last shipped surface declaring AGPL-only licensing was the AUR
  package metadata: `aur/cosmostrix-bin/PKGBUILD` `license=('AGPL3')`
  and its generated `.SRCINFO` `license = AGPL3`. Every `pacman -Si
  cosmostrix-bin` and the AUR web page rendered a bare AGPL license
  with no commercial rung. Both now carry the estate's canonical clean
  expression — `license=('AGPL-3.0-only OR Commercial')` — the same
  string `LICENSE_LINE` renders on `-V` since night-ux-orion-2.
- The `.SRCINFO` stays regenerations-proof: `scripts/dev/
  version-to.sh` (generate_srcinfo_from_pkgbuild) and the aur.yml
  lane both derive the license field VERBATIM from the PKGBUILD's
  array (proven live: sourcing the patched PKGBUILD renders
  `license = AGPL-3.0-only OR Commercial`), so future version bumps
  keep the disclosure — no drift path.
- One stale policy comment healed: scripts/gates/check-headers.sh
  said "project is AGPL-3.0-only licensed" (pre-Masterclass
  phrasing); it now states the dual-license policy.
- Sweep proof (the ant-hunt, repo-wide, excluding target/): every
  remaining bare "AGPL-3.0-only" mention is a legitimate description
  of the AGPL license itself (TRADEMARK.md's source-license
  statement, NOTICE's explicit dual-licensed sentence, LICENSING_FAQ,
  deny.toml's allowlist, historical CHANGELOG entries). The CLI
  surfaces were already correct at HEAD: `-V` prints
  `License: AGPL-3.0-only OR Commercial`, `sig` carries the identity
  block, `--doctor` has no license line, `--help` carries none by
  design. Gates: check-headers 928 files dual, check-version-
  anti-patterns 322 files, docs_tests 21/21, PKGBUILD bash -n,
  cargo build clean under the night-cafe-3 deny - all pass.

### build: night-cafe-3 - the strict-build law is total: warning = failed on every build shape

- Owner law: ANY build whose output carries a warning is a failed build,
  no exceptions. Three seats were already live (ci.yml global
  RUSTFLAGS: "-D warnings" with the re-add discipline on step overrides,
  ci-strict-build.sh wrapping the ci/maintenance/release lanes, and the
  supermassive matrix rustflags). The audit found the gaps and closed
  them all:
  - soak.yml built the release binary bare — a warning-passing build
    sailed through the 24h determinism anchor's precondition. The lane
    now wraps ci-strict-build.sh and carries RUSTFLAGS: "-D warnings".
  - miri.yml compiled through cargo with no deny — the env now carries
    RUSTFLAGS: "-D warnings" (miri shares rustc's frontend; main is
    warning-free, so the lane stays green unless a regression lands).
  - .cargo/config.toml now carries a global [build]
    rustflags = ["-D", "warnings"] block, so plain local cargo
    build/test/clippy/run deny warnings on every machine. The nine
    pro-* aliases each append "-D","warnings" inside their own
    build.rustflags arrays — an alias --config build.rustflags REPLACES
    the global block (cargo precedence), so each release shape must
    carry the deny itself; pro-android (shell alias) and the
    baseline-musl alias define no array and inherit the global block.
    CI behavior is unchanged: the RUSTFLAGS env overrides config files
    entirely and already carries -D warnings.
  - kani.yml is deliberately left without RUSTFLAGS: kani compiles
    through its own verification pipeline and forcing cargo's flag set
    into it is unverified — forcing it blind would risk a false-red
    proof lane, which the honesty contract ranks worse than a scoped
    exception. Documented here rather than hidden.
- Proof: cargo build on main runs clean UNDER the new deny (Finished,
  zero warnings emitted with -D warnings active) — the law passes on
  today's tree; every future warning is a hard failure everywhere.

### fix: night-echo-1 - the Backpressure verdict states the measured pressure instead of a hardcoded 0.000

- The owner flagged it twice across two sessions: the report's Backpressure
  section printed `! pressure_avg/pressure_peak 0.000 = healthy (renderer
  kept up).` directly under `pressure_avg: 0.437` / `pressure_peak: 0.600`
  (then 0.323/0.375) — the advice string hardcoded `0.000`, so the section
  contradicted its own numbers and read like the renderer claiming a
  healthy verdict it had no right to claim. Exactly the misleading-output
  class the honesty contract forbids.
- The verdict is now built from the measured values at the same 3-decimal
  precision the fields display (so the verdict can never disagree with
  them): zero pressure keeps the `0.000 = healthy (renderer kept up)`
  wording, non-zero pressure prints
  `pressure_avg 0.437/pressure_peak 0.600 > 0 = the frame PERIOD exceeded
  target (sleep + poll overshoot, not renderer work — budget_utilization
  N% is the WORK share). For real FPS see TIMING.avg_fps / TIMING.instant_fps.`
  One shared builder (format_backpressure_section) serves the bench and
  the interactive --perf-stats report, so both surfaces get the fix.
- Two unit tests pin both branches end-to-end through the rendered lines
  (render_lines widened to pub(crate) for cross-module test assertions;
  print()/emit() stay the runtime entry points): zero pressure keeps the
  healthy wording, 0.437/0.600 states the measured values and never
  claims 0.000.
- Also verified while reproducing the owner's report: the `Memory (alloc
  ledger)` section and `frames_flushed` ARE unconditional — the owner's
  terminal copy stopped mid-Encoding, which reads as "section missing".
  Full-report capture order documented in the audit manual (Memory is
  LAST, after Encoding and Tier2 xterm.js); `tail -40 report.txt` after
  a `2>` redirect shows everything.

### feat: night-arc-1 - the perf report explains an avg_fps below target: idle_throttle_share

- The owner reported felt "micro lag" and asked for a depth
  architecture audit (smoothness, crystal dragon intelligence, honest
  math). The audit verdict, fully measured: the renderer is not the
  bottleneck — a paced 144fps release bench reads avg work 0.021ms,
  p99 0.027ms, p99.9 0.033ms, max 0.058ms, jitter low (0.3% of the
  6.944ms frame budget); the crystal-dragon drift tick adds one 0.33ms
  sim spike per 3s tick (4.8% of one frame, below perception, crystal
  on vs off otherwise identical); the always-on climate drift is O(1)
  scalar accumulation applied shader-side (the post-hoc
  decode-encode pass was already deleted), so no full-grid
  invalidates. What the owner actually felt is the power_dragon idle
  reduction: after 30s without input the cadence halves (144→72).
  The math locks against the owner's own 22-minute report —
  frame_period_avg 12.873ms sits between the active 6.944ms and the
  idle 13.889ms; the implied 85.4% idle share predicts avg_fps 77.68
  and the report measured exactly 77.68.
- The report never said any of this: `target_fps` showed the BASE
  144.000, `avg_fps` showed 77.680, and nothing connected them — the
  reader was left blaming the renderer or the scheduler. The power
  manager now counts its own idle-paced frames
  (`idle_throttled_frames`, incremented in `begin_frame` when
  `is_idle` returns true) and the exit PERFORMANCE REPORT's Timing
  section prints `idle_throttle_share: N% of frames ran idle-paced
  (power_dragon idle reduction after 30s without input) — avg_fps is
  an active/idle cadence mix, not a renderer shortfall`. Verified
  live: a 38s PTY session crossing the 30s threshold reads
  `11.9% of frames ran idle-paced`. No loop-file change: the counter
  rides the PowerManager the stats builder already receives. If the
  slowdown is never wanted, `power_dragon = false` removes it — the
  report now makes that an informed choice instead of a mystery.

### fix: night-firefly-1 - the runtime surfaces show a custom scene's original-case name, not the lowercase key

- The same bug class NIGHT-dragon-fly-2 closed for charsets was still
  open for scenes: a config `scene = "Tron_legacy"` resolving a
  `[scene-custom.Tron_legacy]` block listed correctly in --list-scenes
  (the NIGHT-cafe-1 original-case fix reached the listings) but the
  startup verbose line printed `scene: tron_legacy` and the HUD
  monitor showed `scn: tron_legacy` — config_apply stores the
  NORMALIZED value (the matching contract) and that string flowed into
  every display state. The owner hit it on the HUD after the listing
  rendered `Tron_legacy`: the two surfaces disagreed about one name.
- The original-case header record now rides the memoized config load
  to the runtime: a display-only swap in main.rs (right after config
  apply, before the verbose block and CloudConfig build) replaces
  args.scene with the block's original spelling via the new
  scene_custom helper, so the verbose `scene:` line, the HUD `scn:`
  line (via CloudConfig.scene_name), the session report and the
  benchmark scene field all show what the config spells. The swap is
  display-only: every scene matching downstream normalizes internally
  (the custom-scene tracker rides scene_custom_name, the live-reload
  applier re-reads the raw value, the collision pre-check ran before
  the swap), builtin scenes and no-config runs pass through unchanged,
  and the s/S cycle behavior is identical (a custom name was never in
  the builtin cycle list).
- One consumer needed hardening for the swapped spelling:
  sync_base_cfg_with_runtime_scene compared scene_name exactly, so a
  startup display name differing only in case from a runtime switch's
  normalized key would have triggered a spurious sync on the first
  unrelated config edit — the compare is now case-insensitive
  (eq_ignore_ascii_case).
- Verified live on the dev binary with a `scene = "Tron_legacy"` +
  `[scene-custom.Tron_legacy]` config: --list-scenes shows
  `Tron_legacy`, the verbose line reads `scene: Tron_legacy`, and a
  real-PTY session (100x36, HUD toggled with `i`) renders
  `scn: Tron_legacy`; `chr: retro` stays verbatim. A unit test pins
  the helper (lowercase key resolves the block's original spelling;
  builtin/empty lookups return None so callers keep their normalized
  name). Same-10s-benchmark sanity: the swap is startup-only.

### feat: night-nightjar-1 - the perf report carries the zero-heap proof (Memory alloc-ledger section)

- The zero-heap frame was a CI-only contract: the README claims
  "0.0 allocs/frame (measured)" and the cosmic_dragon_incubator ledger
  enforces it (INV-18 lean window, INV-25 production-draw window, the
  counting `TraceAlloc` global allocator), but the exit PERFORMANCE
  REPORT showed Timing/Frames/Motion/Latency/Backpressure/Encoding —
  nothing about allocations — so a user quitting a verbose session saw
  no runtime mirror of the claim. The infra was already there and
  always on: `TraceAlloc` is the production global allocator with
  const-init TLS counters (no opt-in, no overhead beyond a slot
  update). The window now opens at frame 120 (startup noise excluded:
  config parse, intro, HUD build; the baseline snaps on the loop
  thread and the exit tail deltas it — same thread, the TLS
  attribution contract) and the report prints a `Memory (alloc
  ledger)` section: window bounds, alloc/dealloc/realloc calls with
  per-frame rates, heap retained bytes, /proc VmData heap virtual
  size, and a verdict. The window honestly includes exit teardown and
  runtime events (mouse/resize/scene/keys) — the verdict says so and
  points at the ledger for the per-frame contract; on long sessions
  the per-frame rate converges toward 0.000. Verified under a
  pseudo-TTY: a 6s verbose session shows `alloc_calls 158 (0.656/frame)`
  (teardown-dominated at 241 window frames), `heap_retained 0 B`
  (everything the window allocated was freed) and `heap_virtual
  11.59 MiB`; sessions shorter than 120 frames report `window too
  short` instead of a diluted number. SessionStats gains the baseline
  field (event_loop_stats builder passthrough), `update_perf_stats`
  gains the one-branch capture, help `--perf-stats` text discloses the
  new section, and the loop file stays exactly at its 800-line cap
  (comment compaction pays for the passthrough line).

### fix: night-dragon-fly-2 - the runtime surfaces show a custom charset's original-case name, not the lowercase key

- A block spelled `[charset-custom.Quantum]` listed correctly as
  `Quantum` in `--list-charsets` (the NIGHT-cafe-1 original-case fix
  reached the listing surfaces only) but the runtime HUD monitor
  showed `chr: quantum`: the startup path normalizes the preset name
  to the lowercase lookup key and carried that same string into every
  display state. The original-case header record now rides the
  memoized config load to the runtime: after the glyph pool loads,
  `original_case_custom_charset_name()` swaps the display name to the
  block's original spelling, so the HUD `chr:` line, the startup
  verbose line (`charset: Quantum (custom, 44 chars)`), the session
  report and the benchmark `charset` field all show what the config
  spells. The swap is display-only: glyph matching already happened,
  every later lookup normalizes internally (the custom loader, the
  live-reload applier), the parser-level key inventory stays lowercase
  by contract, builtin names pass through unchanged, and the runtime
  `s`/`S` cycle behavior is identical (a custom name was never in the
  builtin cycle list). Verified live on the dev binary with a
  `[charset-custom.Quantum]` 44-char block: `--list-charsets`,
  the verbose startup line and the glyph pool all agree on `Quantum`.

### fix: night-dragon-fly-1 - the config-path whitelist mirrors the read side's XDG resolution

- The read side (`default_config_file_path()`) prefers
  `$XDG_CONFIG_HOME/cosmostrix/config.toml` over `$HOME/.config/...`
  on every non-Termux platform, but the write-side whitelist
  (`safepath::is_safe_path`) only carried the `$HOME` prefix. An XDG
  user's `--config-path` output was refused by `--config <that-path>`
  and `--dump-config <that-path>` with "outside allowed directories":
  the binary suggested a path it then rejected. The whitelist now adds
  the `$XDG_CONFIG_HOME/cosmostrix/` prefix on non-Termux platforms, so
  the read and write sides resolve the same tree. Termux keeps the
  HOME-only whitelist — the Termux fix deliberately ignores XDG there
  (it may point at `$PREFIX/etc`, a system location users do not edit),
  and the write side mirrors that ignorance. Verified live on the dev
  binary: the exact repro that used to exit 2 with "outside allowed
  directories" now writes the config, and the overwrite refusal is the
  data-loss guard, not the whitelist. New safepath tests cover the
  allowed XDG prefix, the rejection of XDG paths outside `cosmostrix/`,
  and the Termux XDG ignorance (with `$PREFIX/etc/cosmostrix/` still
  allowed alongside).

### fix: night-cafe-1 - the template fingerprint drops the legacy sha512 fallback (one hash family, one path)

- The blake3 switch landed with a backward-compatible digest-width
  selector: a 128-char sha512 header fingerprint still verified through
  a second comparison path (`drift: none ... sha512 (legacy)`). The
  owner's no-fallback contract closes that door:
  `extract_template_fingerprint` now takes exactly 64 lowercase hex
  chars and nothing else — the 128-char width, the uppercase-hex
  loophole, and the legacy v50 label (`# sha512 (template):`) all
  read as "not found". `--testconf` loses the width branch and always
  compares blake3; the "not found" branch gained a regeneration hint
  (`cosmostrix --dump-config <path> --force`) instead of silently
  re-verifying a legacy header with a retired algorithm. The full-file
  hash (`testconf: file-sha512`, matching `sha512sum` on disk) is a
  separate scope and unchanged — coreutils-verifiable on any machine,
  no `b3sum` install required. Tests flipped from accept-contract to
  reject-contract (legacy width, legacy label, uppercase digest each
  assert `None`), and the header-coverage test comment no longer
  describes the legacy compare path.

### fix: night-hit-2 - the sig ladder names an unsigned commit UNSIGNED (a missing provenance link, not a modification)

- A pristine local build with no GPG used to read
  `SIGNATURE: TAMPERED (5/6 depths verified)` — a lie about the
  artifact: nothing was modified, the provenance chain just stops at
  an unbound commit. The verdict ladder splits the class out (the
  zelynic night-dragon-fly-4 port): `SIGNATURE: UNSIGNED (5/6 depths
  verified)` fires only when the commit-signature depth is the ONE
  failure and its stamp state is `unsigned`, and the report carries
  its own note ("a missing provenance link, not a modification —
  every integrity depth above verifies"). TAMPERED stays the
  tampering-class verdict: any integrity-depth failure (D0-D4), a
  foreign key, a failed cryptographic check, and the fail-closed
  unknown states (no-vcs, unavailable, unstamped) all keep
  `SIGNATURE: TAMPERED`.
- Exit contract: 0 AUTHENTIC, 1 UNSIGNED, 2 TAMPERED — the
  any-failed-depth contract still names the exit (a script gates on
  the code without parsing the text), and a script can now tell a
  missing link from a tampering-class hole. The classifier is a pure
  function (`verdict_class`) unit-tested across the full matrix, so
  the contract does not depend on the build's own stamp; the
  `commit_signature_state` helper (ported from zelynic) splits the
  stamp's state word off the evidence.
- `-V` names its own coverage on the Depth-matrix line: the appended
  hint `(runtime depths; d4/d5 ride cosmostrix sig)` marks the
  runtime-verifiable depths (d0-d3) versus the two `sig`-exclusive
  rows (d4 engine-oracle, d5 commit-signature). The hint appends
  after the layers suffix, so the line's leading shape stays
  byte-stable for the fingerprint-token parsers.
- Sync duty honored in the same commit: the supermassive sig_parity
  gate accepts the new verdict shape (exit 1 + UNSIGNED 5/6 with the
  D5 FAIL row, alongside the 6/6 AUTHENTIC and the fail-closed 5/6
  TAMPERED shapes), `scripts/release/prove-d5-lane.py` relabels the
  unsigned-HEAD expectation, and docs/INNOVATIONS.md documents the
  three-verdict exit contract.
- Verified on a real debug build of this tree (unsigned HEAD):
  `cosmostrix sig` prints `SIGNATURE: UNSIGNED (5/6 depths verified)`
  with D0-D4 all pass, exits 1, and carries the missing-link note;
  `-V` shows `status=verified` with the appended hint.

### fix: night-cafe-1 - custom block names display in their original case and the template fingerprint moves to blake3

- `--list-charsets` rendered every custom charset name lowercased
  (`[charset-custom.T1]` listed as "t1"): the config parser lowercases
  section names for case-insensitive key lookup, which also destroyed
  the user's block-name spelling before any display surface saw it.
  The parser now records each custom-block header paired with the
  spelling as written (`ParsedConfig::original_custom_block_headers`),
  and the three listing surfaces display the original case:
  `--list-charsets` ("T1"), `--list-scenes` ("Nebula"),
  `--list-colors` ("Dusk"). Matching stays case-insensitive end to end
  (`-C t1` still loads `[charset-custom.T1]`; the lookup key, the
  duplicate-header detector and the completeness validator all keep
  their lowercase contract). Verified against the owner's own repro:
  the 44-char `T1` pool lists as `T1   44 chars`, and the legacy
  sha512 fingerprint quoted in the task (`1464e07e...349ea`) recomputes
  bit-for-bit from the current template body.
- The `--dump-config` header's `template-fingerprint` moves from
  SHA-512 (128 hex chars) to blake3 (64 hex chars), per the owner's
  "use blake3 for speed" contract — the digest that `--testconf`
  compares is now `configfile::blake3_hex`, the same hash family the
  depth anchor, the binary self-hash and the replay oracle already
  use. Backward compatible by digest width: configs written before
  this change carry a 128-char sha512 fingerprint and `--testconf`
  compares it against the legacy sha512 digest of the current template
  (`drift: none ... sha512 (legacy)`), so no false drift is reported.
  The full-file hash (`testconf: file-sha512`, matching `sha512sum`
  exactly) is a separate scope and unchanged. Cross-checked against an
  independent Python blake3 implementation (empty string and `abc`
  reference vectors plus the full 8893-byte template body) — the Rust
  digest matches byte-for-byte, so the test vectors cannot pass
  circularly.

### fix: night-seal-gate-1 - the installer's official-build gate matches the materialized -V signature surface again

- `scripts/package/install-on-my-machine.sh` refused every locally
  built binary at the signature gate: its grep expected the
  year-bearing manifest text (`Official Build by rezky_nightky
  (oxyzenQ) 2026`), while `manifest_display()` strips the identity
  year from the `-V` Signature line by contract (the year never
  renders beside the identity on any user-facing surface), so no
  healthy binary could ever pass the gate. Verified on a real
  `pro-linux-amd64-v4-musl` build of this tree: the year-bearing grep
  can never match, while the year-free identity grep, the
  `status=verified` Depth-matrix line, and the five-depth `sig`
  AUTHENTIC verdict all pass. The grep is now year-free and the
  installer comment documents the display contract plus where the
  year-bearing oracle actually lives (the masked words and
  `scripts/release/generate-provenance-words.py`).

### fix: night-depth-cleanup-2 - the supply-chain doc catches up to the verdict it documents

- Full-walk finding A (DOC_AUDIT rule 4, same-pass sync — the audit
  inherited the split): docs/SUPPLY_CHAIN.md still told the
  pre-AXP1-ZnQ (Architect's eXecution Protocol 1) lane story — "weekly cron runs cargo update + cargo
  audit + cargo deny", "resolves them by cargo update, re-auditing,
  pushing updated lockfile", a no-op early-exit step that no longer
  exists, and an advisory-response table where High advisories
  "resolve automatically" — while the source (maintenance.yml) moved
  to the pre-pass / verdict / diff-gate / changed-gated-deny sequence
  with scenario A (cleared) and scenario B (survives = CALL OWNER,
  nothing ships). All five blocks now tell the verdict-era truth,
  including the fact that a `deny.toml` ignore entry cannot silence
  the verdict (the verdict reads the scanner report, not the deny
  policy).
- Finding A2 (rule 1, tell once): SECURITY.md restated the verdict
  mechanism that the SUPPLY_CHAIN.md home owns — trimmed to the
  registry-style pointer so the fact keeps exactly one telling.
- Finding B (rule 1, volatile fact drift): the hardening section
  cited `actions/checkout@v6` as the floating-tag example while the
  workflows actually ride `@v7` — corrected to the real tag.
- Everything else the walk measured came back already at the bar and
  is left untouched: the mechanical seat (scripts/gates/docs-audit.py)
  reports zero broken references, zero stale paths, zero stale counts
  and zero duplicate candidates across the 66-file living corpus;
  every in-scope doc has its registry row (root README or
  docs/README.md); the lock census pin (121 names / 124 entries), the
  12-runtime-deps claim (9 cross-platform, signal-hook/libc on unix,
  ctrlc on windows), the MSRV pair, the cron time and the checkout
  tag were each verified against source before being left alone.
  Frozen records untouched per the audit's exemption set.

### fix: night-fly-1 - the GPG expiry check trusts keyring presence, not recv exit codes

- CI incident (Dependency Maintenance run #46, 2026-11-21): the GPG
  Signing Key Expiry Check job died in six seconds with "error reading
  key: No public key" (exit 2).
- Root cause proven by a live keyserver probe, not assumed:
  keys.openpgp.org serves the master key but strips its user IDs (none
  of the key's identities are verified there), and gpg skips a
  UID-less key on import ("new key but contains no user ID - skipped")
  while still exiting 0. The old `||` chain read that exit 0 as
  success, so the keyserver.ubuntu.com fallback never ran, and
  `--list-keys` found an empty keyring.
- No key rotation: the ubuntu keyserver imports the full key today —
  master `F5324E0967F104D58CE025F347A50AEF4B65AAC2`, artifact subkey
  `3C9EB25BF0407781` (expires 2028-08-23), tag subkey
  `2B52187D2AB618A7591D45C9C7F8B07418899C4E` (2031-08-23), and the
  pre-rotation `56B96F3109F4B924` (2028-08-14) — every date exactly
  matching docs/VERIFY_RELEASE.md, with the purged night-remake-1
  identities riding as revoked (uid:r) records as documented.
- The fetch loop now verifies keyring presence after every server
  attempt and only proceeds when the key actually landed: ubuntu first
  (the documented source of truth), keys.openpgp.org second (in case
  its identities are verified there later). Server output stays
  visible for diagnosability. The non-fatal warn-and-exit-0 contract
  when no server answers is unchanged.
- docs/VERIFY_RELEASE.md: the keys.openpgp.org "mirror" import
  instruction is removed — it imports nothing today (the same
  UID-less skip), so it was a dead instruction; the ubuntu import is
  the only one.

Verified: the exact run block extracted from the edited workflow was
executed in a scratch keyring — it imports the key from ubuntu on the
first attempt and the expiry parse reports all three subkeys OK (641 /
1735 / 631 days remaining); a scratch-keyring probe reproduces both
server behaviors (openpgp.org: skipped, exit 0; ubuntu: imported,
exit 0 with the key present); yamllint clean on the workflow.

### ci: night-fly-1 - the test lanes ride the commit: the weekly cron left every push-triggered workflow

- The owner's CI law (night-fly-1): no lane runs past 15 minutes and
  no test lane carries a schedule — every test fires on the commit to
  main. Six push-triggered test lanes still carried the estate-wide
  Sunday cron (night-consistent-1) as a redundant duplicate burn:
  fuzz.yml, kani.yml, loom.yml, miri.yml, codeql.yml, and
  gitbot-audit.yml. All six already rode every push, so the weekly
  run only re-proved a verdict the commit run had already delivered.
  The cron blocks are removed; each trigger block documents the
  push-triggered law where the cron used to be.
- fuzz.yml also lost the dead branch the schedule carried: the
  `event_name == "schedule"` budget table (900s deep session vs 60s
  push net) collapses to a flat 60s budget, and the header comment
  describes the corpus growth across push sessions instead of the
  weekly deep session.
- soak.yml keeps its Sunday slot, now explicitly documented as
  maintenance-class: the determinism anchor needs ONE long-lived
  process, so micro-splitting it into sub-15-minute per-push shards
  would falsify the test it exists to run. maintenance.yml keeps its
  slot unchanged (pure maintenance). Every job-level
  `timeout-minutes` cap was re-audited and stays as documented:
  ci.yml legs <= 10 minutes, model-checking micro jobs <= 15, publish
  pipelines carry their own deliberate larger caps, the soak window
  IS the test.
- Docs synced to the new trigger map: docs/workflow/ABOUT_CI.md
  (six trigger-table rows + the scheduled-lanes paragraph — "all
  eight scheduled lanes" is now the two maintenance-class lanes),
  docs/SECURITY_AUDIT.md (fuzz budget), docs/MAINTENANCE.md (the
  dormant-mode CI contract), docs/SUPPLY_CHAIN.md (the weekly CVE
  monitoring claim, the compensating-controls audit line, and a
  never-true "daily 00:00 UTC" description of gitbot-audit.yml), and
  the README fuzz-lane row ("900s weekly" dropped).

Verified: yamllint clean on every changed workflow; the YAML
per-job audit re-run reports every job with an explicit
`timeout-minutes`; a residual grep for the removed crons matches
only maintenance.yml and soak.yml; the old trigger-map claims
("900s weekly", "all eight scheduled lanes", the daily 00:00 UTC
audit description) return zero hits in living docs — the surviving
"weekly deep session" mentions describe the removal itself, per the
estate's describe-don't-repeat convention.

### fix: night-fly-1 - the package script SPDX headers stop repeating the handle

- The night-fly-1 zero-residual sweep caught one leftover of the
  night-ux-orion-2 estate-wide SPDX header standard: two package
  scripts (scripts/package/install-on-my-machine.sh and
  scripts/package/uninstall.sh) carried the copyright handle twice —
  a doubled parenthetical suffix after the handle — where every other
  file in the estate carries it exactly once. Both headers now carry
  the single canonical form. Header comment only: no behavior change,
  no permission-bit change (644 stays 644).

Verified: an estate-wide grep for the doubled-handle pattern returns
zero hits across all tracked files.

### feat: night-fly-1 - the signature display identity synced: verification docs expect what gpg actually prints

- The night-remake-1 UID purge reordered the key's identity set on the
  keyservers, so `gpg` now reports the proton UID as the primary —
  the `Good signature from "rezky_nightky (oxyzenQ) <oxyzenQ@proton.me>"`
  line, with the noreply UID on the aka line — but two verification
  surfaces still told readers to expect the pre-purge primary: the
  docs/VERIFY_RELEASE.md "Expected output" line and the
  scripts/release/generate-release-notes.sh "Expected" line that every
  generated release notes page ships. Both now expect the proton
  primary verbatim, with the aka line documented alongside it, matching
  live `gpg` output on a fresh import.
- The artifact-signing subkey entry in docs/VERIFY_RELEASE.md now
  carries the subkey's full fingerprint
  (`3EE4A49C78630A16E176DB2B3C9EB25BF0407781`) next to its key id
  (`3C9EB25BF0407781`) — the full form is exactly what `gpg` prints in
  its "using EDDSA key" line during `gpg --verify`, and without the
  full form in the docs a first-time verifier reads that line as an
  unfamiliar key. The active subkey set was re-verified against
  keyserver.ubuntu.com on 2026-11-21 (both the master fingerprint and
  the subkey full fingerprint resolve to the same primary key; the
  colon dump confirms the two live subkeys, their expiry dates, and
  the pre-rotation artifact subkey exactly as documented).
- Honest finding: the master key did not rotate. The fingerprint that
  triggered this hunt belongs to the documented artifact-signing
  subkey, so every import instruction (README, docs/VERIFY_RELEASE.md,
  the release-notes generator), the maintenance.yml expiry-check key,
  and the PKGBUILD GPG header stay master-fingerprint-anchored
  (`F5324E0967F104D58CE025F347A50AEF4B65AAC2`) and are intentionally
  unchanged.

Verified: keyserver ground truth fetched and parsed (gpg --show-keys
and --with-colons); residual scan across the repo shows zero live
surfaces still expecting the pre-purge primary identity — the
CHANGELOG history keeps its record, the CLA keeps the owner's legal
name, and the engine-code "cosmic dragon" strings are module names,
not contact data. Docs-only change, so the benchmark lane is
intentionally not run.

### feat: night-fly-1 - the maintenance lane tells the two supply chain scenarios apart

- Owner directive 2026-11-21 (the sleeping-owner contract): the Sunday
  dependency lane must not just fail on every advisory like plain
  `cargo audit` does — it must tell a dependency that CAN be fixed
  (patched versions exist; non-blocking, UPDATE ASAP banner, the lane
  and the lock refresh continue) apart from one that CANNOT (no
  patched version anywhere; exit 1, CALL OWNER banner, the run fails
  hard so the scheduled-failure notification reaches the owner, and
  the commit phase never publishes the refresh while the risk stands).
- New `scripts/ci/security-guard.py`: a classifier over the
  `cargo audit --json` report. Tier 1 = advisory carries patched
  versions; Tier 2 = it does not; informational (unmaintained and
  friends) stays listed but never gates. Fail closed throughout: a
  missing tool, a missing lockfile set, a malformed report or any
  non-{0,1} cargo audit exit is an infrastructure failure that exits
  1, because a broken guard must never pass silently. Three advisory
  schema shapes are accepted (the 0.21 advisory-level `patched` list,
  the sibling `versions` object, and the legacy `patched_versions`
  string) so schema drift across cargo audit releases cannot flip a
  tier.
- Audit scope now follows the night-zen-1 law it previously lagged
  behind: the lockfile set comes from the canonical manifest walk
  (`scripts/ci/update-all-workspaces.sh --list`), so the root-only
  `cargo audit` this replaces never audited `fuzz/` and
  `pgo-runner/` in this lane — both now ride the same audit as the
  refresh and the commit phases.
- Both audit steps in maintenance.yml (baseline pre-refresh,
  post-update pre-commit) run the guard with a phase label; the
  post-update phase is the one that gates the bot commit, so a
  refresh that itself introduces an unfixable advisory stops the
  lane before anything lands.
- Ownership split with cargo-deny (deny.toml [advisories]):
  vulnerabilities are warn-level there because the guard owns that
  verdict now; deny keeps `yanked = "deny"` (the arrayref defense),
  bans, licenses and sources, and the ci.yml / release.yml cargo
  audit lanes keep failing on every advisory unchanged. The
  observation-only gitbot-audit.yml keeps its capture-don't-fail
  behavior by design.
- The report surfaces on the GitHub step summary: CALL OWNER
  (`[!CAUTION]`) and UPDATE ASAP (`[!WARNING]`) banners, per-lockfile
  advisory tables (severity, fixed-in requirements, CVE aliases,
  RustSec page links), informational rows, and per-finding
  `::error::` / `::warning::` annotations in the job log.

Verified: the built-in self-test passes 14/14 checks (tier split,
schema-shape tolerance, parser noise tolerance, table escaping,
banner and verdict rendering, fail-closed paths); offline fixture
runs reproduce all three owner scenarios end to end (unfixable exit
1 with CALL OWNER, fixable exit 0 with UPDATE ASAP, malformed report
exit 1 fail-closed); the rendered step summary carries both banners
and the verdict; yamllint clean on the edited workflow.

### feat: night-solid-defense-1 - the supply-chain verdict is AXP1-ZnQ: the estate sentinel comes home

- Owner directive (night-solid-defense-1): the supply chain bot takes
  the estate's sentinel identity - AXP1-ZnQ (Architect's eXecution
  Protocol 1), the same bot the zejtron
  sibling runs (github.com/oxyzenQ/zejtron, the mature reference) -
  and its verdict adopts the mature semantics, not just the name.
- The guard becomes `scripts/ci/supplychain-verdict.py` with the
  mature two-mode contract: `--pre` scans the as-committed lane and
  snapshots the findings; `--post` scans the swept lane, diffs
  against the snapshot, and emits the verdict. Scenario A (fixable)
  now means what the mature bot means: the sweep actually CLEARED
  the finding (the advisory vanished from the swept lane), the job
  stays green and the fix ships in this run, with the loud notice
  that the tree would have carried the advisory for a week without
  the lane. Scenario B (unfixable): the finding SURVIVES the sweep -
  no fixed version at all, or a fix outside the current version
  requirements that `cargo update` cannot take - the job fails hard
  with the CALL OWNER banner and the commit job never runs.
- The hard kind set widens to the estate's mature vocabulary:
  vulnerability, unmaintained, unsound and yanked all gate when they
  survive the sweep; informational notices never gate. The yanked
  kind keys on the exact release (the identity of a yanked version
  is that version), while every other kind keys across version moves
  - an update fixes BY moving the version.
- The verdict now runs unconditionally between the refresh and the
  diff gate: a sweep that produces no diff still owes the owner a
  verdict, so a finding the sweep cannot clear can never hide behind
  a changed-only step condition. The pre-pass gates nothing and
  exits 1 only on an infrastructure failure - a scanner that cannot
  run fails the lane, never passes it.
- The scanner is pinned exactly like the sibling's:
  `cargo-audit@0.22.2` via the install action, so the resolved
  binary never drifts under the lane - red means a new advisory,
  never a new scanner release.
- Every surface signs the sentinel: the step summary title
  ("AXP1-ZnQ supply-chain verdict (night-solid-defense-1)"), the
  FAIL banner ("AXP1-ZnQ SUPPLY-CHAIN VERDICT: FAIL - CALL OWNER"),
  the holds-the-lane block, the pre-pass count line, the
  `::error title=AXP1-ZnQ::` and `::warning title=AXP1-ZnQ::`
  annotations, and the pass line naming the workspace count, the
  cleared count, the hard count and the informational count. The
  raw per-workspace JSON reports land in the run scratch state so a
  red Sunday can be post-mortemed without re-running the scanner.
- deny.toml and SECURITY.md, scripts/README.md: the same contract
  recorded where it is enforced and documented.

Verified: the built-in self-test passes 17/17 (extraction across
both warnings container shapes, the locked-version row, kind
vocabulary, scenario keying including the yanked exact-release key,
the cleared/survived diff, exit mapping, survival messages, TSV
round-trip, parser noise tolerance, summary identity and counts);
ruff check and format clean; yamllint clean on the edited workflow.

### fix: night-solid-defense-1 - the verdict reads the pinned scanner's real report shape

- The owner's anti-gimmick law (verify complete, prove 100 percent
  real) caught this before CI did: the pinned cargo-audit 0.22.2
  binary was run for real against the real advisory database, probed
  with live pins (the documented arrayref 0.3.10 malicious release,
  time 0.1.45 under RUSTSEC-2020-0071, instant 0.1.13 under
  RUSTSEC-2024-0384) - and the probe exposed that the pinned scanner
  emits a flat top-level report (`vulnerabilities`, keyed `warnings`
  groups), not the pre-0.22 `results.list` container the first draft
  parsed. A clean tree masked the gap completely: zero findings
  parse identically under both shapes, so only a real advisory would
  have produced a silent false PASS. The parser now reads both
  shapes, and the self-test replays the probe's exact report shapes
  (19/19 checks).
- The full lifecycle is proven against the real scanner, not
  fixtures alone: the pre-pass stores 3 real findings; the verdict
  fails hard with the CALL OWNER banner and exit 1; a sweep that
  takes the time and arrayref fixes reports them cleared while the
  unmaintained survivor still fails (both scenarios in one verdict);
  a fully cleared lane passes with the cleared count. The step
  summary renders the advisory tables with live RustSec links.

Verified: self-test 19/19; ruff clean; gate-keepers 25 passed,
0 failed, 3 skipped; real-run evidence in /tmp/axp1-probe (probe
report, lifecycle summaries) produced by the official
cargo-audit-x86_64-unknown-linux-musl v0.22.2 release binary.

### fix: night-solid-defense-1 - the deny tier contract key is gone from cargo-deny, so the gate agrees with the verdict by construction

- CI watch on the estate-sentinel commit caught a red lane (Cosmic
  Dragon Guard - CI, run 44935665237): the Dependency policy
  (cargo-deny) job died at config validation with
  "error[deprecated]: this key has been removed" against the
  `vulnerability = "warn"` line the ownership-split commit added -
  current cargo-deny releases deleted the per-class severity level
  keys outright (EmbarkStudios/cargo-deny PR #611), so the key was
  valid last week and is a config error today. The maintenance lane
  itself stayed green because its deny pass is changed-gated and the
  Sunday tree moved no locks; ci.yml runs deny unconditionally and
  caught it, exactly what the watch is for.
- The fix removes the key and the now-impossible ownership split:
  under the mature verdict design the AXP1-ZnQ verdict runs
  upstream of the policy check and fails hard on any finding the
  sweep cannot clear, so deny and the verdict agree by
  construction - no per-class override is needed or possible.
  deny.toml keeps the schema the CI lane accepts (yanked = "deny"
  untouched, the arrayref defense), and both deny.toml and the
  maintenance.yml policy step now record the real contract plus the
  incident.
- Proven with the real tool, not assumed: the official
  cargo-deny 0.22.0 musl release binary validates the fixed config
  with zero errors and, on the same binary, the old config
  reproduces the exact CI error - a differential check that also
  proved config validation passes before the cargo metadata stage
  the sandbox cannot run.

Verified: real-binary A/B (old config: error[deprecated] +
validation failure; fixed config: zero validation errors);
yamllint clean on the touched workflow comment; gate-keepers
25 passed, 0 failed, 3 skipped.

### feat: night-remake-1 - the estate contact purge: every surface answers to the proton address

- The legacy consumer-mail contact address is purged end-to-end and
  replaced with
  `oxyzenQ@proton.me` across every surface that carried it, plain or
  obfuscated: the README contact line, the COMMERCIAL_LICENSE
  licensing blocks (both the body and the contact list), the
  SECURITY reporting address, the CLA contact lines (both), the
  AI_AGENTS_READ_THIS_FILE pointer, and the crate metadata —
  `Cargo.toml` now reads
  `authors = ["rezky_nightky (oxyzenQ) <oxyzenQ@proton.me>"]`.
  The AUR PKGBUILD maintainer header carried the same address in
  its obfuscated no-scrape spelling; it now carries the proton
  address directly. A historical CHANGELOG
  sentence that quoted the obfuscated spelling was rephrased to
  describe the purge instead of repeating the address.
- The GPG verification story stays fingerprint-anchored
  (`F5324E0967F104D58CE025F347A50AEF4B65AAC2`, unchanged) and now
  lists the proton UID — `rezky_nightky (oxyzenQ)
  <oxyzenQ@proton.me>` — as the primary contact UID in
  docs/VERIFY_RELEASE.md, alongside the noreply UID that signatures
  report. The keyserver remains the source of truth for the live
  UID set.
- Scope honesty: the runtime surfaces were already clean — the
  `sig` report's contact line has shown the proton address since
  the masked layers landed, and `-V` carries no email at all (the
  frozen provenance layers never contained one). The frozen claim,
  both fingerprints, and the blake3 anchor are untouched by this
  purge, so `sig` still verifies 5/5 AUTHENTIC. Git author and
  committer emails on this repository were always the noreply
  address; the purge is a content sweep, not a history rewrite (a
  blob-level history purge is an owner-level destructive operation
  and was not performed). A pre-existing permission violation the
  gate caught during the sweep (benchmark/bench-labs/BENCH_LABS.md
  at 600) is fixed to the 644 standard.

Verified: full-residual scan zero hits across plain, obfuscated,
and alternate-domain variants (case-insensitive, hidden files
included); full test suite 3087/3087 green; `cosmostrix -V` and
`sig` byte-proofed on a live build (yearless Signature line,
5/5 AUTHENTIC, contact `oxyzenQ@proton.me`); fmt, clippy-free
build, header gate 919/919, permissions gate 1249/1249, and the
docs/language/emoji/hype/comment-style/name-case gates all clean.
Version untouched (v100.1.0-night.1).

### feat: night-ux-orion-3 - the yearless Signature line: the identity display law reaches -V

- The `-V/--version` Signature line renders the identity without the
  trailing year: `Signature: Cosmic Dragon — Official Build by
  rezky_nightky (oxyzenQ)` — the Masterclass year order (the year
  belongs in FRONT, the Copyright line's `2025-2026` range, never
  behind the handle; the owner's spec line for the estate). The new
  `manifest_display` helper in signature.rs strips the embedded year
  at the single render site, next to `identity_core` (which strips
  the same year for the bare core the `sig` block shows) — one year
  law, two surfaces. The frozen claim itself is untouched: the masked
  layers, both fingerprints, and the blake3 anchor are byte-identical,
  so `sig` still verifies 5/5 AUTHENTIC and the binding law still
  holds. Test oracles updated to pin the yearless line and the
  absence of the trailing year across every `-V` surface.
- Estate scan for the same shape: no other display surface renders
  the year-stamped form (the `sig` identity block is yearless since
  the orion-2 completion; the Depth-matrix line never carried a year;
  the README and INNOVATIONS references describe the frozen embedded
  claim's bytes, not an output, and stay accurate).

Verified: diagnostics suite green (the -V oracles, the binding law,
the sig block), `cosmostrix -V` byte-verified on a live build (the
yearless Signature line, the Masterclass three-line block intact,
`status=verified`), `sig` five-depth AUTHENTIC with the yearless
identity and contact line, fmt/clippy clean. Version untouched
(v100.1.0-night.1), permissions 644/755.

### feat: night-ux-orion-2 - the Masterclass license disclosure: the -V identity block and the estate-wide SPDX header standard

- The `-V/--version` identity block lands the Masterclass format the
  owner specified: `Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)`
  (no colon — the Linux kernel/rustc spelling; the year range rides a
  new `COPYRIGHT_YEAR` constant, bump the back year on new-year
  releases, freeze forever on acquisition), `License: AGPL-3.0-only
  OR Commercial`, and the existing `Source:` line. The Copyright line
  drops the masked email — the name + handle IS the identity.
- The masked authors provenance layer (D1) rotated to the Masterclass
  short form via the generator (`scripts/release/
  generate-provenance-words.py` truth edit + re-run + paste):
  "rezky_nightky (oxyzenQ)", 23 bytes / 3 words, new FNV fingerprint
  (b1a27b10a64c879a) and new blake3 DEPTH_ANCHOR (b3:4c1738aa...).
  The manifest layer (D0) is untouched and the identity-binding law
  still holds (the manifest's identity core is a prefix of the new
  authors string). Test oracles updated to the generator's printed
  cross-check values; the anchor payload framing test pins the new
  64+23 layout.
- Cargo.toml carries the machine-readable dual-license expression:
  `license = "AGPL-3.0-only OR LicenseRef-Commercial"`. The bare word
  "Commercial" is not a valid SPDX term (proven: cargo-deny rejects
  it with "unknown term", which would also break the registry field);
  `LicenseRef-Commercial` is the SPDX-standard machine name for a
  private license and passes cargo-deny licenses + cargo package.
  The human-facing surfaces render the clean "AGPL-3.0-only OR
  Commercial" from the new `LICENSE_LINE` constant (the single
  telling for -V and --docs). The author contact carries the raw
  address per the owner's Masterclass metadata set, superseding the
  earlier obfuscated spelling (the comment law follows the field).
- The `sig` identity block reached the owner's final Masterclass
  shape: the runtime-identity depth row and the identity field render
  the yearless identity core (`rezky_nightky (oxyzenQ)`, via the
  shared `identity_core` helper, now `pub(crate)` — the one telling of
  the marker+year shape; the year stays in the frozen embedded claim,
  never in the handle the report shows), and the identity block gained
  the owner's `contact` field (`contact     oxyzenQ@proton.me`) from
  the new `CONTACT` constant — the same public contact the estate's
  proton contact layer carries. The D1 binding law is untouched (the
  coherence check still strips the manifest year through the shared
  helper).
- The header gate hardened against malformed expressions: the
  substring law alone let a doubled tail through
  (`AGPL-3.0-only OR Commercial OR Commercial`, which is how the one
  occurrence in `scripts/gate-keepers.sh` survived — fixed here). The
  gate now also rejects any identifier line carrying trailing content
  after the Masterclass pair, so the value must END with the exact
  expression (adversarially verified: the doubled form is caught, the
  clean form passes untouched, 919/919 green).
- The estate-wide SPDX header standard: all 919 tracked header-bearing
  files (.rs, .sh, .py, .toml, .yml, .yaml, .md, .c, .gitattributes,
  .markdownlint.yaml) now carry the Masterclass pair —
  `SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)` +
  `SPDX-License-Identifier: AGPL-3.0-only OR Commercial` (markdown in
  the owner's HTML-comment block form). The header gate enforces the
  full expression (substring law: a file still declaring the bare
  AGPL rung fails). NOTICE, the README IP statement, and the in-body
  "All rights reserved." lines migrated to the same year/name form;
  the sibling estate notes updated where they documented the old
  shared 57-byte authors layer.

Verified: diagnostics suite 47/47 green (the provenance rotation's
oracles, binding law, tamper probes, runtime blake3 recompute),
`cosmostrix -V` byte-verified on a live build (the three Masterclass
lines exact, `status=verified` on the new anchor, `sig` five-depth
AUTHENTIC), cargo-deny licenses ok, cargo package ok, header gate
919/919, fmt/clippy clean. Version untouched, permissions 644/755.

### feat: night-ux-orion-1 - the loading lane: a DNA helix for the silent fetch wait

- The `--check-update` fetch (the CLI's one indeterminate wait)
  narrates instead of sitting silent: a background redrawing thread
  paints one grey stderr line - `[Fetching latest release info... ⠋⠏]`
  - while the fetcher child blocks, and erases it before the verdict
  prints. The gate is a terminal stderr; a piped run never sees a
  narration byte.
- Lazy threshold (the owner's auto-detect law): an operation that
  lands inside 100 ms never draws - the fast path's stderr stays
  byte for byte silent, and the indicator appears only when the
  wait is real. The slot clock is deterministic (a pure function of
  elapsed time), so a late redraw repeats a frame instead of
  skipping the sequence.
- The DNA helix: two braille strands running the same ten-frame
  sweep in opposite directions (`HELIX[i]` pairs `SWEEP[i]` with
  `SWEEP[9 - i]`) - the two anti-parallel streams the fetch is
  (the request out, the answer back). The single-strand wave seat
  (`Style::Wave`) exists for the estate's next linear site.
- The fallbacks are detection, never flags: NO_COLOR or a non-UTF-8
  locale drops to the rotating ASCII dash automatically (`-`, `\`,
  `|`, `/`), and the paint rides the existing capability ladder
  through the new `output::grey_err` (truecolor #8B8B8B, 256-color
  index 245, bright black on Color16, plain on mono) - visible by
  construction on dark and light backgrounds alike.
- Byte-contract hygiene: overwrite and clear ride carriage returns
  and spaces only (no CSI erase), every write failure is swallowed
  (the indicator must never be the reason a run dies), and the
  clear blanks cells, not bytes (braille is three bytes per cell).
- Single-source law kept: the benchmark lane's frames re-point to
  the same `SWEEP` table the loading lane renders, so the two
  lanes can never drift; `spin()` now returns the frame cell
  (`&str`) and every display site keeps its format string.
- The old always-draws spinner (night-dragon-maintenance-4) is
  replaced wholesale; the machine's nine new tests live in the
  mirrored `test/output/spinner_tests.rs` (helix table pins, the
  style ladder, the Unicode probe, the lazy slot clock, the
  bracket grammar, the inert/drawn/undrawn machine contracts, the
  cell-width law), plus a `grey_err` ladder pin in grey.rs.

### test: night-frontier-Z8 - the control-loop resonance census: the Power Dragon's coupled backoff axes get their no-limit-cycle proof

- `test/central_control_power_dragon/power_manager/tests_resonance_z8.rs`
  drives the coupled controllers through the adversarial scenario
  matrix (the pacing sawtooth entry 46 measured, the byte sawtooth
  the reader model damps, the combined storm with a thermal pulse
  train, and a clean release window) and asserts at every frame:
  boundedness (both backoffs, the pressure accumulator, the visual
  EMA inside their closed intervals; effective_fps between the
  floor and the base; every signal finite), release (each axis
  decays into the healthy band within the closed-form fall-rate
  frame count; effective_fps returns to base), and
  non-amplification (the ceiling ratchet rides a period-2 ripple
  of exactly one fall step - the honest shape the census found and
  pinned, instead of a pretended flat line).
- Teeth, proven: the storm's raw unclamped accumulation exceeds the
  ceiling (30 frames x 0.05 = 1.5) while the observed value reads
  exactly 1.0 - the clamp is load-bearing, the assertions guard a
  real edge.
- One cfg(test) read-only accessor added
  (reader_backoff_for_test, the visual_pressure precedent); the
  runtime render path and the runtime behavior are untouched.
- Local verification: the lock_ filter passes 153/0 (four census
  scenarios plus the standing locks), fmt-clean, clippy-clean
  across all targets. The filter rides the MSRV lane, the musl
  shards, and the arm64 parity lane on every push. No version bump,
  no dependency change.

### test: night-frontier-Z8 - the conservation-ledger family: six solvers, six named discrete contracts (INV-20)

- `test/engine/cosmic_dragon_engine/cloud/tests/tests_conservation_z8.rs`
  gives every original motion-math system its honest contract, named
  and closed-form: Keplerian orbits get the angular-momentum ledger
  (the infall velocity update is central, so the semi-implicit Euler
  ordering conserves L = x*vy - y*vx EXACTLY per substep outside the
  accretion brake - asserted to f32 rounding on a near-circular orbit
  plus a cloud-level bounded-drift pass; the brake stays disclosed as
  the designed L sink); PIC/FLIP gets the pool ledger (the active
  count is the bookkeeping truth and the speed clamp a hard ceiling,
  every frame); Physarum gets the mass-balance budget (the trail
  total sits inside the closed-form deposit/decay window every
  frame); boids get the flight-band ledger (every active bird inside
  the documented band, no teleport beyond the band's step allowance);
  Lorenz RK4 gets the absorbing-set contract (the honest scope - a
  chaotic system has no monotone energy ledger, so the measured
  envelope plus absorption promptness IS the contract); FABRIK chains
  get the spacing ledger (every segment lands EXACTLY at
  DRAGON_SEGMENT_SPACING from its predecessor, every frame).
- Teeth, proven: the kepler drift helper detects a deliberately
  injected non-central kick - a ledger that cannot see a violation
  cannot enforce one.
- Honest scope: the ledgers read state through the family's existing
  pub(crate) surface (flux motes, lorenz motes, birds, dragons were
  already exposed; physarum's trail field joins the same convention -
  it was the style family's only private state); the runtime render
  path is untouched (entries 32 and 36 see no new surface); the
  bounds are physics bounds, not bit-exact pins.
- Doc truth sync: entry 24's FABRIK mapping read `dna_helix` while
  the solver lives in the dragon style's body chain - the code is
  the truth, corrected in the same landing (INNOVATIONS entry 53
  records the fix).
- Local verification: the lock_ filter passes 149/0 (eight new family
  pins plus the standing locks), fmt-clean, clippy-clean across all
  targets. The MSRV lane, the musl shards, and the arm64 parity lane
  run the filter on every push. No version bump, no dependency
  change; the cfg(test) accessor is the only src touch.

### ci: night-frontier-Z7 - the cross-architecture oracle parity: the pinned engine vector is recomputed on real ARM silicon, and a musl needs bug is fixed

- supermassive.yml grows two legs that close the architecture axis
  the Z1-Z6 proofs never crossed. `sig_parity` runs `sig` on the
  release shape on BOTH arches (x86_64 and the ubuntu-24.04-arm
  runner) and requires exit 0, the five-of-five
  `SIGNATURE: AUTHENTIC` verdict, and the D4 engine-oracle pass row -
  the same compile-time pinned vector the x86_64 lanes
  cross-verified (debug-glibc vs the v3-musl release shape, the
  ci.yml cross-libm leg) now recomputed on real ARM silicon by the
  shipped aarch64 musl binary; a mismatch reports TAMPERED and fails
  the leg, which is the moat working (either outcome is the contract
  functioning), and the sig report uploads so the recomputed digest
  is quotable per arch.
- `arm_lock_suite` runs the `lock_` invariant families (the cosmic
  locks including the zero-alloc ledger INV-18 and the fault-floor
  ledger INV-19, the chroma and crystal locks) under the SHIPPED
  aarch64-unknown-linux-musl target on the ARM runner - the deeper
  half `sig` cannot reach, since the oracle and replay module tests
  do not carry the `lock_` prefix (the D4 vector's in-suite
  cross-check stays with the ci.yml lanes). The compile rides the
  musl_compile levers (line-tables-only, incremental off) with a
  15-minute ceiling (the ARM runner is the slower pole; the
  five-minute law covers battery legs, not the one-compile job).
- Honest scope, recorded in the workflow header and INNOVATIONS
  entry 52: the android shape (pro-android-aarch64) cannot execute
  in CI (a bionic-linked binary does not run on a plain Linux arm
  host), so its parity inherits from the arm64-linux proof plus
  strict-IEEE, and any divergence surfaces on-device through
  `--doctor`'s engine-oracle row.
- A pre-existing workflow bug is fixed in the same landing:
  musl_shards declared `needs: usl_compile]` - a stray bracket made
  the reference a nonexistent job name; the platform tolerated it,
  but the ordering was never guaranteed by spec. The declared
  dependency is now the real one, `musl_compile` (verified by the
  workflow YAML parse: the job list and both `needs` edges).
- Docs: INNOVATIONS.md grows entry 52 (the fifty-two);
  PROOF_ATLAS.md routes row 52 and updates the supermassive
  standing-lane row. No version bump, no dependency change; the
  workflow is the change.

### test: night-frontier-Z7 - the fault-floor ledger (INV-19): the lock suite now proves what the kernel grants, not only what Rust requests

- `test/cosmic_dragon_incubator/tests/fault_ledger.rs` adds INV-19
  over the SAME pinned steady-state window INV-18 uses (the rig is
  shared verbatim): the calling thread's page-fault counters from
  `/proc/thread-self/stat` (per-thread, no allocator hook, no unsafe)
  must read EXACTLY ZERO minor and zero major faults across the 180
  lean frames. The proof rises from "Rust requested nothing" (the
  counting allocator, Kernel Floor 2b) to "the kernel granted
  nothing" (Kernel Floor 2c) — a regression class the allocator
  ledger is structurally blind to (stack growth past the warmup
  high-water mark, arena growth outside the counted calls,
  hook-bypassing allocations) now trips CI.
- The reader is deliberately heap-free (one `File::read` into a
  fixed stack buffer, parsed in place): the first landing's
  `read_to_string` reader measured exactly one arena fault under
  libtest's parallel shared-process execution — precisely the blind
  spot the ledger closes — so the measuring path itself cannot fault
  after the stack primes, and the window measures the frames, not
  the measuring.
- Teeth, proven both directions: the positive control touches 2 MiB
  of fresh pages mid-window and requires the minor count to rise (a
  floor bound, not an exact count — the exact page count of one
  allocation is the kernel's and the allocator's to choose). Local
  verification: the `lock_` filter passes clean end to end, both
  INV-19 directions plus the INV-18 regression check on the shared
  rig; the MSRV lock lane runs the same filter on every push, and
  the supermassive arm64 lane runs it on real ARM silicon.
- Honest scope: the LEAN path (INV-18's exact scope) on Linux; other
  hosts keep the INV-18 allocator contract; exotic environments
  (NUMA page balancing) can inject faults no allocator can cause,
  and the failure message names the counters and the suspected cause.
- No version bump, no dependency change, no runtime code touched:
  the shipped binary is byte-identical. docs/INNOVATIONS.md grows
  entry 51 (the fifty-one); docs/PROOF_ATLAS.md routes row 51.

### build: the release-ledger shape gate joins the push battery (gate-keepers check 22)

- `scripts/gates/check-release-ledger.sh` asserts the writer's own
  shape laws against the real `CHANGELOG.md`, read-only: heading
  count (one `## Released`, one `## Unreleased`), Released above
  Unreleased, the blank spacer, purity inside the section, no
  version line stranded outside it (the incident class), no
  duplicate release lines. The probes are sourced from
  `scripts/lib/changelog-ledger.sh` - one implementation, no copied
  grammar.
- Registered as gate-keepers check 22 and as a step in the ci.yml
  Version sync guard job, so hand-edit drift between bumps fails
  the push instead of waiting for the next release to publish it.

### fix: the release ledger verifies its own writes - the bump's version line can no longer land anywhere but inside ## Released

- `scripts/dev/version-to.sh` ports the zelynic NIGHT-bump-1 laws -
  the fatal class the owner hit on the v80.0.x line: the bump's
  version line rode below the unreleased section because nothing
  ever verified where a write landed. The ledger work moved out of
  the bump's tail into a verified pre-flight
  (`scripts/lib/changelog-ledger.sh`) that runs before any file is
  mutated: the shape law (one `## Released` heading above one
  `## Unreleased`, the blank spacer, bare version lines only - a
  Released block below Unreleased relocates, foreign content
  refuses), the semver law (a bump below the ledger's top refuses
  as the stale-tree downgrade; `--force` records a deliberate
  release-line reset), and the verification law (after any splice
  the file is re-parsed and the line must sit inside `## Released`
  exactly once with Released above Unreleased - any other outcome
  restores the backup and fails the run). A release line stranded
  outside `## Released` heals in place: the strays are deleted and
  the verified splice records the line where it belongs.
- `--check` verification rides the same law: the version line is
  probed positionally inside `## Released`, not grepped anywhere in
  the file - a stranded line fails the check instead of passing it.

### message: default overlay text now reads "Experience with cosmostrix"

- `default_message_text()` (src/types/constants.rs) reworded from
  `"Experience cosmostrix v<CARGO_PKG_VERSION>"` to
  `"Experience with cosmostrix v<CARGO_PKG_VERSION>"` — the default
  bordered overlay in interactive mode reads naturally now. All
  dynamic consumers (startup verbose output, live-reload fallback,
  stuck-cell sweep fixtures) pick the new string up through the
  function; no call site hardcoded the old text.
- Comment and doc references synced so nothing stale survives:
  the generated configfile template, the USER_CONFIG_KEYS comment,
  the phosphor_anomaly wiring note, the live-reload rejection test
  comment, the hunt-36 module doc, and the LIVE_RELOAD_BEHAVIOR.md
  precedence list. The README tagline (`Experience cosmostrix.`)
  is marketing prose, not the runtime default, and stays as-is.
- A/B bench (10 s, cinematic + monolith, 2 runs each,
  `benchmark/bench-labs/night_xenric_msg/`): statistical tie on every
  metric — bench mode never renders the overlay
  (`message_active = false` on all eight runs), so the change is
  rendered-output-only by construction.

### audit: NIGHT-xenric-1 — engine ultra-long-horizon endurance depth audit

- Audit report lands in
  `docs/audits/NIGHT_XENRIC_1_ENGINE_ENDURANCE_AUDIT_2026-11-02.md`:
  the render engine audited against a "useful for millions of years"
  bar, extending the 2026-09-21 overflow audit with a horizon ladder
  and a repo-wide census of session-anchored float conversions.
- Verdict: all surfaces verified at peak, zero code changes. The
  three session-anchored elapsed consumers use the correct
  representation (f64 bucket math, f64 phase with modulo wrap before
  the f32 handoff, u32 hash-only seed); every per-entity timer is
  re-anchored or envelope-bounded; every hot collection is capped,
  drained, or equilibrium-bounded; the self-healing layer covers
  transient corruption. First math wall past the ~585-year OS clock
  envelope is f64-ms precision at ~285,000 years — nothing to fix.
- Record-only round (owner rule: audit-if-peak-skip; docs-only
  changes skip the benchmark).

### license: full relicense from GPL-3.0-only to AGPL-3.0-only

- The open-source license is now AGPL-3.0-only (the license that
  already governs the sibling project). LICENSE now carries the
  verbatim GNU Affero General Public License v3 text; the
  dual-license statement lives in README.md, NOTICE,
  COMMERCIAL_LICENSE.md and docs/LICENSING_FAQ.md exactly as before.
- Every SPDX header across the tree updates from
  `GPL-3.0-only` to `AGPL-3.0-only` (866 files: src, test, scripts,
  docs, benchmark, fuzz, pgo-runner, .github, .cargo, assets). The
  `scripts/gates/check-headers.sh` gate now expects and enforces
  `AGPL-3.0-only`.
- Manifest and packaging follow: `Cargo.toml` `license` field (so
  `cosmostrix --version` and `--doctor` report the new SPDX
  expression via `CARGO_PKG_LICENSE`), `deny.toml` gains
  `AGPL-3.0-only` in the allow list (the workspace crate is part of
  the lock graph cargo-deny scans; the GPL-3.0 entries stay for the
  dependency graph), and the AUR package updates both `PKGBUILD`
  and `.SRCINFO` to `AGPL3`.
- Living docs restate the current terms under AGPL naming:
  README.md (license section, pricing table, IP notice),
  COMMERCIAL_LICENSE.md, docs/LICENSING_FAQ.md, TRADEMARK.md,
  CLA.md, CONTRIBUTING.md, docs/SECURITY_AUDIT.md,
  AI_AGENTS_READ_THIS.md, NOTICE. Historical records
  (archived changelog eras, docs/archive/audits, docs/research,
  benchmark research notes) keep their period-correct prose; only
  their current-law SPDX headers changed.
- The Commercial License path is unchanged: same tiers, same
  pricing, same contact. No version bump rides this commit; the
  owner decides when the license change ships in a release.

### License

- **OEM perpetual path added** — the OEM tier now offers the same two
  paths zelynic ships: annual ($149,999/year) or perpetual ($249,999
  one-time + 20%/year maintenance). Both grant the same redistribution
  rights. Business ($12,999), Enterprise Internal ($64,999), Individual
  ($99) unchanged.
- **Professional tier added** ($1,899/year) — teams up to 5 seats,
  revenue under $500K, priority support with SLA. Fills the 131x
  jump from Individual ($99) to Business ($12,999), which left
  small studios and creative teams without a fitting tier. Zejtron
  already has the analogous tier at the same price; this brings
  cosmostrix to portfolio parity. Individual $99 and Business
  $12,999 are unchanged (byte-identical).

### audit: night-dragon-lts-3 / lts-4 — five-rubric depth audit; three fix commits and one honest report

- Audit report lands in
  `docs/audits/NIGHT_DRAGON_LTS_3_AUDIT_2026-10-31.md`: panic surface
  verified empty, zombies removed, security amplifiers closed, and the
  skip-if-peak verdicts (optimization, concurrency, terminal restore)
  recorded with their reasons.
- Three code commits ride the round: the last production
  `unreachable!` defused plus a `cdf_select` contract pin; verified
  zombie removal (`Cloud::set_async`, the `DRAGON_ACTIVE_*` trio) and
  a 22-line byte-identical Levenshtein consolidation; white-hat
  hardening (Levenshtein 128-byte input cap with sentinel, O_EXCL
  atomic config write, capped `--compare-baseline` read, clamped
  bench warmup).
- Verified per commit: check/fmt/clippy `-D warnings` clean, 110
  targeted unit tests, gate-keepers 20 passed / 0 failed, and a 10 s
  A/B benchmark (base vs HEAD binary) showing identical visuals and
  noise-level perf deltas.

### release: PGO nitro release packages retired — the static musl pair is the full shipped matrix

- `release.yml` drops the `build_pgo` job: the two nitro PGO release
  packages (`cosmostrix-<tag>-linux-amd64-v3-musl-pgo.tar.gz` and the
  v4 twin) are no longer built, signed, or published. Reason: the PGO
  performance edge is not needed in the shipped set and long stability
  wins — every release minute goes to the seven standard packages.
- The publish job's `needs` list drops `build_pgo` accordingly. The
  shipped matrix is 7 archives across 7 OS/arch targets: the static
  musl v3/v4 pair, darwin aarch64, windows x64/arm64, freebsd amd64,
  android aarch64.
- The PGO nitro build stays a LOCAL capability: `./scripts/build.sh
  pgo` (instrument -> benchmark -> optimize), the `pgo-instrument` /
  `pgo-use` cargo profiles, the `pgo-runner` crate, and the `pgo:
  yes/no` doctor line are all untouched. Only the release packaging is
  retired.
- Stale release-matrix doc numbers corrected while auditing the
  removal: MAINTENANCE.md said "11 release archives" (the real count
  was 9) and listed a "linux aarch64" leg that does not exist;
  ABOUT_CI.md said "8-platform binaries" and carried the same phantom
  "Linux aarch64" leg while omitting the FreeBSD release lane.

### license: pricing ladder revision — flagship-premium 5-tier model

- Business raised from $5,199 to $12,999/year; Company tier split
  into Enterprise Internal ($64,999/year, internal-only) and
  OEM / Redistribution ($149,999/year, embedding rights) — the
  previous Company tier conflated internal enterprise use with
  redistribution rights.
- Grandfathering clause added to COMMERCIAL_LICENSE.md: buyers who
  paid before a price move keep their purchased price for their
  purchased term; renewals after term end follow the current table.
- Value Justification section added to COMMERCIAL_LICENSE.md,
  grounding the price in measurable surface (code depth, doc depth,
  tooling depth, six original motion-math systems, three locked
  engines, fourteen rain styles, five-OS cross-platform, seven
  licensed patterns, PGO nitro build).
- README `## Commercial Licensing` table synced to the 5-tier
  ladder with a pointer to the canonical table in
  COMMERCIAL_LICENSE.md.
- docs/LICENSING_FAQ.md synced: the tier-selection, pricing, and
  rebranding answers name the new tiers, and the Company-use
  section becomes Enterprise use.
- Docs-only change: no source, build, or test surface touched, so no
  A/B benchmark per house rule.

### build: night-improve-4 — the Rust edition upgrades 2021 to 2024: the language bump lands across both crates with zero behavior change

- Both Cargo.toml manifests (root crate and pgo-runner) move to
  `edition = "2024"`. MSRV stays at 1.98 — the edition 2024 floor is
  1.85, so the pinned toolchain and the rust-version sync gate are
  untouched.
- The `gen` reserved keyword collision: Frame's content-generation
  field (`gen`), its local aliases, and the thirteen type_rain engine
  consumers become the raw identifier `r#gen` (18 files, 80 tokens).
  Compound names (`cell_gen`, `drawn_gen`, `gen_counter`) are
  untouched by construction.
- Edition 2024 marks `env::set_var` / `env::remove_var` unsafe: all
  160 call sites in the test suite are wrapped in `unsafe` blocks with
  house-style SAFETY comments (69 blocks across 10 test files). No
  production call site exists.
- Edition 2024 pattern ergonomics: the phosphor tests' tuple filters
  take explicit reference patterns (`|&(&energy, &ch)|`), the config
  drain drops the `ref` modifier, and two `contains(i)` calls gain the
  now-explicit borrow.
- `unsafe_op_in_unsafe_fn` hygiene: `hint_reclaim_pages` wraps its
  `madvise` call and the `TraceAlloc` GlobalAlloc forwarding wraps its
  `INNER` calls in inner `unsafe` blocks with SAFETY comments; the
  `tzset` extern block becomes `unsafe extern "C"`.
- Clippy's `collapsible_if` (if-let chains are stable in edition
  2024) auto-collapsed across src and tests via `cargo clippy --fix`.
- Verification: `cargo check --all-targets` green, `cargo clippy
  --all-targets` zero warnings, `cargo fmt --all` clean, and the
  standalone build-script suite passes 10/10 under
  `rustc --edition 2024 --test build.rs`. Compiler-driven migration
  end to end — no behavior change intended; the A/B benchmark pair
  stays the next-task gate.

### infra: night-improve-1 — the scripts/ tree adopts the zelynic shape: root entry points, category directories, zero reference drift

- The scripts/ tree reorganizes to the zelynic layout (git mv, history
  and exec-bit preserved): `build.sh` and `gate-keepers.sh` become the
  two flat root entry points; `build/lib/` rises to `lib/`; the strict
  CI wrapper, the NDK resolver, and the tag-pipeline CI waiter group
  under `ci/`; version bumping (`version-to.sh`,
  `rust-version-to.sh`, `bump-rust-to.sh`) and the visual-preset
  battle tool group under `dev/`; `depthbore/` and the stress/e2e/hang
  harnesses merge under `depth/`; `setup/` becomes `package/`
  (install/uninstall — zelynic's package shape); the five corpus
  audits join their checker siblings in `gates/`. The zelynic folders
  with no cosmostrix counterpart (`sandbox/`, `supermassive/`,
  `setup.sh`) are deliberately not invented.
- Reference drift: zero. 64 live files rewired (5 workflows, build
  pipeline internals, gates, src doc comments, test path pins, and
  20+ live docs) via ordered longest-first replacements with a
  post-pass stale scan — archive changelogs, docs/audits, and
  docs/research keep their historical paths untouched by design.
- scripts/README.md rewritten for the new tree (root entry points +
  nine category directories, every file listed and accounted for).
- Verification: build.sh help + version-sync green from the new
  location; check-ci-path-filters (9 workflows), check-scripts-loc,
  check-name-case, check-headers, check-rs-loc, comment-style, emoji,
  language, and disclaimer gates all green; docs_tests 21 passed; a
  follow-up gate repair carried the documentation disclaimer into the
  v100.0.6 era archive file (the one .md the disclaimer gate caught).
  Render-path sanity bench unchanged (fps in band, alloc_calls 563
  identical, entropy and gini identical — no runtime surface moved).
- Known-local-only: check-permissions reports the cloud checkout's
  umask artifact (664/775 vs 644/755) across the whole tree; git blob
  modes remain canonical 644/755 and CI runners verify them.

### cli: night-improve-2 — the calm grey grammar tier for the -h/--help output: every flag spelling (definition rows and inline prose mentions) rides the zelynic grey law

- Flags are grammar — "context, not content" (the zelynic flag-row
  law): every flag spelling in the help now renders in the calm grey
  #8B8B8B tier. Definition rows (`-c, --color <name>` — the whole
  spelling including its value hint rides inside the span, the indent
  never does) and inline prose mentions ("See --list-colors.",
  "(e.g. -mfss) is rejected") share one tier, so both help surfaces
  (the clap-rendered short help and the colorize_help full reference)
  agree: clap's literal style joins the same tier.
- New `src/output/grey.rs` module (one concern, one module —
  `output/mod.rs` sits 7 lines under its hard LOC cap): the
  four-rung capability ladder pins truecolor #8B8B8B, 256-color
  index 245 (the same rung zelynic pins), ANSI bright black (90) on
  16-color terminals, and plain text on mono/piped (piped bytes stay
  plain — verified: the piped --help carries zero escape bytes).
- The inline matcher is a hand-rolled scanner, not a regex (no new
  dependency): word-boundary anchored, letter required after the
  dashes — kill -9, ranges like 0.0-3.0, and undashed names never
  grey. Splice indices land on ASCII boundaries, so the em-dash-rich
  prose splices UTF-8-safe.
- Section headings keep bold brand purple, runnable examples keep
  bold Matrix green (NIGHT-boost-2) — one tier per semantic, no
  mixed inline paint.
- Verification: cargo check --all-targets green, clippy --all-targets
  zero warnings, fmt clean; 8 colorize_help + 2 grey + 4 help_detail
  honesty + 36 output tests pass; check-rs-loc / check-comment-style
  / check-headers / emoji / language audits green; render-path sanity
  bench unchanged (fps in band, alloc_calls 563 identical, entropy
  and gini identical — the change never touches the rain path).

### docs: night-improve-3 — the README demo assets ride the zelynic round-border law: the video loop and the scene still wear the 24 px radius

- The two demo embeds at the top of the README — the animated
  `cosmostrix-video.webp` loop and the `cosmostrix-4-scene.png` still
  — render centered with
  `border-radius:24px; box-shadow:0 4px 20px rgba(0,0,0,0.15)`,
  byte-identical to the zelynic demo-asset styling the task pins as
  the reference: rounded corners, one soft ambient shadow, no
  hard-edged screenshots above the fold.
- The logo embed stays un-rounded (zelynic's does too — the radius is
  a demo-asset law, not a brand law), the YouTube link row keeps its
  markup, and nothing below the fold moves: pure README HTML
  attribute styling, zero content or asset changes.
- Docs-only change: no source, build, or test surface touched, so no
  A/B benchmark per house rule.

### docs: night-improve-5 — the v100.0.6 era trimmed to its archive file: the live CHANGELOG.md restarts fresh for the upcoming version

- The post-stable maintenance arc (2026-09-14 to 2026-10-10: the
  NIGHT-dinner release-craft series, the NIGHT-security / NIGHT-lts /
  NIGHT-perf hardening lines, the NIGHT-boost campaigns, and the
  post-v100 hunt, audit, docs, and cybersecurity rounds) moved
  verbatim to
  [CHANGELOG-V100.0.6-ERA.md](docs/archive/CHANGELOG-V100.0.6-ERA.md)
  — original order preserved, zero content edits, the same
  immutable-record convention the other era files follow.
- This header's era list now links the four archive files (v100.0.6,
  v100, v80, v50) plus the pre-v13 archive, and the "all three era
  files" note became "all four" with the night-improve-5 move
  recorded.
- The `## v4.0.0` / `## v3.9.0` condensed origin story stays in this
  file, tripwire-locked by `test/docs_tests/metadata.rs` — untouched.
- Docs-only change: no source, build, or test surface touched, so no
  A/B benchmark per house rule.

### docs: night-total-lts-2 — the all-infra depth audit closes at peak: every rubric dimension verified, zero changes needed

- The full infra surface read under the five-dimension rubric
  (stability and crash, code hygiene, optimization, security
  hardening, LTS stability): all 30 `scripts/**/*.sh` files, all 9
  CI workflows, `build.rs`, `.cargo/config.toml`, and the
  supply-chain decision docs. The honest verdict: at peak, zero code
  changes shipped — every candidate finding was already handled in
  code, deliberate by design, or an owner-documented decision.
- The hunt that came back clean: no `pull_request_target` anywhere
  (the fork-PR secret-exfiltration vector does not exist); secrets
  scoped to owner-pushed `v*` tags and `workflow_dispatch` only;
  `build.rs` executes two fixed-argument programs (`git rev-parse`,
  `rustc --version`) with no user-shaped command lines; strict
  `set -euo pipefail` at every shell entry point with sourced
  `lib/` modules inheriting by design; the two `depth/` stress
  harnesses deliberately run without `-e` (failing commands are
  their test cases — forcing `-e` would kill them mid-run); the
  zombie-script hunt found zero orphans (the seven unreferenced
  files are the dynamically sourced `lib/` modules); action tag
  floating re-verified as the recorded owner decision with active
  compensating controls, not an oversight.
- Full rationale, evidence line numbers, and the three trip wires
  that would reopen the verdict:
  [NIGHT_TOTAL_LTS_2_AUDIT_2026-10-11.md](docs/audits/NIGHT_TOTAL_LTS_2_AUDIT_2026-10-11.md).
- Docs-only change: no source, build, or test surface touched, so no
  A/B benchmark per house rule.

### fix+docs: night-total-lts-1 — the cosmostrix skill depth audit: the origin-side terminal reset/restore stack closes at peak, one stale-reference dragon removed

- The full skill layer stack read under the five-dimension rubric
  (stability and crash, code hygiene, optimization, security
  hardening, LTS stability): `terminal/restore.rs`,
  `terminal/terminal_tty.rs`, `terminal/cleanup.rs`,
  `terminal/io_recovery.rs`, `platform/fork_guard.rs`,
  `platform/panic_hook.rs`, `interactive/signal_handlers.rs`, the
  `--reset-terminal` dispatch in `cli/early_returns.rs`, and the guard
  install ordering in `interactive/event_loop.rs`. This is the origin
  side of the skill zelynic imported as the `--reset-terminal` transfer
  (NIGHT-hunt-31).
- The hunt that came back clean: the Linux fork guard forks before any
  thread exists (single-threaded fork by construction, verified against
  every spawn site); the fork-vs-prctl race, the ~200 ms reparent
  window, the Termux wedged-PTY deadlock, the double-panic coredump,
  the SIGTERM zombie window, and the stdout-death mid-rain path are
  each answered in code with tests or SAFETY comments; the three
  external rescue programs run fixed argument vectors with no
  user-shaped input (nothing to inject); the raw-fd writes are
  bounds-checked with `n <= 0` termination.
- The one dragon found and removed (the fix half of this entry): 14
  live code references to `terminal.rs` — a file that no longer exists
  since the monolith split — repointed to their real post-split homes
  (`terminal/mod.rs`, `terminal/draw.rs`, `terminal/io_recovery.rs`)
  across seven files, including the incubator's runtime verdict
  strings. The two remaining `terminal.rs` mentions are deliberate
  historical narrative and stay accurate.
- Zero code-behavior changes, so no A/B benchmark per house rule; the
  comment-only fix verified `cargo fmt --all --check` clean and
  `cargo clippy --all-targets` zero warnings.
- Full rationale, the per-dimension evidence, and the three trip wires
  that would reopen the verdict:
  [NIGHT_TOTAL_LTS_1_AUDIT_2026-10-11.md](docs/audits/NIGHT_TOTAL_LTS_1_AUDIT_2026-10-11.md).

### fix: night-improve-6 — the CLI output color audit closes with three consistency fixes, plus the Business/Company price raise

- The Business and Company tiers are raised to track the compounding
  engineering value (Business $5,000 to $5,199/year, Company $50,199 to
  $100,199/year; Personal and Individual untouched), recorded in the
  Pricing Philosophy section with the sharpened unauthorized-use
  warning, across COMMERCIAL_LICENSE.md, README.md, and
  docs/LICENSING_FAQ.md (the pricing commit of this round).
- The depth audit of every error/failed/unknown/typo output surface
  (referenced against zelynic's identical brand palette) verified the
  two canonical paths are already consistent — `cli/ux.rs` renders
  every fatal CLI path through the branded labeled-block renderer, and
  `clap_styles()` aligns clap's own error/valid/invalid hues with the
  crate palette (brand red 255,90,90 errors, white tips, warn yellow
  invalid values) — then found three surfaces that bypassed the
  contract:
  1. the bench baseline safepath rejections and baseline save/compare
     failures printed plain "error:" text (bench_cosmetics.rs) — all
     four sites now render through `eprintln_error_labeled` like every
     other error, wording preserved;
  2. `clap_styles()` was `#[cfg(unix)]`-gated, so Windows clap-side
     errors (unknown flag, missing value, invalid value) fell back to
     clap's default three-hue styling that the v100.0.0-nightly.1
     mandate had eliminated on Unix — the gate is lifted (clap builder
     styles are platform-neutral ANSI strings; anstream strips them
     where the stream cannot take color), and the change is verified
     by a local `cargo check --target x86_64-pc-windows-gnu
     --all-targets` green run;
  3. the Windows Ctrl-Break install failure printed plain text — now
     error-labeled like its Unix siblings.
- Bonus hunt from the Windows verification build: four
  `std::env::set_var`/`remove_var` call sites in the
  `#[cfg(windows)]` `windows_tests` module of `test/safepath/tests.rs`
  were missed by the night-improve-4 edition-2024 migration (invisible
  to Linux CI, which never compiles that module) — the Windows test
  target did not compile before this round. All four are wrapped in
  unsafe blocks with the house SAFETY comments, and the windows-gnu
  test target now compiles warning-free.
- No render-path or frame-pipeline surface touched, so no A/B
  benchmark per house rule (the benchmark rubric measures rain
  density/entropy/fps behavior, not stderr diagnostics).

### build: night-improve-9 — version-to.sh writes the release ledger and adopts the pgo-runner version

- The zelynic NIGHT-improve-76 shape lands: every bump records the
  release line in the root CHANGELOG.md — a bare `vX.Y.Z` line under
  a `## Released` heading above `## Unreleased`, newest first,
  pre-release and stable alike, created on the first bump. The lane
  probes honestly: a missing file, a missing `## Unreleased` anchor,
  or an unexpected ledger shape warns and writes nothing — a ledger
  this script did not create is not one it rewrites.
- The zelynic NIGHT-improve-67 shape lands with it: pgo-runner (the
  standalone `cargo use-pgo` crate, cosmostrix's answer to zelynic's
  ebpf crate) rides the root version from the next bump on — the
  manifest and its own name-anchored lock entry both — instead of
  shipping a drifting 0.1.0 label beside a v100 binary. While it
  sits at its birth version, `version-to.sh --check` and
  `build.sh version-sync` report the pending adoption instead of
  failing, so CI stays green until the owner's next real bump.
- `version-to.sh --check` grows the matching verification steps
  (manifest and lock agreement, ledger line once the section
  exists); `scripts/lib/version-sync.sh`, `scripts/README.md` and
  this file's own prose document the new active-version surfaces.
- Dev tooling only: no runtime code path touched, no A/B benchmark
  per house rule.

### build: night-improve-11 — the package manifest completes the zelynic masterclass package data: the docs.rs documentation link joins the readme pointer

- The `[package]` block gains its last missing masterclass field
  (the zelynic NIGHT-improve-77 lineage):
  `documentation = "https://docs.rs/cosmostrix"`. Verified live
  before the edit: the crate is published (13 registry versions,
  100.0.7 the head) and the docs.rs rustdoc tree is hosted and
  green - docs.rs/cosmostrix resolves HTTP 200. The field is the
  version-less base URL so it always tracks the newest hosted
  build: crates.io renders it in the crate-page sidebar and the
  index API exposes it to every consumer.
- It completes the parity set that landed with the first half of
  this task: `readme = "README.md"` (the pointer that renders the
  whole crate-page body, guaranteed to ride the registry tarball
  even under this manifest's exclude lane) and the author entry in
  the era's obfuscated no-scrape contact spelling (the address it
  carried is purged estate-wide by the night-remake-1 proton
  contact), accepted by crates.io in
  the author `<...>` slot. The manifest now carries the full
  published-crate set: description, five keywords, four validated
  category slugs, license, repository, documentation, readme,
  rust-version, edition.
- Page-data only: no build, test, or version-sync surface reads
  any of the three fields (grep-audited across build.rs and
  scripts/ - metadata.rs asserts versions only). The pgo-runner
  manifest stays untouched on purpose: `publish = false`, never
  hosted on docs.rs, a documentation link there would be a dead
  URL.
- Verification: `cargo verify-project` success, `cargo
  read-manifest` reads the three fields back, `./scripts/build.sh
  check-all -q` green, codespell clean on both touched files.
  Manifest page-data only - no runtime code path touched, no A/B
  benchmark per house rule.

### fix: night-improve-12 — the demo gif retirement lands with its test guards: the two red CI lanes go green

- v100.0.8 removed the deprecated demo asset
  (assets/cosmostrix-video.gif, commit 7014e8f) but left two
  surfaces keyed to it, and both CI lanes that run the bin test
  harness went red (Tests nextest partition 1/2 and the
  supermassive musl workspace nextest):
  docs_tests::assets::video_assets_exist still asserted the gif
  exists alongside the webp.
- The guard follows the retirement: `video_assets_exist` asserts
  the webp only, the `VIDEO_GIF` constant is gone, and the module
  doc records why (the webp encodes straight from the webm source,
  so the gif intermediate no longer ships).
- Stale-reference sweep beside the failing test: assets/tools.md
  drops the gifski recipe (the tool block keyed to the deleted
  file; the ffmpeg webp recipe stays), and the remaining
  cosmostrix-video.gif mentions live only in docs/archive/ history
  files, which stay untouched on purpose.
- Verification: `cargo test --bin cosmostrix docs_tests::assets`
  green (7/7 guards), `cargo fmt --all --check` clean, clippy
  `--bin --tests` zero warnings, codespell clean on both touched
  files. Test-guard sync only - no runtime code path touched, no
  A/B benchmark per house rule.

---

## v4.0.0 — Atmosphere Engine + Monolith Rain

The "real renderer" era. cosmostrix found its identity here.

- Signature Monolith Rain as the production default (sparse data pillars, segmented blocks).
- Cosmic Dragon Core/Engine/Cache groundwork for adaptive rendering.
- Atmosphere engine, terminal compatibility lab, doctor diagnostics.
- Profile ecosystem, config discoverability, benchmark hardening.
- Canonical metadata alignment across Cargo, README, AUR.

## v3.9.0 — v4 Ground-Work

- Atmosphere visual whisper engine, cosmic dragon architecture discipline.
- Phase 10.5: atmosphere config honesty + profile smoke hardening.

---

## Pre-v13 Era — The Journey From v2 to v12

These releases are documented in detail in [`docs/archive/CHANGELOG_PRE_V13.md`](docs/archive/CHANGELOG_PRE_V13.md). The summary below captures the arc.

### v12.0.0 — Protocol Engine

Terminal protocol detection (kitty keyboard, synchronized output, in-band resize reports). Render path respects each terminal's capabilities instead of falling back to lowest-common-denominator.

### v11.x — Cinematic Peak & Benchmark Depth

- v11.1.0: Benchmark reaches S-tier — RSS memory tracking, p99.9 / max frame-time metrics, sub-component timing (sim/render/io), JSON output mode, live HUD overlay. Theme tuning makes the 43 builtin palettes visually distinct.
- v11.0.0: Cinematic peak. Smoothstep easing on pause/resume, top-to-bottom wave color transitions, mouse-click effects, bracketed-paste safety.

### v10.0.0 — Peak Performance & Stability

Diff-based cell renderer reaches steady state. All known frame-time regressions resolved. Long-run soak tests (10h+) confirm zero leaks in memory, FDs, threads, CPU.

### v5.0.0 — Nightfall

Visual identity overhaul. TrueColor gradients become the default on capable terminals; ANSI 256-color mode remains as a fallback. CRT phosphor decay model replaced with physics-based exponential curve.

### v4.x — Atmosphere Polish

Iterative atmosphere work across v4.5–v4.9: fog vignette tuning, parallax brightness calibration, head self-bloom, climate luminance/saturation minimums, profile luminance offsets. Each release raised the visual floor without changing the architecture from v4.0.0.

### v3.x — The Foundational Era

- v3.9.0: ground-work for v4 (above).
- v3.1.0: first appearance of droplet physics and the rain-style lifecycle.
- v3.0.0: initial public release — basic rain rendering, single color, no scenes, no profiles.

### v2.x — Soak & Stability

- v2.1.0: visual contrast & readability overhaul — readable body glyphs, depth-layer visibility, CRT afterglow, pause/resume easing, mouse mode default-off, safe terminal cleanup on all exit paths.
- v2.0.0: first public-stability release. Stale glyph artifacts fixed, long-idle resync, direct-color auto-detection for `xterm-direct` / `tmux-direct`. 10h+ visual soak checks confirmed no leaks.
<!-- COSMOSTRIX-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — the project ships 80+ .md files and
  perfect sync is a known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of truth.
  Always cross-check against the actual `.rs` files before relying on
  any specific number (test count, LOC, FPS, ms timeout), file path,
  function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
