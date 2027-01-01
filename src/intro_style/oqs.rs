// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! oQs intro — the oxyzenQ-systems ident.
//!
//! The organization wordmark `oxyzenQ-systems` fades in at the
//! terminal center, holds, and fades out. The capital `Q` carries the
//! brand purple (`intro_colors::LOGO_COLOR_RGB`, #a855f7); every other
//! glyph is white.
//!
//! ```text
//! Fade in   (0    – 1100 ms)  The wordmark rises from the background
//!                             color to full brightness (smoothstep).
//! Hold      (1100 – 2400 ms)  Full brightness.
//! Fade out  (2400 – 3500 ms)  The wordmark sinks back into the
//!                             background; the rain engine takes over.
//! ```
//!
//! ## Layout
//!
//! The position is computed from the terminal size on every frame, so
//! the wordmark stays centered on any terminal. The full wordmark (16
//! cells) plays when the terminal leaves a two-cell margin on each
//! side; narrower terminals play the compact mark `oQs` instead, so the
//! name is never clipped. Terminals below
//! [`super::MIN_INTRO_COLS`] × [`super::MIN_INTRO_LINES`] skip every
//! intro before this module runs.
//!
//! ## Properties
//!
//! * Deterministic: the frame is a pure function of `(w, h, elapsed
//!   ms)` — no randomness, so the same millisecond always paints the
//!   same frame.
//! * Zero per-frame heap allocation; at most 15 cells are written per
//!   frame.
//! * Colors blend through the oQs-ZADC OKLab pipeline (`lerp_rgb`), the
//!   same blend the other intro styles use, so the fade is perceptually
//!   even.
//! * The fade source is the palette background when the palette sets
//!   one, black otherwise (the rain engine's assumption for a terminal
//!   default background).
//! * Press `q` (or `Q`) to skip; see [`super::should_skip`].

use std::time::Instant;

use crossterm::style::Color;

use super::{IntroOutcome, end_frame, lerp_rgb, should_skip};
use crate::cell::Cell;
use crate::chroma_dragon_engine::intro_colors::LOGO_COLOR_RGB;
use crate::chroma_dragon_engine::palette::color_to_rgb;
use crate::cloud::Cloud;
use crate::frame::Frame;
use crate::terminal::Terminal;

// ─────────────────────────────────────────────────────────────────────────────
// Wordmark + timeline constants
// ─────────────────────────────────────────────────────────────────────────────

/// The organization wordmark. ASCII only, so every glyph is one cell
/// wide and the byte index of a glyph equals its column.
const WORDMARK: &str = "oxyzenQ-systems";

/// The compact mark played on terminals too narrow for the wordmark.
const COMPACT_MARK: &str = "oQs";

/// Cells of free space the wordmark needs on each side; below that the
/// compact mark plays.
const WORDMARK_MARGIN: u16 = 2;

/// Color of every glyph except the accent `Q`.
const WHITE_RGB: (u8, u8, u8) = (255, 255, 255);

/// Phase boundaries (milliseconds from intro start).
const FADE_IN_END_MS: u64 = 1_100;
const HOLD_END_MS: u64 = 2_400;
const FADE_OUT_END_MS: u64 = 3_500;

/// Byte index of the first capital `Q` in an ASCII text. Compile-time
/// checked: the accent follows the glyph, so editing the wordmark can
/// never leave the purple on the wrong column.
const fn accent_index(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'Q' {
            return i;
        }
        i += 1;
    }
    panic!("intro text must carry a capital Q")
}

const WORDMARK_ACCENT: usize = accent_index(WORDMARK);
const COMPACT_ACCENT: usize = accent_index(COMPACT_MARK);

// ─────────────────────────────────────────────────────────────────────────────
// Pure layout + brightness (unit-tested without a terminal)
// ─────────────────────────────────────────────────────────────────────────────

/// Where and what to paint for one frame.
#[derive(Clone, Copy)]
struct Layout {
    text: &'static str,
    /// Column (relative to `text`) that carries the brand purple.
    accent: usize,
    /// Leftmost column of the text on the terminal.
    x: u16,
    /// Row of the text on the terminal.
    y: u16,
}

/// Center the wordmark on a `w` × `h` terminal. Total for every input,
/// including zero: the left margin is `(w - len) / 2` with saturation,
/// the row is `h / 2` (the row convention the other intro styles use),
/// and the margins differ by at most one cell on odd widths.
fn layout(w: u16, h: u16) -> Layout {
    let full = w >= WORDMARK.len() as u16 + 2 * WORDMARK_MARGIN;
    let (text, accent) = if full {
        (WORDMARK, WORDMARK_ACCENT)
    } else {
        (COMPACT_MARK, COMPACT_ACCENT)
    };
    let len = text.chars().count() as u16;
    Layout {
        text,
        accent,
        x: w.saturating_sub(len) / 2,
        y: h / 2,
    }
}

/// Smoothstep easing on `[0, 1]`: slow start, slow end.
#[inline]
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Text brightness in `[0, 1]` at `elapsed_ms` after the intro start.
/// Rise over the fade-in, hold, fall over the fade-out; zero before
/// the first frame is painted and from the end of the fade-out on.
#[must_use]
fn brightness(elapsed_ms: u64) -> f32 {
    if elapsed_ms >= FADE_OUT_END_MS {
        0.0
    } else if elapsed_ms < FADE_IN_END_MS {
        smoothstep(elapsed_ms as f32 / FADE_IN_END_MS as f32)
    } else if elapsed_ms < HOLD_END_MS {
        1.0
    } else {
        let fade = (FADE_OUT_END_MS - HOLD_END_MS) as f32;
        1.0 - smoothstep((elapsed_ms - HOLD_END_MS) as f32 / fade)
    }
}

/// Paint the wordmark at `brightness` onto `frame`. Colors blend from
/// `fade_from` (the background) toward each glyph's target color
/// through the OKLab pipeline. A brightness of zero paints nothing.
fn paint_wordmark(
    frame: &mut Frame,
    w: u16,
    h: u16,
    brightness: f32,
    bg: Option<Color>,
    fade_from: (u8, u8, u8),
) {
    if brightness <= 0.0 {
        return;
    }
    let lay = layout(w, h);
    if lay.y >= h {
        return;
    }
    let t = brightness.clamp(0.0, 1.0);
    for (i, ch) in lay.text.chars().enumerate() {
        let x = lay.x + i as u16;
        if x >= w {
            continue;
        }
        let target = if i == lay.accent {
            LOGO_COLOR_RGB
        } else {
            WHITE_RGB
        };
        let (r, g, b) = lerp_rgb(fade_from, target, t);
        frame.set_force(
            x,
            lay.y,
            Cell {
                ch,
                fg: Some(Color::Rgb { r, g, b }),
                bg,
                bold: false,
            },
        );
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Main entry point
// ─────────────────────────────────────────────────────────────────────────────

/// Entry point for the oQs intro. Plays a ~3.5 s ident: fade in, hold,
/// fade out. The caller (the intro dispatcher) has already validated
/// the terminal size and `IntroType`.
///
/// `logo_color` is unused by design: this ident is brand-colored (the
/// engine's `LOGO_COLOR_RGB` purple and white), so `--intro-color`
/// does not repaint it. Returns [`IntroOutcome::CutShort`] on a `q`
/// skip or a shutdown signal, [`IntroOutcome::Completed`] otherwise.
pub(super) fn run_oqs_intro(
    term: &mut Terminal,
    frame: &mut Frame,
    cloud: &Cloud,
    w: u16,
    h: u16,
    _logo_color: (u8, u8, u8),
) -> std::io::Result<IntroOutcome> {
    let palette_bg = cloud.palette.bg;
    let fade_from = palette_bg.map(color_to_rgb).unwrap_or((0, 0, 0));
    let intro_start = Instant::now();

    loop {
        let elapsed_ms = intro_start.elapsed().as_millis() as u64;
        if elapsed_ms >= FADE_OUT_END_MS {
            break;
        }
        if should_skip()? {
            return Ok(IntroOutcome::CutShort);
        }

        frame.clear_with_bg(palette_bg);
        paint_wordmark(frame, w, h, brightness(elapsed_ms), palette_bg, fade_from);

        end_frame(term, frame)?;
    }

    // Every phase played to the natural end.
    Ok(IntroOutcome::Completed)
}

#[cfg(test)]
#[path = "../../test/intro_style/oqs_tests.rs"]
mod tests;
