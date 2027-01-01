// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! oQs intro style tests (font, 6/12/24-row size tiers, half-block
//! rendering, centering, brightness curve, colors). Included from
//! `oqs.rs` via `#[path = "oqs_tests.rs"]`.

use super::*;
use crossterm::style::Color;

/// Lit font pixels of a glyph.
fn ink(bitmap: &Bitmap) -> usize {
    bitmap
        .iter()
        .map(|row| row.bytes().filter(|b| *b == b'#').count())
        .sum()
}

fn rgb_of(cell: &Cell) -> (u8, u8, u8) {
    match cell.fg {
        Some(Color::Rgb { r, g, b }) => (r, g, b),
        other => panic!("expected an RGB color, got {other:?}"),
    }
}

/// The block-family glyphs the ident paints (the 6-row tier uses the
/// half-blocks).
fn is_block(ch: char) -> bool {
    matches!(ch, '█' | '▀' | '▄')
}

/// Width and height of a layout's shape in cells.
fn extent(lay: &Layout) -> (u16, u16) {
    match lay.tier {
        None => (lay.text.chars().count() as u16, 1),
        Some(tier) => measure(lay.text, tier),
    }
}

/// Count the block-family cells by color and check that every one sits
/// inside the layout box.
fn census(frame: &Frame, lay: &Layout) -> (usize, usize) {
    let (mut purple, mut white) = (0, 0);
    let (width, height) = extent(lay);
    for y in 0..frame.height {
        for x in 0..frame.width {
            let Some(cell) = frame.get(x, y) else {
                continue;
            };
            if !is_block(cell.ch) {
                continue;
            }
            assert!(
                x >= lay.x && x < lay.x + width && y >= lay.y && y < lay.y + height,
                "block outside the layout box at ({x}, {y})"
            );
            if rgb_of(cell) == LOGO_COLOR_RGB {
                purple += 1;
            } else {
                assert_eq!(rgb_of(cell), WHITE_RGB, "non-accent block at ({x}, {y})");
                white += 1;
            }
        }
    }
    (purple, white)
}

#[test]
fn wordmark_is_ascii_with_one_capital_q() {
    assert!(WORDMARK.is_ascii(), "every glyph is a font glyph");
    assert!(COMPACT_MARK.is_ascii());
    assert_eq!(WORDMARK, "oxyzenQ-systems");
    assert_eq!(WORDMARK.chars().count(), 15);
    assert_eq!(WORDMARK.matches('Q').count(), 1);
    // The accent follows the glyph: o-x-y-z-e-n-Q puts the Q at index 6.
    assert_eq!(WORDMARK_ACCENT, 6);
    assert_eq!(COMPACT_ACCENT, 1);
}

#[test]
fn accent_is_the_brand_purple() {
    // Spec: #a855f7 = RGB(168, 85, 247), the engine's brand constant.
    assert_eq!(LOGO_COLOR_RGB, (168, 85, 247));
}

#[test]
fn glyphs_are_well_formed() {
    for ch in WORDMARK.chars().chain(COMPACT_MARK.chars()) {
        let (bitmap, width) = glyph(ch).unwrap_or_else(|| panic!("no glyph for {ch}"));
        assert_eq!(bitmap.len(), GLYPH_ROWS as usize, "{ch}: twelve rows");
        for row in bitmap {
            assert_eq!(
                row.len(),
                width as usize,
                "{ch}: every row as wide as the glyph"
            );
            assert!(
                row.bytes().all(|b| b == b'#' || b == b'.'),
                "{ch}: only ink and empty"
            );
        }
        assert!(ink(bitmap) > 0, "{ch}: some ink");
    }
    assert!(
        glyph('a').is_none(),
        "the font carries the wordmark glyphs only"
    );
}

#[test]
fn glyphs_share_one_baseline_and_x_height() {
    // Lowercase letters without a descender sit on rows 3..=9: ink
    // there, none above row 3 and none below the baseline.
    for ch in "oxzensm".chars() {
        let (bitmap, _) = glyph(ch).unwrap();
        for (row, line) in bitmap.iter().enumerate() {
            let lit = line.contains('#');
            assert_eq!(lit, (3..=9).contains(&row), "{ch}: row {row}");
        }
    }
    // t rises one row higher; y descends two rows; Q is a capital.
    assert!(G_T[2].contains('#') && !G_T[1].contains('#'));
    assert!(G_Y[11].contains('#') && !G_Y[2].contains('#'));
    assert!(G_Q[0].contains('#') && G_Q[11].chars().all(|c| c == '.'));
    // The hyphen sits in the middle of the x-height.
    assert!(G_HYPHEN[6].contains('#') && !G_HYPHEN[5].contains('#'));
}

#[test]
fn measure_matches_the_hand_arithmetic() {
    // Twelve seven-wide glyphs, a three-wide hyphen, a five-wide t and
    // a ten-wide m, plus fourteen one-column gaps: 116 font pixels.
    // The 6- and 12-row tiers keep one column per font pixel; the
    // 24-row tier doubles both axes.
    assert_eq!(measure(WORDMARK, Tier::Rows6), (116, 6));
    assert_eq!(measure(WORDMARK, Tier::Rows12), (116, 12));
    assert_eq!(measure(WORDMARK, Tier::Rows24), (232, 24));
    assert_eq!(measure(COMPACT_MARK, Tier::Rows6), (23, 6));
    assert_eq!(measure(COMPACT_MARK, Tier::Rows12), (23, 12));
    assert_eq!(measure(COMPACT_MARK, Tier::Rows24), (46, 24));
    // The tier ladder is exactly the owner's spec: 6, 12, 24.
    assert_eq!(TIERS.map(Tier::rows), [24, 12, 6]);
}

#[test]
fn size_tiers_follow_the_terminal() {
    // 80x24: the wordmark needs 120 columns at every tier, so the
    // compact mark plays at 12 rows, centered.
    let lay = layout(80, 24);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, Some(Tier::Rows12)));
    assert_eq!((lay.x, lay.y), (28, 6));
    // 120x30: the wordmark at 12 rows fits exactly with its margin.
    let lay = layout(120, 30);
    assert_eq!((lay.text, lay.tier), (WORDMARK, Some(Tier::Rows12)));
    assert_eq!((lay.x, lay.y, extent(&lay)), (2, 9, (116, 12)));
    // 240x32: 24-row letters.
    let lay = layout(240, 32);
    assert_eq!((lay.text, lay.tier), (WORDMARK, Some(Tier::Rows24)));
    assert_eq!((lay.x, lay.y, extent(&lay)), (4, 4, (232, 24)));
    // 480x60: still 24 rows — the ladder caps there by design.
    let lay = layout(480, 60);
    assert_eq!((lay.text, lay.tier), (WORDMARK, Some(Tier::Rows24)));
    assert_eq!((lay.x, lay.y, extent(&lay)), (124, 18, (232, 24)));
    // 100x56: too narrow for the wordmark at any tier; the compact
    // mark plays at 24 rows.
    let lay = layout(100, 56);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, Some(Tier::Rows24)));
    assert_eq!((lay.x, lay.y), (27, 16));
    // 120x12: too short for the 12-row wordmark; 6 rows play.
    let lay = layout(120, 12);
    assert_eq!((lay.text, lay.tier), (WORDMARK, Some(Tier::Rows6)));
    assert_eq!((lay.x, lay.y), (2, 3));
    // 61x13 and 40x12: the 6-row compact mark.
    let lay = layout(61, 13);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, Some(Tier::Rows6)));
    assert_eq!((lay.x, lay.y), (19, 3));
    let lay = layout(40, 12);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, Some(Tier::Rows6)));
    assert_eq!((lay.x, lay.y), (8, 3));
    // 10x5: too small for the 6-row compact mark; the plain one-line
    // compact mark.
    let lay = layout(10, 5);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, None));
    assert_eq!((lay.x, lay.y), (3, 2));
}

#[test]
fn every_terminal_size_gets_the_largest_fitting_shape() {
    for w in 10..=300u16 {
        for h in 5..=70u16 {
            let lay = layout(w, h);
            let (width, height) = extent(&lay);
            assert!(
                lay.x + width <= w && lay.y + height <= h,
                "shape must fit on {w}x{h}: {lay:?}",
            );
            let right = w - lay.x - width;
            assert!(
                lay.x.abs_diff(right) <= 1,
                "margins must balance on {w}x{h}"
            );
            // Largest tier: no larger tier fits the chosen text.
            if let Some(chosen) = lay.tier {
                for &tier in &TIERS {
                    if tier.rows() > chosen.rows() {
                        assert!(!fits(lay.text, tier, w, h), "{w}x{h}: {tier:?} would fit");
                    }
                }
            }
            // The wordmark is left out only when it fits at no tier;
            // the one-line fallback only when no pixel tier fits.
            if lay.text == COMPACT_MARK {
                for &tier in &TIERS {
                    assert!(!fits(WORDMARK, tier, w, h), "{w}x{h}: the wordmark fits");
                }
                if lay.tier.is_none() {
                    for &tier in &TIERS {
                        assert!(
                            !fits(COMPACT_MARK, tier, w, h),
                            "{w}x{h}: a pixel tier fits"
                        );
                    }
                }
            }
        }
    }
    // Zero-size input is total: no panic.
    let zero = layout(0, 0);
    assert_eq!((zero.x, zero.y), (0, 0));
}

#[test]
fn brightness_curve_is_symmetric_bounded_and_monotonic() {
    assert_eq!(brightness(0), 0.0);
    assert_eq!(brightness(FADE_IN_END_MS), 1.0);
    assert_eq!(brightness(HOLD_END_MS), 1.0);
    assert_eq!(brightness(FADE_OUT_END_MS), 0.0);
    assert_eq!(brightness(u64::MAX), 0.0);
    assert_eq!(
        FADE_OUT_END_MS - HOLD_END_MS,
        FADE_IN_END_MS,
        "the two fades must have equal length"
    );

    let mut prev = 0.0f32;
    for ms in 0..=FADE_OUT_END_MS {
        let b = brightness(ms);
        assert!((0.0..=1.0).contains(&b), "range at {ms} ms");
        if ms <= HOLD_END_MS {
            assert!(b + 1e-6 >= prev, "fade-in must not dip at {ms} ms");
        } else {
            assert!(b <= prev + 1e-6, "fade-out must not rise at {ms} ms");
        }
        let mirror = brightness(FADE_OUT_END_MS - ms);
        assert!(
            (b - mirror).abs() < 1e-6,
            "curve must be symmetric at {ms} ms"
        );
        prev = b;
    }
    // Mid-fade is strictly between the endpoints (a real fade, not a cut).
    let half = brightness(FADE_IN_END_MS / 2);
    assert!(
        half > 0.4 && half < 0.6,
        "smoothstep midpoint is 0.5: {half}"
    );
}

#[test]
fn paint_fills_each_font_pixel_with_the_accent_on_q() {
    let total: usize = WORDMARK.chars().map(|ch| ink(glyph(ch).unwrap().0)).sum();
    let q_ink = ink(&G_Q);

    // 120x30: the wordmark at one cell per font pixel.
    let (w, h) = (120, 30);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    assert_eq!(lay.tier, Some(Tier::Rows12));
    paint_shape(&mut frame, w, h, &lay, 1.0, None, (0, 0, 0));
    assert_eq!(census(&frame, &lay), (q_ink, total - q_ink));

    // 240x32: a 2x2 block of cells per font pixel.
    let (w, h) = (240, 32);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    assert_eq!(lay.tier, Some(Tier::Rows24));
    paint_shape(&mut frame, w, h, &lay, 1.0, None, (0, 0, 0));
    assert_eq!(census(&frame, &lay), (q_ink * 4, (total - q_ink) * 4));

    // 80x24: the compact mark at one cell per font pixel.
    let (w, h) = (80, 24);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, Some(Tier::Rows12)));
    paint_shape(&mut frame, w, h, &lay, 1.0, None, (0, 0, 0));
    let compact_total: usize = COMPACT_MARK
        .chars()
        .map(|ch| ink(glyph(ch).unwrap().0))
        .sum();
    assert_eq!(census(&frame, &lay), (q_ink, compact_total - q_ink));
}

/// The exact (column, row, character, is-accent) cell set the 6-row
/// tier must paint: two font rows per cell, mapped onto the
/// block-family glyphs.
fn half_block_reference(lay: &Layout) -> std::collections::HashSet<(u16, u16, char, bool)> {
    let mut want = std::collections::HashSet::new();
    let mut pen = lay.x;
    for (i, ch) in lay.text.chars().enumerate() {
        let (bitmap, width) = glyph(ch).unwrap();
        let is_accent = i == lay.accent;
        for cell_row in 0..GLYPH_ROWS / 2 {
            let top = bitmap[(2 * cell_row) as usize].as_bytes();
            let bottom = bitmap[(2 * cell_row + 1) as usize].as_bytes();
            for col in 0..width as usize {
                let cell = match (top[col] == b'#', bottom[col] == b'#') {
                    (true, true) => BLOCK,
                    (true, false) => HALF_TOP,
                    (false, true) => HALF_BOTTOM,
                    (false, false) => continue,
                };
                want.insert((pen + col as u16, lay.y + cell_row, cell, is_accent));
            }
        }
        pen += width + GLYPH_GAP;
    }
    want
}

#[test]
fn half_block_tier_paints_two_font_rows_per_cell() {
    // The wordmark at 6 rows on a short 120-column terminal.
    let (w, h) = (120, 12);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    assert_eq!((lay.text, lay.tier), (WORDMARK, Some(Tier::Rows6)));
    paint_shape(&mut frame, w, h, &lay, 1.0, None, (0, 0, 0));
    let want = half_block_reference(&lay);
    assert!(want.len() > 200, "the reference must cover the wordmark");
    for &(x, y, cell, is_accent) in &want {
        let got = frame
            .get(x, y)
            .unwrap_or_else(|| panic!("wordmark cell ({x}, {y})"));
        assert_eq!(got.ch, cell, "cell ({x}, {y})");
        let expected = if is_accent { LOGO_COLOR_RGB } else { WHITE_RGB };
        assert_eq!(rgb_of(got), expected, "cell ({x}, {y})");
    }
    // Nothing outside the reference: every block-family cell in the
    // frame was expected, with the exact same character.
    let (width, height) = extent(&lay);
    for y in 0..frame.height {
        for x in 0..frame.width {
            let Some(got) = frame.get(x, y) else {
                continue;
            };
            if !is_block(got.ch) {
                continue;
            }
            assert!(
                x >= lay.x && x < lay.x + width && y >= lay.y && y < lay.y + height,
                "stray block at ({x}, {y})"
            );
            let key = (x, y, got.ch, rgb_of(got) == LOGO_COLOR_RGB);
            assert!(
                want.contains(&key),
                "unexpected cell ({x}, {y}, {}, {})",
                got.ch,
                rgb_of(got) == LOGO_COLOR_RGB
            );
        }
    }

    // The compact mark at 6 rows.
    let (w, h) = (61, 13);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    assert_eq!((lay.text, lay.tier), (COMPACT_MARK, Some(Tier::Rows6)));
    paint_shape(&mut frame, w, h, &lay, 1.0, None, (0, 0, 0));
    let want = half_block_reference(&lay);
    for &(x, y, cell, is_accent) in &want {
        let got = frame
            .get(x, y)
            .unwrap_or_else(|| panic!("compact cell ({x}, {y})"));
        assert_eq!(got.ch, cell, "compact cell ({x}, {y})");
        let expected = if is_accent { LOGO_COLOR_RGB } else { WHITE_RGB };
        assert_eq!(rgb_of(got), expected, "compact cell ({x}, {y})");
    }
    // The half-blocks really appear (the mapping is exercised, not
    // just the full block).
    let chars: std::collections::HashSet<char> = want.iter().map(|&(_, _, c, _)| c).collect();
    assert!(
        chars.contains(&HALF_TOP) && chars.contains(&HALF_BOTTOM) && chars.contains(&BLOCK),
        "all three block glyphs must appear: {chars:?}"
    );
}

#[test]
fn plain_line_paint_colors_the_q_purple_and_the_rest_white() {
    // 25x8: too small for the 6-row compact mark (it needs 27 columns
    // and 10 rows), so the one-line wordmark plays.
    let (w, h) = (25, 8);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    assert_eq!((lay.text, lay.tier), (WORDMARK, None));
    assert_eq!((lay.x, lay.y), (5, 4));
    paint_shape(&mut frame, w, h, &lay, 1.0, None, (0, 0, 0));
    for (i, ch) in WORDMARK.chars().enumerate() {
        let cell = frame.get(lay.x + i as u16, lay.y).expect("wordmark cell");
        assert_eq!(cell.ch, ch);
        let expected = if i == lay.accent {
            LOGO_COLOR_RGB
        } else {
            WHITE_RGB
        };
        assert_eq!(rgb_of(cell), expected, "glyph {ch} at column {i}");
        assert!(!cell.bold);
    }
    // Cells off the text row stay blank.
    assert_eq!(frame.get(lay.x, 0).map(|c| c.ch), Some(' '));
}

#[test]
fn paint_at_zero_brightness_writes_nothing() {
    let (w, h) = (120, 30);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    paint_shape(&mut frame, w, h, &lay, 0.0, None, (0, 0, 0));
    assert_eq!(census(&frame, &lay), (0, 0));
}

#[test]
fn mid_fade_lands_between_background_and_target() {
    let (w, h) = (120, 30);
    let mut frame = Frame::new(w, h, None);
    let lay = layout(w, h);
    paint_shape(&mut frame, w, h, &lay, 0.5, None, (0, 0, 0));
    let mut seen = 0;
    let (width, height) = extent(&lay);
    for y in lay.y..lay.y + height {
        for x in lay.x..lay.x + width {
            let Some(cell) = frame.get(x, y) else {
                continue;
            };
            if !is_block(cell.ch) {
                continue;
            }
            seen += 1;
            let (r, g, b) = rgb_of(cell);
            assert!(
                r > 0 && r < 255 && g > 0 && g < 255 && b > 0 && b < 255,
                "({x}, {y})"
            );
        }
    }
    assert!(seen > 100, "the mid-fade frame must be lit");
}

#[test]
fn paint_clips_safely_on_a_zero_size_terminal() {
    // The dispatcher never passes a zero size; the painter stays total.
    let mut frame = Frame::new(1, 1, None);
    paint_shape(&mut frame, 0, 0, &layout(0, 0), 1.0, None, (0, 0, 0));
    assert_eq!(frame.get(0, 0).map(|c| c.ch), Some(' '));
}
