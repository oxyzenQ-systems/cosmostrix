// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The --help reference manual text, split out of `help_detail.rs`
//! (night-T-1, 2026-11-11): `help_detail.rs` sat exactly at the
//! 800-line hard cap (src/RULES_LOC.md), and the zelynic-shaped help
//! head (banner, description, usage, examples) needed room. The const
//! and its layout contract live here; the print path (`print_help()`)
//! and the NIGHT-boost-2 hygiene tests stay in `help_detail.rs`.
//!
//! night-cybermaster-1: the manual itself outgrew the cap, so it is
//! two constants now - the head here (banner through Common options)
//! and the tail in `help_text_tail.rs` (Config onward) - joined once
//! into the HELP_TEXT every reader uses.

use std::sync::LazyLock;

use super::help_text_tail::HELP_TEXT_TAIL;

/// The head half of the manual: banner, description, usage, examples
/// and the Common options section.
pub(crate) const HELP_TEXT_HEAD: &str = "━━━ cosmostrix — cinematic Matrix rain renderer ━━━

Professional-grade cinematic Matrix rain renderer for serious
terminal environments. Diff-based rendering, perceptual color,
ambient intelligence — one binary, no daemon.

Usage:
  cosmostrix [options]

Examples:
  cosmostrix -c rainbow -v
  # diagnostics report
  cosmostrix --doctor

Common options:
  -c, --color <name>
      Color theme or custom palette name. See --list-colors.
      cosmostrix --color rainbow
      # custom palette from config
      cosmostrix -c cyberpunk_2077

  --color-tune <key=value[,key=value]>
      Tune theme colors. Accepted keys: sat/saturation, bright/brightness,
      head, body, tail. Range 0.0-3.0 (1.0 = no change).
      cosmostrix --color-tune sat=1.5,bright=0.9
      # grayscale
      cosmostrix --color-tune sat=0.0
      # bright head, dim tail
      cosmostrix --color-tune head=1.5,tail=0.5
      Also configurable in config.toml via [color.tune] section.

  --colors-custom <name>
      Load a custom color palette from config (see --list-colors).
      Equivalent to -c <name> for custom palettes: accepts the built-in
      themes AND names defined under [colors-custom.<name>] in
      config.toml (bg + rain stops; see --dump-config for the block
      template).
      cosmostrix --colors-custom tron_legacy

  -C, --charset [--charset-custom] <name>
      Character set. See --list-charsets for available sets.
      Accepts built-in presets or custom names from [charset-custom.<name>].
      cosmostrix --charset binary
      # custom charset from config
      cosmostrix -C cyberpunk_2077

      Custom charsets can be defined in config.toml under
      [charset-custom.<name>] and loaded by name. Custom names take
      precedence over built-in presets with the same name. Example:

        [charset-custom.zen]
        set = \"|\"

      Then: cosmostrix --charset zen
      Or set in config: charset = \"zen\"

      Live reload: editing the [charset-custom] block takes effect on
      the next config save (no restart needed).

  -f, --fps <1-240>
      Target FPS (interactive mode frame limiter). The loop sleeps between
      frames to maintain this cap; press 'i' to see it as `tgt:` in the HUD
      (alongside the render-work `fps:` line, which can be much higher
      because it measures 1000/work_ms, not the capped cadence). Adaptive
      idle throttle may halve the effective rate after 30s of no input
      (shown as `tgt: 30 idle`). In --benchmark mode this sets the
      simulation rate only — avg_fps in the report is unconstrained render
      throughput; check `target_fps` to confirm what you set.
      cosmostrix --fps 30

  -S, --speed <1-100>
      Rain speed as a canonical integer. Runtime Up/Down controls use the
      same safe range.
      cosmostrix --speed 12

  -d, --density <0.01-5.0>
      Rain density multiplier.
      cosmostrix --density 1.25

  --monolith-size <small|normal|large>
      Monolith-only terminal-cell segment scale, not pixel size.
      cosmostrix --scene monolith --monolith-size large

  --async-mode <true|false>
      Async variable column speeds (default: true). When false, all
      columns move at the same speed (uniform pacing) for a rigid,
      mechanical look instead of organic rain. Replaces the old
      --uniform option (removed in v50-beta.3).
      cosmostrix --async-mode false

  --crystal-dragon <true|false>
      oQs-ZADC ambient color drift (default: false). When true,
      enables point-based temperature group system that drifts the
      color palette based on CPU usage or wall-clock time.
      cosmostrix --crystal-dragon true
      (Numeric values are rejected with a hint — seconds belong on
      --crystal-dragon-secs, not this boolean option.)

  --crystal-dragon-secs <SECS>
      oQs-ZADC ambient drift cadence in seconds (default: 60). Range
      0.0-86400.0 — the same range contract as ambient-snapback-secs.
      Accepts the human duration forms (v80.0.0-alpha.2): 60, 60s, 1m,
      1h30m — one vocabulary with the config key and --duration.
      This is the harmony knob for running crystal-dragon together
      with ambient: keep ambient-snapback-secs BELOW this value so
      each drift gets its full visibility window before ambient
      reverts. With ambient active the rhythm is the interlock of the
      two knobs (each drift is visible ambient-snapback-secs, then the
      ambient phase re-asserts; the owner's tuned pair: --crystal-
      dragon-secs 15s + ambient-snapback-secs 10s). Snapback >= polling
      stretches the drift cycle (snapback >= polling edge case — by
      design, not a bug). Tunable live via the crystal-dragon-secs
      config key (live-reload applies edits immediately). The min-dwell
      anti-flicker floor is min(60s, cadence): at the 60s default (or
      slower) palette flips cap at one per minute; an explicit faster
      cadence lowers the floor to match — the value you set is the
      rhythm you get. 86400 = poll once per 24h.
      cosmostrix --crystal-dragon-secs 120
      cosmostrix --crystal-dragon-secs 2m        (same as 120)
      cosmostrix --crystal-dragon-secs 86400     (once per day)

  --power-dragon <true|false>
      oQs-ZADC power adaptive protection (default: true). When false,
      disables aggressive throttle + idle FPS reduction — rain stays
      at user-configured density/speed regardless of CPU pressure.
      cosmostrix --power-dragon false

  --msg-mode <true|false>
      Message overlay master switch (default: true). When false,
      disables BOTH the default message AND any config message/
      message-border. CLI -m / -mb always wins over msg-mode=false.
      cosmostrix --msg-mode false

  --no-effects
      Disable ALL cosmetic effects (default: effects on) — even the
      most valuable ones, per the owner peak-performance directive.
      When set, the following subsystems become no-ops:
        - mouse-click shockwave (the wave-equation field on the cell grid)
        - anomaly zones (LuminanceSurge / GlyphCorruption / PulseWave)
        - ghost events (cinematic glyph streaks)
        - emergent storytelling moments (LuminanceSwell/DensityPulse)
        - msg-fill-style particle sidecars (engrave spark,
          hologram scanline, scorch smoke)
        - border-touch glow pulse (the halo over border-hit columns)
        - CRT vignette (top/bottom edge dim post-process)
        - cursor hover glow (elliptical brightening near the mouse)
      v80.0.0-alpha.1 audit closed the last two leaks: the CRT
      vignette and the hover glow used to keep running under this
      option. Rain-core visuals are NOT cosmetics and stay on:
      droplet trails, phosphor fade, palette wave transitions,
      climate drift. CLI-only (no config key). Useful for VTE
      terminals (Konsole, GNOME Terminal) where particle effects
      cause fullscreen lag, and for simple no-effects mode.
      Existing in-flight particles fade out naturally on the next
      update tick — no visual pop. On low terminals (raw console
      TTY, dumb, pure-CPU renderers) effects auto-disable at startup
      (NIGHT-hunter-18 / S-master-HUNT-24) — this option forces the
      same state everywhere else too.

      S-master-HUNT-24 AUTO-GATE: on CPU-rendered terminals (VTE
      family — GNOME Terminal/kgx, konsole; foot; xterm.js hosts;
      raw Linux console TTY) the effects layer is now disabled
      AUTOMATICALLY at startup — a pure-CPU renderer cannot sustain
      the effects' ANSI rate at fullscreen cell counts (the same
      contract this option expresses manually). GPU terminals
      (Alacritty, kitty, ghostty, WezTerm) and unknown terminals
      keep effects; unknowns are covered by a runtime gate that
      disables effects after sustained output congestion (visible
      in --verbose as [auto-fx] diagnostics). The AUTO-GATE note
      below the bench note explains when the option is redundant.

      Auto-enabled by --benchmark / --bench-all / --bench-frames:
      particles are input-driven (mouse clicks) and never spawn
      during a benchmark run, so the option is redundant in bench mode.
      The bench CONFIG report's no_effects field always shows true
      for any bench mode.
      cosmostrix --no-effects

      Tip: typing the old name --disable-effects gets a migration
      hint pointing to --no-effects (no silent failure; NIGHT-hunt-46 —
      the names are too distant for a typo tip, so the removed-options
      table carries the rename).

  --intro-color <name>
      Intro animation color override. Accepts any builtin theme name
      (see --list-colors) or custom palette name. When unset, the
      intro uses the brand energy-zen palette — -c/--color/
      --colors-custom never repaint the intro logo.
      cosmostrix --intro-color energy-zen

  -s, --screensaver
      Screensaver mode. Only 'q' exits — same quit policy as the default
      mode (no accidental exits from Esc, Ctrl+C, or stray keys). All
      runtime keys still work for interactive control: c/C (cycle colors
      fwd/back), s/S (cycle charsets), x/X (cycle scenes), p (pause),
      i (HUD), [ ] (density), r (reset), Up/Down (speed).
      Mouse click does NOT exit (v17: removed for consistency with the
      only-q-quits policy — this applies to BOTH modes). Mouse events are
      still captured to block text selection and trigger the always-on
      glow/click wave effects.
      Behaviorally the option is nearly a no-op: see
      docs/SCREENSAVER_MODE.md for the full audit of what actually
      differs (two sub-frame scheduling details only).
      cosmostrix --screensaver

  --intro [cosmic|logo|oQs|none]
      Cinematic intro played before the rain engine starts. Pick one
      of three modes (default: logo). The intro plays automatically
      when cosmostrix starts; pass --intro none to skip it entirely.
      The intro is identity (NIGHT-hunter-18 revision): it plays on
      EVERY terminal class — high-perf and low (console TTY, dumb,
      pure-CPU renderers) alike — the terminal class never gates it.
      Only the cosmetic-effects layer is perf-gated on low terminals
      (see --no-effects); an explicit --intro value always wins.
        logo    cosmostrix Logo intro (~4.5s). The ASCII logo fades in
                character by character, a spark falls from the top of
                the screen and ignites the logo on impact, then the
                logo dissolves into Matrix rain starting from the
                outer edges and moving inward. Rain engine takes
                over seamlessly.
        cosmic  Cosmic Burst intro (~5s). A singularity appears at
                center screen, pulses with rising frequency, then
                bursts into cosmic particles (gold, purple, cyan)
                that spiral outward. The particles slow and morph
                into Matrix rain.
        oQs     oQs ident (~3.5s). The oxyzenQ-systems wordmark fades
                in at the center of the terminal, holds, and fades
                out. The capital Q carries the brand purple, the rest
                is white. The wordmark follows the terminal size:
                24-row letters on large, 12 on medium, 6 on small
                terminals (half-block glyphs at 6); below 120 columns
                the compact mark \"oQs\" plays instead, at the same sizes.
        none    Skip the intro entirely.
      Press q (or Q) to skip the intro mid-animation. No other key
      skips — stray keypresses can't cut the cinematic short. Auto-
      skipped only on terminals smaller than 10x5 (MIN_INTRO_COLS x
      MIN_INTRO_LINES). The intro is NOT skipped in --screensaver
      mode — it plays there too (q still skips it). The intro choice
      can be set permanently in config.toml
      via the 'intro' key (e.g. intro = \"cosmic\"). CLI option wins
      over config.

      cosmostrix --intro logo
      cosmostrix --intro cosmic --scene matrix
      cosmostrix --intro none

  Mouse interaction (always on, no option needed)
      Cursor glow: cells near the mouse cursor get a subtle brightness
      boost (ambient halo). Click shockwave: the click injects an
      impulse into a real 2D wave-equation field on the cell grid —
      the solver (leapfrog FDTD, CFL-stable, absorbing edges) produces
      the expanding circular ripple that lights cells toward the
      palette's head color, and simultaneous clicks genuinely
      interfere. Mouse reporting is always active to block text
      selection (drag-select is captured; Shift+drag still selects in
      most terminals — this is a terminal-emulator feature that cannot
      be disabled).

  -m <text>
      Display overlay message (no border).
      cosmostrix -m \"hello\"
      Attached values are refused (-mhello errors) — a flag-shaped
      token must never silently become message text. Use the space
      form (-m \"hello\") or the equals form (-m=hello).

  -mb <text>
      Display overlay message with border.
      cosmostrix -mb \"hello\"
      Same rule as -m: attached values are refused (-mbhello errors).
      Use -mb \"hello\" or -mb=hello.

      Both -m and -mb can also be set in config.toml:
        message         = \"hello\"   (no border, matches -m)
        message-border  = \"hello\"   (with border, matches -mb)
      When neither CLI nor config provides a message, interactive mode
      defaults to a bordered overlay showing \"Experience with
      cosmostrix v<VERSION>\"
      (version is dynamic, read from Cargo.toml at compile time).
      Benchmark mode never shows a message overlay.
      msg-mode = false in config (or --msg-mode false on CLI) disables
      BOTH the default message AND any config message/message-border.
      CLI -m / -mb always wins over msg-mode=false.

  -mfs, --msg-fill-style <style>
      Message overlay reveal animation (default: engrave — v80.0.0-beta.2 owner champion). Eleven
      styles — nine driven purely by elapsed time (stateless, zero
      per-frame cost), plus engrave and scorch (each adds a bounded
      particle sidecar):
        typewriter  The classic reveal: one character every 80 ms, each
                    fading in from 30% to 100% brightness over 100 ms.
                    The border lags behind the text (ease-out curve).
                    This is the pre-v80.0.0-beta.1 default — bit-identical.
        fade        Text appears instantly; the whole block (text and
                    border) fades from 0% to 100% over 800 ms. Fastest
                    path to a readable message.
        words       Word-by-word cascade with land impact: one word
                    every 200 ms, each fading in over 150 ms, then
                    punching in with a 1.3x brightness flash that
                    decays over 80 ms — the word lands with impact,
                    distinct from plain fade (no punch). Progressive
                    but quicker than per-character typing.
        slide       Characters slide up: each glyph fades in one row
                    below its final position (60 ms stagger), then
                    lands and completes its fade. Cinematic credits
                    feel.
        instant     Text appears immediately at full brightness; only
                    the border animates (clockwise draw over 1 s).
        engrave     Laser engraving: each character is burned in at
                    full brightness the moment the head reaches it
                    (80 ms/char), glows 2x white-hot at the engraving
                    head and cools to 100% over 300 ms (a heat trail
                    follows the head), and every newly engraved char
                    throws a small spark burst that flies outward and
                    fades in 200 ms. Respects --no-effects.
        hologram    Holographic projection: each character snaps on
                    at full brightness (80 ms/char — no fade-in),
                    flickers with deterministic per-cell interference
                    for 150 ms (±30% brightness noise), then breathes
                    with a 2% sin ripple that decays over 2 s. A
                    single horizontal scanline sweeps the box top-to-
                    bottom over 600 ms (a thin ▔ line at the cell top,
                    not obscuring the glyph body). Fully stateless.
                    Respects --no-effects (the scanline pass early-outs
                    when effects are disabled, like every particle
                    subsystem).
        glitch      Cyberpunk distortion settle: characters do NOT
                    appear left-to-right — each char's reveal time is
                    a deterministic scramble of its index (cell N can
                    reveal up to 560 ms after its base 80 ms·N slot).
                    Each newly revealed char flickers between 2-3
                    wrong glyphs (deterministic per-cell hash into a
                    fixed ASCII table) for 90 ms before settling on
                    the true one — Matrix-decode feel. Brightness
                    modulates ±20% during the settle. Fully stateless;
                    the glyph substitution IS the reveal math, so
                    --no-effects does not gate it (no particle sidecar).
        scorch      Scorch/burn: each character is scorched in at
                    full brightness in an ember tint (warm orange
                    RGB, not pure red) the moment the head reaches it
                    (80 ms/char), cools over 400 ms — the factor dips
                    1.5 → 0.8 → 1.0 (the charred dim sub-effect,
                    then recovery) and the ember blend fades 1.0 → 0.0
                    (palette color at settle). Every newly scorch'd
                    char throws a slow upward gray smoke puff (░,
                    700 ms lifetime, 16-slot pool, ±20% speed
                    variance + horizontal sway). Extends CellReveal
                    with a tint field (the color-shifting API surface).
                    Respects --no-effects (the smoke sidecar self-gates
                    like every particle subsystem).
        cascade    Waterfall reveal: each column lights up left-to-
                    right (60 ms/column — faster than typewriter's
                    80 ms), and each char drops from 3 rows above
                    its final position, fading in from 40% to 100%
                    brightness over 240 ms. The drop-from-above is
                    visible even on a 1-line overlay (the glyph
                    appears to fall from outside the box) — distinct
                    from typewriter (no drop) and slide (drops from
                    BELOW). Fully stateless; reuses the signed
                    slide_rows field (negative = above). No particle
                    sidecar.
        radar      Sonar sweep reveal: a radar beam rotates clockwise
                    from the top-left corner anchor over 1500 ms,
                    and each content cell pings (dim 0.50 -> 1.4x
                    peak -> settle over 200 ms) when the beam crosses
                    its angle from the anchor. The first SPATIAL
                    style — cells reveal based on POSITION, not
                    index. On a 1-line overlay, cells reveal right-
                    to-left (the sweep crosses small angles last).
                    Fully stateless, zero API extension. No particle
                    sidecar.
      The style applies to the DEFAULT overlay and to -m / -mb /
      config message/message-border alike. Also settable in config.toml:
        msg-fill-style = \"fade\"
      CLI option wins over the config key. Case-insensitive in config
      (typewriter/Fade both accepted), case-sensitive on CLI.
      Typing a close misspelling of the long option (e.g. --msg-fill-styl)
      triggers clap's built-in did-you-mean hint; a short-option typo
      (e.g. -mfss) is rejected with the same suggestion instead of
      silently becoming a message text.
      cosmostrix --msg-fill-style words -mb \"wake up, neo\"
      cosmostrix -mfs engrave -mb \"wake up, neo\"
      cosmostrix -mfs hologram -mb \"wake up, neo\"
      cosmostrix -mfs glitch -mb \"wake up, neo\"
      cosmostrix -mfs scorch -mb \"wake up, neo\"
      cosmostrix -mfs cascade -mb \"wake up, neo\"
      cosmostrix -mfs radar -mb \"wake up, neo\"

  --glitch-level <none|subtle|default|intense>
      Glitch intensity preset.

  --scene <name>
      Apply a built-in scene atmosphere. Scenes set color, charset,
      fps, speed, density, glitch-level, and rain style to curated
      values. Explicit CLI options always override scene-managed values.
      Built-in scenes: cinematic (default), matrix, monolith, vortex,
      flux, lorenz, cosmic_dragon, physarum,
      sorgonemous_intrascals, aeolian, solar_flare, dna_helix,
      murmuration, quasar, neural, signal, classic,
      calm, storm, cosmos, neon, hacker, low-power, matrix_film,
      cosmic-dragon, dragon_hunt, carbonic, crystal-dragon, orange-cat,
      north-stars, curiosity.
      Use --list-scenes to see all entries with descriptions.

      cosmic-dragon is the temporal-prediction milestone scene — a
      deep-space binary rain commemorating the breakthrough
      where horizon=12 + skip-draw + persistent cells slashed dirty_ratio
      from 18.33% to 0.39% and boosted avg_fps from 7,843 to 29,773
      (+280%). It is the visible reward for the achievement, not part
      of the interactive x cycle.

      dragon_hunt is the biggest-bug-hunt milestone scene (cycle
      position 19, right after cosmic-dragon): the Lorenz butterfly
      gliding through the nebula palette on blocks glyphs — the
      visible reward for running the \"glitch rain shift\" to ground
      (NIGHT-hunter-2, HUNT-23..26). Glitch level none: the glitch
      is dead.

      carbonic is a tribute to that same experiment. The temporal-
      prediction code was ultimately reverted in v25 because it
      compromised the cinematic visual quality, but the lessons learned
      about prediction, drift tolerance, and the tension between
      performance and beauty remain invaluable. `carbonic` evokes the
      aesthetic of carbon fiber: dark, dense, futuristic, and resilient.
      Palette `carbon` (dark-grey-to-silver ramp) + charset `binary`
      + speed 18 + density 0.95 produce a dense, energetic metallic
      rain that showcases the engine's throughput.

      cosmostrix --scene matrix
      cosmostrix --scene signal --fps 60
      cosmostrix --scene storm
      cosmostrix --scene low-power
      cosmostrix --scene cosmic-dragon
      cosmostrix --scene dragon_hunt
      cosmostrix --scene carbonic

  --scene-custom <name>
      Apply a user-defined custom scene from config. Custom scenes use
      the [scene-custom.<name>] namespace. At startup, explicit CLI
      options override custom-scene values; at RUNTIME a config save
      (live-reload) overrides the locked CLI values — the block fields
      are config content.

      Custom scenes are first-class citizens: a block is a COMPLETE
      seven-dimension profile (rain, color OR colors-custom, charset OR
      charset-custom, fps, speed, density, glitch-level — ALL
      required; incomplete blocks are rejected by --testconf,
      startup, and live-reload). rain picks the motion style by label
      (glyph, monolith, vortex, flux, lorenz, dragon, physarum,
      black_hole, aeolian, solar_flare, dna_helix, murmuration, quasar,
      neural — a typo'd label is rejected by --testconf, startup, and
      the live-reload watcher like any other invalid value, never
      silently ignored).
      v80.0.0-beta.2: base-scene inheritance is REMOVED — the block's
      own rain field owns the motion style (NIGHT-research-5);
      bold/shading-mode/async-mode are top-level keys, not
      per-block fields. When active, the verbose output shows
      `scene: <name>` and live reload re-applies the block fields
      immediately.

      cosmostrix --scene-custom hacker-mode
      cosmostrix --scene-custom nightcore --fps 60

";

/// The full --help reference manual: the head and the tail joined
/// once. A `LazyLock<String>` so the two static string halves stay
/// plain literals (no macro concatenation, no dependency) while every
/// reader keeps seeing one string.
pub(crate) static HELP_TEXT: LazyLock<String> =
    LazyLock::new(|| format!("{HELP_TEXT_HEAD}{HELP_TEXT_TAIL}"));
