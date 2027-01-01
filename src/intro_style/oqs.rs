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
//! The wordmark is drawn in a twelve-row pixel font at one of three
//! tiers, so the letter height follows the terminal: 24 rows on a
//! large terminal, 12 on a medium one, 6 on a small one. The 6-row
//! tier packs two font rows into one cell through the half-block
//! glyphs (`▀` upper half, `▄` lower half, `█` where both rows are
//! lit), so the same letterforms play at every size and the font
//! pixels come out square on a real terminal (a cell is roughly twice
//! as tall as it is wide). The layout is computed from the terminal
//! size on every frame, so the ident stays centered on any terminal.
//!
//! The largest tier at which the full wordmark fits with a two-cell
//! margin plays first: the wordmark needs 120 columns at 6 or 12 rows
//! and 236 columns at 24 rows. A narrower terminal plays the compact
//! mark `oQs` at the largest tier that fits. A terminal too small for
//! even the 6-row compact mark (under 27 columns or 10 rows) falls
//! back to the plain one-line wordmark, and one narrower than
//! nineteen columns to the one-line compact mark, so the name is
//! never clipped. Terminals below
//! [`super::MIN_INTRO_COLS`] × [`super::MIN_INTRO_LINES`] skip every
//! intro before this module runs.
//!
//! ## Properties
//!
//! * Deterministic: the frame is a pure function of `(w, h, elapsed
//!   ms)` — no randomness, so the same millisecond always paints the
//!   same frame.
//! * Zero per-frame heap allocation; the largest shape (the 24-row
//!   wordmark) writes under two thousand cells per frame.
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

/// The cell a lit font pixel paints at the 12- and 24-row tiers, and
/// at the 6-row tier when both of its font rows are lit.
const BLOCK: char = '█';

/// Upper-half block: the top font row of the cell is lit, the bottom
/// one is not.
const HALF_TOP: char = '▀';

/// Lower-half block: the bottom font row of the cell is lit.
const HALF_BOTTOM: char = '▄';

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

// ─────────────────────────────────────────────────────────────────────────────
// Size tiers
// ─────────────────────────────────────────────────────────────────────────────

/// The three size tiers, largest first. Each tier names the letter
/// height in cell rows: 24 on a large terminal, 12 on a medium one,
/// 6 on a small one. The 6-row tier renders two font rows per cell
/// through the half-block glyphs, so the same twelve-row letterforms
/// play at every size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tier {
    /// 24 rows: a 2×2 block of cells per font pixel.
    Rows24,
    /// 12 rows: one cell per font pixel.
    Rows12,
    /// 6 rows: one cell per font-pixel column, two font rows per cell
    /// (half-block rendering).
    Rows6,
}

const TIERS: [Tier; 3] = [Tier::Rows24, Tier::Rows12, Tier::Rows6];

impl Tier {
    /// Letter height in cell rows.
    fn rows(self) -> u16 {
        match self {
            Tier::Rows24 => 2 * GLYPH_ROWS,
            Tier::Rows12 => GLYPH_ROWS,
            Tier::Rows6 => GLYPH_ROWS / 2,
        }
    }

    /// Cells per font pixel horizontally (and, except at the 6-row
    /// tier, vertically).
    fn cell_scale(self) -> u16 {
        match self {
            Tier::Rows24 => 2,
            _ => 1,
        }
    }
}

/// Width of `text` in font pixels (glyph widths plus the gaps).
fn font_pixels(text: &str) -> u16 {
    text.chars()
        .filter_map(glyph)
        .map(|(_, width)| width + GLYPH_GAP)
        .sum::<u16>()
        .saturating_sub(GLYPH_GAP)
}

/// Width and height, in cells, of `text` at `tier`.
fn measure(text: &str, tier: Tier) -> (u16, u16) {
    (font_pixels(text) * tier.cell_scale(), tier.rows())
}

/// Whether `text` at `tier` fits on a `w` × `h` terminal with the
/// margin on every side.
fn fits(text: &str, tier: Tier, w: u16, h: u16) -> bool {
    let (width, height) = measure(text, tier);
    width + 2 * MARGIN <= w && height + 2 * MARGIN <= h
}

// ─────────────────────────────────────────────────────────────────────────────
// Pure layout + brightness (unit-tested without a terminal)
// ─────────────────────────────────────────────────────────────────────────────

/// What and where to paint for one frame. A `tier` of `None` means
/// the plain one-line text one row high.
#[derive(Clone, Copy, Debug)]
struct Layout {
    text: &'static str,
    /// Glyph (relative to `text`) that carries the brand purple.
    accent: usize,
    tier: Option<Tier>,
    /// Leftmost column and topmost row of the shape on the terminal.
    /// The extent follows from `measure(text, tier)`.
    x: u16,
    y: u16,
}

impl Layout {
    fn centered(text: &'static str, accent: usize, tier: Tier, w: u16, h: u16) -> Self {
        let (width, height) = measure(text, tier);
        Self {
            text,
            accent,
            tier: Some(tier),
            x: w.saturating_sub(width) / 2,
            y: h.saturating_sub(height) / 2,
        }
    }
}

/// Center the ident on a `w` × `h` terminal at the largest size that
/// fits: the wordmark at 24, 12 or 6 rows, else the compact mark at
/// 24, 12 or 6 rows, else a plain one-line text. Total for every
/// input, including zero.
fn layout(w: u16, h: u16) -> Layout {
    for &tier in &TIERS {
        if fits(WORDMARK, tier, w, h) {
            return Layout::centered(WORDMARK, WORDMARK_ACCENT, tier, w, h);
        }
    }
    for &tier in &TIERS {
        if fits(COMPACT_MARK, tier, w, h) {
            return Layout::centered(COMPACT_MARK, COMPACT_ACCENT, tier, w, h);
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
        tier: None,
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

    // Plain one-line fallback: the terminal cannot hold the 6-row
    // compact mark.
    if lay.tier.is_none() {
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

    let mut pen = lay.x;
    for (i, ch) in lay.text.chars().enumerate() {
        let Some((bitmap, glyph_width)) = glyph(ch) else {
            continue;
        };
        let fg = color_of(i == lay.accent);
        match lay.tier {
            // 6 rows: two font rows share one cell. Both lit paints
            // the full block, one lit paints its half. The two font
            // rows of a cell always belong to one glyph, so one
            // foreground color per cell is exact.
            Some(Tier::Rows6) => {
                for cell_row in 0..GLYPH_ROWS / 2 {
                    let top = bitmap[(2 * cell_row) as usize].as_bytes();
                    let bottom = bitmap[(2 * cell_row + 1) as usize].as_bytes();
                    for col in 0..glyph_width as usize {
                        let ch = match (top[col] == b'#', bottom[col] == b'#') {
                            (true, true) => BLOCK,
                            (true, false) => HALF_TOP,
                            (false, true) => HALF_BOTTOM,
                            (false, false) => continue,
                        };
                        let x = pen + col as u16;
                        let y = lay.y + cell_row;
                        if x < w && y < h {
                            frame.set_force(
                                x,
                                y,
                                Cell {
                                    ch,
                                    fg,
                                    bg,
                                    bold: false,
                                },
                            );
                        }
                    }
                }
            }
            // 12 and 24 rows: one full block per font pixel, `scale`
            // cells on a side.
            Some(tier) => {
                let scale = tier.cell_scale();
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
            }
            None => unreachable!("the plain-line path returned above"),
        }
        pen += (glyph_width + GLYPH_GAP) * lay.tier.map_or(1, Tier::cell_scale);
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
