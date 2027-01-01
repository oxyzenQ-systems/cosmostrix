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
//! ## Adaptive size
//!
//! The wordmark is drawn in a twelve-row pixel font (one `█` block per
//! font pixel) at one of three scales, so the letter height follows
//! the terminal: 48 rows on a large terminal, 24 on a medium one, 12
//! on a small one. The layout is computed from the terminal size on
//! every frame, so the ident stays centered on any terminal.
//!
//! The largest scale at which the full wordmark fits with a two-cell
//! margin plays first. On a terminal too narrow for it (the twelve-row
//! wordmark is 116 cells wide) the compact mark `oQs` plays at the
//! largest scale that fits. A terminal too short for even that (under
//! sixteen rows) falls back to the plain one-line wordmark, and one
//! narrower than nineteen columns to the one-line compact mark, so the
//! name is never clipped. Terminals below
//! [`super::MIN_INTRO_COLS`] × [`super::MIN_INTRO_LINES`] skip every
//! intro before this module runs.
//!
//! ## Properties
//!
//! * Deterministic: the frame is a pure function of `(w, h, elapsed
//!   ms)` — no randomness, so the same millisecond always paints the
//!   same frame.
//! * Zero per-frame heap allocation; the largest shape (the 48-row
//!   wordmark) writes under twenty-three thousand cells per frame.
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
// Wordmark, timeline and size constants
// ─────────────────────────────────────────────────────────────────────────────

/// The organization wordmark. ASCII only.
const WORDMARK: &str = "oxyzenQ-systems";

/// The compact mark played where the wordmark does not fit.
const COMPACT_MARK: &str = "oQs";

/// Free space the ident keeps on every side, in cells.
const MARGIN: u16 = 2;

/// Color of every glyph except the accent `Q`.
const WHITE_RGB: (u8, u8, u8) = (255, 255, 255);

/// Phase boundaries (milliseconds from intro start).
const FADE_IN_END_MS: u64 = 1_100;
const HOLD_END_MS: u64 = 2_400;
const FADE_OUT_END_MS: u64 = 3_500;

/// Rows in one glyph of the font.
const GLYPH_ROWS: u16 = 12;

/// Blank font columns between two glyphs.
const GLYPH_GAP: u16 = 1;

/// Cells per font pixel, largest first: 4 gives 48-row letters, 2 gives
/// 24, 1 gives 12.
const SCALES: [u16; 3] = [4, 2, 1];

/// The cell a lit font pixel paints.
const BLOCK: char = '█';

/// Byte index of the first capital `Q` in an ASCII text. Compile-time
/// checked: the accent follows the glyph, so editing the wordmark can
/// never leave the purple on the wrong glyph.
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
// The pixel font: twelve rows per glyph, `#` is ink
// ─────────────────────────────────────────────────────────────────────────────

type Bitmap = [&'static str; GLYPH_ROWS as usize];

const G_O: Bitmap = [
    ".......", ".......", ".......", ".#####.", "##...##", "##...##", "##...##", "##...##",
    "##...##", ".#####.", ".......", ".......",
];
const G_X: Bitmap = [
    ".......", ".......", ".......", "##...##", "##...##", ".##.##.", "..###..", "..###..",
    ".##.##.", "##...##", ".......", ".......",
];
const G_Y: Bitmap = [
    ".......", ".......", ".......", "##...##", "##...##", "##...##", "##...##", "##...##",
    ".##.##.", "..###..", "...##..", "..###..",
];
const G_Z: Bitmap = [
    ".......", ".......", ".......", "#######", ".....##", "....##.", "...##..", "..##...",
    ".##....", "#######", ".......", ".......",
];
const G_E: Bitmap = [
    ".......", ".......", ".......", ".#####.", "##...##", "##...##", "#######", "##.....",
    "##...##", ".#####.", ".......", ".......",
];
const G_N: Bitmap = [
    ".......", ".......", ".......", "##.....", "##.###.", "##...##", "##...##", "##...##",
    "##...##", "##...##", ".......", ".......",
];
const G_Q: Bitmap = [
    ".#####.", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##", "##...##",
    "##.####", ".######", ".....##", ".......",
];
const G_HYPHEN: Bitmap = [
    "...", "...", "...", "...", "...", "...", "###", "...", "...", "...", "...", "...",
];
const G_S: Bitmap = [
    ".......", ".......", ".......", ".######", "##.....", "##.....", ".#####.", ".....##",
    ".....##", "######.", ".......", ".......",
];
const G_T: Bitmap = [
    ".....", ".....", ".##..", "#####", ".##..", ".##..", ".##..", ".##..", ".##..", ".####",
    ".....", ".....",
];
const G_M: Bitmap = [
    "..........",
    "..........",
    "..........",
    "##........",
    "####.####.",
    "##..##..##",
    "##..##..##",
    "##..##..##",
    "##..##..##",
    "##..##..##",
    "..........",
    "..........",
];

/// The bitmap and width (in font pixels) of one wordmark glyph.
fn glyph(ch: char) -> Option<(&'static Bitmap, u16)> {
    let bitmap = match ch {
        'o' => &G_O,
        'x' => &G_X,
        'y' => &G_Y,
        'z' => &G_Z,
        'e' => &G_E,
        'n' => &G_N,
        'Q' => &G_Q,
        '-' => &G_HYPHEN,
        's' => &G_S,
        't' => &G_T,
        'm' => &G_M,
        _ => return None,
    };
    Some((bitmap, bitmap[0].len() as u16))
}

/// Width and height, in cells, of `text` at `scale` cells per font
/// pixel.
fn measure(text: &str, scale: u16) -> (u16, u16) {
    let font_pixels: u16 = text
        .chars()
        .filter_map(glyph)
        .map(|(_, width)| width + GLYPH_GAP)
        .sum::<u16>()
        .saturating_sub(GLYPH_GAP);
    (font_pixels * scale, GLYPH_ROWS * scale)
}

/// Whether `text` at `scale` fits on a `w` × `h` terminal with the
/// margin on every side.
fn fits(text: &str, scale: u16, w: u16, h: u16) -> bool {
    let (width, height) = measure(text, scale);
    width + 2 * MARGIN <= w && height + 2 * MARGIN <= h
}

// ─────────────────────────────────────────────────────────────────────────────
// Pure layout + brightness (unit-tested without a terminal)
// ─────────────────────────────────────────────────────────────────────────────

/// What and where to paint for one frame. `scale` is the cells per
/// font pixel; zero means the plain one-line text one row high.
#[derive(Clone, Copy, Debug)]
struct Layout {
    text: &'static str,
    /// Glyph (relative to `text`) that carries the brand purple.
    accent: usize,
    scale: u16,
    /// Leftmost column and topmost row of the shape on the terminal.
    /// The extent follows from `measure(text, scale)`.
    x: u16,
    y: u16,
}

impl Layout {
    fn centered(text: &'static str, accent: usize, scale: u16, w: u16, h: u16) -> Self {
        let (width, height) = measure(text, scale);
        Self {
            text,
            accent,
            scale,
            x: w.saturating_sub(width) / 2,
            y: h.saturating_sub(height) / 2,
        }
    }
}

/// Center the ident on a `w` × `h` terminal at the largest size that
/// fits: the wordmark at 48, 24 or 12 rows, else the compact mark at
/// 48, 24 or 12 rows, else a plain one-line text. Total for every
/// input, including zero.
fn layout(w: u16, h: u16) -> Layout {
    for &scale in &SCALES {
        if fits(WORDMARK, scale, w, h) {
            return Layout::centered(WORDMARK, WORDMARK_ACCENT, scale, w, h);
        }
    }
    for &scale in &SCALES {
        if fits(COMPACT_MARK, scale, w, h) {
            return Layout::centered(COMPACT_MARK, COMPACT_ACCENT, scale, w, h);
        }
    }
    let (text, accent) = if w >= WORDMARK.len() as u16 + 2 * MARGIN {
        (WORDMARK, WORDMARK_ACCENT)
    } else {
        (COMPACT_MARK, COMPACT_ACCENT)
    };
    let width = text.chars().count() as u16;
    Layout {
        text,
        accent,
        scale: 0,
        x: w.saturating_sub(width) / 2,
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

/// Paint the ident at `brightness` onto `frame`. Colors blend from
/// `fade_from` (the background) toward each glyph's target color
/// through the OKLab pipeline. A brightness of zero paints nothing.
fn paint_shape(
    frame: &mut Frame,
    w: u16,
    h: u16,
    lay: &Layout,
    brightness: f32,
    bg: Option<Color>,
    fade_from: (u8, u8, u8),
) {
    if brightness <= 0.0 {
        return;
    }
    let t = brightness.clamp(0.0, 1.0);
    let color_of = |is_accent: bool| {
        let target = if is_accent { LOGO_COLOR_RGB } else { WHITE_RGB };
        let (r, g, b) = lerp_rgb(fade_from, target, t);
        Some(Color::Rgb { r, g, b })
    };

    if lay.scale == 0 {
        if lay.y >= h {
            return;
        }
        for (i, ch) in lay.text.chars().enumerate() {
            let x = lay.x + i as u16;
            if x >= w {
                continue;
            }
            frame.set_force(
                x,
                lay.y,
                Cell {
                    ch,
                    fg: color_of(i == lay.accent),
                    bg,
                    bold: false,
                },
            );
        }
        return;
    }

    let scale = lay.scale;
    let mut pen = lay.x;
    for (i, ch) in lay.text.chars().enumerate() {
        let Some((bitmap, glyph_width)) = glyph(ch) else {
            continue;
        };
        let fg = color_of(i == lay.accent);
        for (row, line) in bitmap.iter().enumerate() {
            for (col, cell) in line.bytes().enumerate() {
                if cell != b'#' {
                    continue;
                }
                let ink_x = pen + col as u16 * scale;
                let ink_y = lay.y + row as u16 * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        let x = ink_x + dx;
                        let y = ink_y + dy;
                        if x < w && y < h {
                            frame.set_force(
                                x,
                                y,
                                Cell {
                                    ch: BLOCK,
                                    fg,
                                    bg,
                                    bold: false,
                                },
                            );
                        }
                    }
                }
            }
        }
        pen += (glyph_width + GLYPH_GAP) * scale;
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
        let lay = layout(w, h);
        paint_shape(
            frame,
            w,
            h,
            &lay,
            brightness(elapsed_ms),
            palette_bg,
            fade_from,
        );

        end_frame(term, frame)?;
    }

    // Every phase played to the natural end.
    Ok(IntroOutcome::Completed)
}

#[cfg(test)]
#[path = "../../test/intro_style/oqs_tests.rs"]
mod tests;
