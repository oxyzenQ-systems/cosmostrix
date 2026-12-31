// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The --help reference manual, tail half: the Config, Diagnostics,
//! Discovery, Runtime controls, Help and Rendering philosophy
//! sections. Split out of `help_text.rs` at the Config: section
//! boundary (night-cybermaster-1) when the manual outgrew the
//! 800-line source cap; `help_text.rs` owns the head and joins the
//! two halves into the one HELP_TEXT the print path and the hygiene
//! tests read.

/// The tail half of the manual, joined after `HELP_TEXT_HEAD`.
pub(crate) const HELP_TEXT_TAIL: &str = "Config:
  --config <path>
      Load config from an explicit path instead of the default
      ~/.config/cosmostrix/config.toml (Linux, macOS, FreeBSD, Android
      Termux — or $XDG_CONFIG_HOME/cosmostrix/config.toml if set) or
      %APPDATA%/cosmostrix/config.toml (Windows).
      Security: strict whitelist — path must be inside one of:
        ~/.config/cosmostrix/                  (Linux, macOS, FreeBSD, Termux)
        /etc/cosmostrix/                       (Linux, macOS — system-wide)
        /usr/local/etc/cosmostrix/             (FreeBSD — system-wide)
        $PREFIX/etc/cosmostrix/                (Termux — system-wide)
        /sdcard/cosmostrix/                    (Termux — external storage)
        %APPDATA%/cosmostrix/ or %ProgramData%/cosmostrix/ (Windows)
      Everything else is rejected (current directory, /tmp/, ~/, etc.).
      Must have .toml extension.

  --dump-config [path]
      Print a complete, commented example config and exit.
      With a path argument, writes to that file instead of stdout.

      Without a path: prints to stdout. Shell redirection (>, >|) is
      BLOCKED — cosmostrix detects stdout-redirected-to-file and refuses
      to write, because the shell bypasses the whitelist. Use the
      explicit path form for file output. Piping to another command
      (cosmostrix --dump-config | less) is allowed.

      With a path: writes to that file. The path must:
        1. Be inside one of the whitelisted cosmostrix directories
           (strict whitelist, same set as --config: ~/.config/cosmostrix/,
           /etc/cosmostrix/, /usr/local/etc/cosmostrix/,
           $PREFIX/etc/cosmostrix/, /sdcard/cosmostrix/,
           %APPDATA%\\cosmostrix\\ or %ProgramData%\\cosmostrix\\)
        2. Have a .toml extension (strict, same as --config;
           case-insensitive: CONFIG.TOML is accepted)
      Everything else is rejected.

      If the target file already exists, --dump-config refuses to
      overwrite it (data-loss guard) and suggests a sibling name
      like config.new.toml — a suggestion that satisfies both rules
      above, so following it verbatim works. --force overwrites.

      Examples (correct):
        # view on TTY
        cosmostrix --dump-config
        # pipe to pager
        cosmostrix --dump-config | less
        # write to file
        cosmostrix --dump-config ~/.config/cosmostrix/config.toml
      Examples (rejected):
        # blocked (shell redirect)
        cosmostrix --dump-config > /tmp/a.txt
        # wrong extension
        cosmostrix --dump-config ~/.config/cosmostrix/test.conf
        # outside whitelist
        cosmostrix --dump-config /tmp/a.toml

      Config policy: invalid values print an error and exit (code 2).
      No silent fallback — strict validation.

  --config-path
      Print the resolved default config path and exit.

  --testconf
      Validate config file and report errors
      (typos, unknown keys, invalid values). Exit 0 = pass, 2 = fail.
      Run --config-path to see the resolved path for your platform.

  --force
      Force overwrite when writing files. Currently scoped to --dump-config
      ONLY: allows overwriting an existing config at the target path.
      Default --dump-config refuses to overwrite (data-loss guard).
      Other write operations (--save-baseline, etc.) are NOT affected
      by --force — --save-baseline's own policy is always-overwrite (no
      refuse guard, --force not involved).
      Examples:
        cosmostrix --dump-config ~/.config/cosmostrix/config.toml --force
      Destructive: replaces the existing file with the example template.

  Precedence (highest wins):
      STARTUP: built-in defaults < scene defaults (fills unset keys
      only) < config values < config scene-custom < CLI scene
      < CLI scene-custom < explicit CLI options.
      RUNTIME: built-in defaults < scene defaults < CLI lock (locked
      startup value) < config keys incl. scene-custom block fields
      < ambient scene (while a phase is active) < user shortkeys.

      Key rules: a value set in config.toml ALWAYS wins over a scene's
      hardcoded default (scenes only fill keys the user did NOT set);
      at runtime a present config key beats the locked CLI value (the
      CLI lock is only the fallback when the key is removed); while an
      ambient phase is active, the scheduled scene owns scene, color,
      charset, fps, speed, density, and glitch-level. A
      [scene-custom.<name>] block layer overrides CLI locks only when
      config-side intent selected it (the config scene key or the
      ambient scheduler); a CLI-selected custom scene keeps the
      CLI-shadowed fields locked at runtime.

Diagnostics:
  --doctor         Build info, renderer details, environment diagnostics, and
      terminal compatibility check. (v17: --info merged into --doctor)
  sig            Verify the embedded build signature: the six-depth
      report (runtime identity, embedded marker, blake3 anchor integrity,
      binary self-hash) plus the embedded engine oracle (a pinned 16-frame
      synthetic sequence rendered in-memory against the compile-time vector)
      plus the commit-signature binding (the commit the binary was built
      from is GPG-signed by the pinned maintainer key, verified at build
      time). A build on a signed HEAD ends `SIGNATURE: AUTHENTIC (6/6
      depths verified)`; a build on an unsigned HEAD refuses D5 by name
      (5/6) — both are the honest verdict for their build. A depth that
      cannot run here renders `unavailable` with its reason and never
      fails the verdict; a contradicting depth renders `refused` and the
      verdict names it.
      Exit codes (the zejtron estate law): 0 = AUTHENTIC (the only
      green exit), 1 = UNSIGNED and TAMPERED alike (a refused depth is
      a failed gate, with a labeled error line on stderr), 2 = usage.
      `sig` is a subcommand (`signature` is its alias) and takes one
      option: `--print-json` prints the same matrix as one jq-ready
      JSON line (the retired --sig flag spelling is no longer a valid
      flag). See docs/INNOVATIONS.md entry 31 for the mechanism and
      its honest limits.
      cosmostrix sig
      cosmostrix sig --print-json
  --bench-cosmetics
      Benchmark the bench-skipped cosmetics paths: message overlay +
      HUD write into the measured frame (use with --benchmark).
      Measures what bench mode deliberately skips; pair with
      --message/--msg-fill-style/--message-border to pick the overlay
      configuration.
      cosmostrix --benchmark --bench-cosmetics
  --docs           Print engine documentation and architecture overview.
      Plain-text dump of The oQs-ZADC render engine (diff-based): the
      five cooperating subsystems (diff-based cell renderer, 3-layer
      parallax, phosphor persistence, density noise + wind gusts),
      the performance profile, and the design constraints. Pipes cleanly into less, grep, or docs
      generators (no ANSI codes).
      cosmostrix --docs
  --benchmark      Renderer benchmark (5 seconds default; override with --bench-duration).
      Runs DRY by default (no ANSI written to any file descriptor) to
      measure pure engine throughput. Add --bench-io for wet I/O.
  --bench-duration <N>
      Benchmark duration (default 5s). Accepts compound forms: 5, 6s, 30m,
      1h30m (integer-second grammar — fractional forms like 0.5d are
      --duration / --crystal-dragon-secs only). Minimum 1s, maximum 24h —
      the hard OS-protection ceiling
      (v80.0.0-alpha.1: every time-scale input is capped at one day; use
      endurance runs up to 24h, then relaunch). Use with --benchmark for
      long-run drift / leak / thermal-throttle detection.
      The DRIFT section of the report compares first-half FPS vs second-half FPS.
  --screen-size <WxH>
      Fixed virtual screen size (e.g. 120x40). Min 1x1; 7680x4320 (8K UHD)
      cap in --benchmark mode. Interactive mode has no hard cap — a size
      larger than the terminal is accepted, warned about, and clipped to
      the terminal's top-left. Useful
      for benchmarking at exact dimensions or rendering independent of
      terminal resize.
  --json           Output benchmark as JSON (use with --benchmark).
      Machine-readable single-line JSON for CI/scripts. Mirrors the text
      report's section set (19 top-level JSON sections). Option fields
      emit null; NaN/Inf emit null. --bench-all --json emits the
      scaling-ladder schema instead.
  --bench-io       Benchmark with wet terminal I/O — writes ANSI to /dev/null
      so the kernel syscall path is exercised without terminal emulator
      overhead. Measures real write bandwidth + latency. Default is dry
      (no I/O).
      cosmostrix --benchmark --bench-io --bench-duration 30
  --bench-all      Run benchmark across a fixed ladder of screen sizes
      (6x6 -> 20x20 -> 40x20 -> 80x24 -> 120x40 -> 200x60). Prints a
      Scaling summary table at the end. Use with --bench-duration to set
      per-size duration (default 2s each).
      cosmostrix --bench-all --bench-duration 5s
  --bench-scene <NAME>
      Benchmark I/O scene (used with --bench-io). Selects which render
      path the wet benchmark exercises:
        lean             (default) emit_cell_lean path — per-dirty-cell
                         SGR emission. The fastest interactive path.
        production-draw  mirrors Terminal::draw full-redraw path:
                         MoveTo per row + ColorCache SGR + BOLT bold
                         escape. Use to measure the BOLT-backed production
                         render path the user actually sees.
      Strict: only the two values above are accepted. Typos (e.g.
      \"leanax\", \"production-drawmadadadaxa\") are rejected with an error
      at parse time — never silently fallback'd to the default lean path.
      cosmostrix --benchmark --bench-io --bench-scene production-draw
  --save-baseline <path>
      Save benchmark JSON to a file (whitelist-enforced absolute path,
      same as --config). Use to lock in a regression baseline for later
      diffing. ALWAYS overwrites an existing baseline file (no refuse
      guard, --force not involved).
      cosmostrix --benchmark --save-baseline \"$HOME/.config/cosmostrix/base.json\"
  --compare-baseline <path>
      Compare the current benchmark run against a saved baseline JSON.
      Seven metrics with per-metric thresholds; per-row statuses
      OK / + BETTER / - WORSE, verdicts \"! N REGRESSION(S) detected\",
      \"+ N improvement(s) detected. No regressions.\" or
      \"OK: no significant changes detected.\". A missing, corrupt or
      foreign baseline fails the comparison and exits 2 so CI gates
      stay honest.
      cosmostrix --benchmark --compare-baseline \"$HOME/.config/cosmostrix/base.json\"
  --reset-terminal
      Emergency terminal recovery — the last resort.
      Use after SIGKILL (kill -9) or crash leaves the terminal broken.
      5-layer defense-in-depth recovery:
        1. ANSI restore: disable mouse, focus, paste, alt screen, sync output
        2. ANSI reset: clear screen + scrollback + cursor home
        3. crossterm: LeaveAlternateScreen, Clear, Show cursor, EnableLineWrap
        4. stty sane: restore terminal line discipline (raw mode off)
        5. reset + tput reset: external terminal reset utilities
      Also resets scroll region, character set, and auto-wrap.
      Repeat-safe: an accidental double invocation is harmless (idempotent).
      cosmostrix --reset-terminal
  -v, --verbose    Print diagnostic info to stderr before launching. Shows
      config path, resolved values, terminal detection, system feeling
      state. Includes a dedicated Ambient section showing the schedule
      entries + the effective `ambient-snapback-secs` value (from config
      or default 30s) + the auto-snapback idle threshold. On exit, prints
      a final runtime state section with the local exit time and total run
      duration (v50.0.0-rc.1), followed by any live-reload field changes,
      the always-printed `snapback_secs` + `ambient_entries`
      effective values (v50.0.0-beta.7 LTS), and the ambient diagnostics
      summary. v80.0.0-beta.2 (S-master-LOGIC-1): the change-tracked
      field list is COMPLETE — every live-reload-able dimension
      (color_scheme, scene, charset, speed, density, fps, glitch_level,
      bold, shading, monolith, color_bg, color_tune, msg_*, dragons,
      async_mode, intro_color) discloses a `value (was startup_value)`
      line, so heavy mid-run editing shows every change from the
      startup baseline.
      NIGHT-boost-3: in interactive mode -v also implies the full
      session telemetry — the per-frame performance accounting and the
      exit PERFORMANCE REPORT that --perf-stats prints (timing, frames,
      motion/dirty-cell stats, backpressure, alloc ledger, terminal
      encoding stats), so one option is the complete debugging
      instrument: config at startup, behavior during the run, telemetry
      at exit. Benchmark mode is excluded (the bench report is the
      comprehensive one).

Discovery:
  --list-colors    Show color theme names.
                        There are 44 built-in themes.
  --list-charsets  Show available character sets.
  --list-scenes    Show built-in and custom scenes (from config).
  --show-scene <NAME>   Show full details for a built-in or custom scene.

Advanced (intentionally not in clap's auto-list, but documented here — honest disclosure):
  These options are intentionally excluded from clap's auto-generated argument
  list to keep the first impression clean, but they ARE documented in this
  manual. They are NOT deprecated, NOT experimental, and NOT internal-only
  — every one of them is a stable, supported knob. Most have an equivalent
  config key (see config.toml via --dump-config).

  Appearance:
  -b, --bold <0|1|2>
      Bold style (0=off, 1=random [default], 2=all).
      Config: bold = 1
  --color-bg <black|default-background>
      Background rendering mode. 'black' (default) forces solid #000000;
      'default-background' follows the terminal emulator background.
      Config: color-bg = \"black\"
  -M, --shading-mode <0|1>
      Shading mode (0=random, 1=cinematic [default]).
      Config: shading-mode = 1
  --color-mode <0|16|256|24>
      Force color depth (auto-detected by default). Allowed: 0 (mono),
      16, 8/256 (8-bit), 24/32 (truecolor). Default: 24-bit if supported
      (COLORTERM), else 8-bit (TERM=...256color), else 16-color.

  Timing & glitch:
  -g, --glitch-ms <LOW,HIGH>
      Glitch duration range in ms (min 1, max 5000). Default: 300,400.
      Config: (via --glitch-level preset)
  -l, --linger-ms <LOW,HIGH>
      Linger time range in ms (min 1, max 60000). Default: 1,3000.
      Config: (via --glitch-level preset)
  --duration <seconds>
      Interactive auto-exit after N seconds (min 0.1, max 86400; <=0 disables).
      Accepts the human duration forms (v80.0.0-alpha.2): 5, 5s, 30m, 1h30m —
      the same vocabulary as --crystal-dragon-secs and the -secs config keys.
      NOOP in --benchmark/--bench-frames/--bench-all mode (warned at startup).
  --perf-stats
      Print performance statistics summary on exit (interactive mode).
      In --benchmark mode the BenchReportData is always emitted; this
      option is for interactive runs that want a final perf summary.
      NIGHT-boost-3: implied by --verbose in interactive mode — pass it
      explicitly only for a non-verbose, telemetry-only run.

  Bench:
  --bench-frames <N>
      Run headless benchmark for exactly N frames and exit. Alternative
      to --bench-duration when you want frame-count-based measurement
      instead of time-based. Useful for cross-machine A/B at identical
      workloads. min 1, max 1000000000 (1e9 — the typo-guard ceiling
      mirroring the time knobs' 24h courteous-guest policy; for
      time-based runs use --bench-duration). Dispatch precedence:
      --bench-all > --benchmark > --bench-frames.
      If --bench-frames is set alongside a higher-precedence option, --bench-frames
      is ignored (warned). If --bench-frames is set with --bench-duration and
      neither --bench-all nor --benchmark is set, --bench-frames wins
      (--bench-duration ignored, warned).
  --bench-replay
      Run the deterministic replay oracle and exit: renders a
      fixed-seed, anchored-clock, pinned-screen frame sequence
      headlessly and prints one blake3 hash line per N frames plus a
      folded `replay-digest:` line. Two runs of the same invocation
      must produce byte-identical digests — the replay tests assert it
      in-process and the CI replay-oracle step asserts it across
      processes. --bench-frames and --screen-size stay honored as
      deterministic inputs; everything host-dependent (env screen,
      terminal size, oQs-ZADC ambient engine polling) is force-disabled,
      so the digest pins the render contract, not the machine.
      cosmostrix --bench-replay
      cosmostrix --bench-replay | grep replay-digest

Runtime controls:
  q             Quit              p          Pause / resume
  c / C         Cycle theme       s / S      Cycle charset
  x / X         Cycle scene       [ / ]      Density
  Up / Down     Speed
  r             Restart from zero (like a fresh launch)
  i             Toggle live HUD (fps / tgt / max / p99 / cpu / rss / ehs / prs /
                sped / dsty / scn / chr / clr / up / screensize / cid)
                See docs/HUD.md for what each line means, why `fps:` ≠ `--fps`,
                and diagnostic recipes for common symptoms.
  While paused, ONLY p (resume) and q (quit) respond — every other
  key (including i) is ignored, and HUD metrics freeze until resume.
  Uppercase C/S/X = reverse cycle (Shift or CapsLock produces the
  uppercase letter; kitty-protocol terminals reporting the base
  codepoint + SHIFT are normalized internally). Shift is the ONLY
  modifier accepted — Ctrl/Alt/Super/Hyper/Meta/Fn combos are always
  ignored, and every non-cycle key responds only to the bare press.

Help:
  -h, --help       Print this full reference manual.
  -V, --version    Print complete version and build information.
  --check-update   Check the latest upstream release.

Rendering philosophy:
  cosmostrix is CPU-only by design. The terminal is a text medium —
  ANSI escape sequences are the brush, glyphs are the pixels. No GPU
  context (OpenGL/Vulkan/Metal/DirectX/WebGPU) is ever created. GPU
  image-mode would change cosmostrix from \"terminal rain\" to \"image
  rain\" — a different program. See --doctor Renderer for the field-level
  declaration and docs/PHILOSOPHY.md for the full rationale.
";
