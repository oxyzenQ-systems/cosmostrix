// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! oQs intro style tests (wordmark, centering, brightness curve,
//! colors). Included from `oqs.rs` via `#[path = "oqs_tests.rs"]`.

use super::*;
use crossterm::style::Color;

#[test]
fn wordmark_is_ascii_with_one_capital_q() {
    assert!(WORDMARK.is_ascii(), "every glyph must be one cell wide");
    assert!(COMPACT_MARK.is_ascii());
    assert_eq!(WORDMARK, "oxyzenQ-systems");
    assert_eq!(WORDMARK.chars().count(), 15);
    assert_eq!(WORDMARK.matches('Q').count(), 1);
    // The accent follows the glyph: o-x-y-z-e-n-Q puts the Q at column 6.
    assert_eq!(WORDMARK_ACCENT, 6);
    assert_eq!(COMPACT_ACCENT, 1);
}

#[test]
fn accent_is_the_brand_purple() {
    // Spec: #a855f7 = RGB(168, 85, 247), the engine's brand constant.
    assert_eq!(LOGO_COLOR_RGB, (168, 85, 247));
}

#[test]
fn layout_is_centered_on_every_terminal_size() {
    for w in 10..=300u16 {
        for h in 5..=100u16 {
            let lay = layout(w, h);
            let len = lay.text.chars().count() as u16;
            assert_eq!(lay.y, h / 2, "row on {w}x{h}");
            assert!(lay.x + len <= w, "text must fit on {w}x{h}");
            let right = w - lay.x - len;
            assert!(
                lay.x.abs_diff(right) <= 1,
                "margins must balance on {w}x{h}"
            );
            let expected = if w >= 19 { WORDMARK } else { COMPACT_MARK };
            assert_eq!(lay.text, expected, "text choice on {w}x{h}");
        }
    }
    // Spot checks: 80 columns puts a 16-cell wordmark at column 32.
    let lay = layout(80, 24);
    assert_eq!((lay.x, lay.y), (32, 12));
    // The smallest playable terminal shows the compact mark, centered.
    let tiny = layout(10, 5);
    assert_eq!((tiny.text, tiny.x, tiny.y), (COMPACT_MARK, 3, 2));
    // Zero-size input is total: no panic, text clipped by the painter.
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
fn paint_colors_the_capital_q_purple_and_the_rest_white() {
    let (w, h) = (80, 24);
    let mut frame = Frame::new(w, h, None);
    paint_wordmark(&mut frame, w, h, 1.0, None, (0, 0, 0));
    let lay = layout(w, h);
    for (i, ch) in lay.text.chars().enumerate() {
        let cell = frame.get(lay.x + i as u16, lay.y).expect("wordmark cell");
        assert_eq!(cell.ch, ch);
        let expected = if i == lay.accent {
            LOGO_COLOR_RGB
        } else {
            WHITE_RGB
        };
        assert_eq!(
            cell.fg,
            Some(Color::Rgb {
                r: expected.0,
                g: expected.1,
                b: expected.2
            }),
            "glyph {ch} at column {i}"
        );
        assert!(!cell.bold);
    }
    assert_eq!(
        frame.get(lay.x + lay.accent as u16, lay.y).map(|c| c.ch),
        Some('Q')
    );
    // Cells off the wordmark row stay blank.
    assert_eq!(frame.get(lay.x, 0).map(|c| c.ch), Some(' '));
    assert_eq!(frame.get(lay.x, h - 1).map(|c| c.ch), Some(' '));
}

#[test]
fn paint_at_zero_brightness_writes_nothing() {
    let (w, h) = (80, 24);
    let mut frame = Frame::new(w, h, None);
    paint_wordmark(&mut frame, w, h, 0.0, None, (0, 0, 0));
    let lay = layout(w, h);
    assert_eq!(frame.get(lay.x, lay.y).map(|c| c.ch), Some(' '));
}

#[test]
fn mid_fade_lands_between_background_and_target() {
    let (w, h) = (80, 24);
    let mut frame = Frame::new(w, h, None);
    paint_wordmark(&mut frame, w, h, 0.5, None, (0, 0, 0));
    let lay = layout(w, h);
    for i in [0usize, lay.accent] {
        let Some(Color::Rgb { r, g, b }) = frame.get(lay.x + i as u16, lay.y).unwrap().fg else {
            panic!("mid-fade glyph must carry an RGB color");
        };
        assert!(
            r > 0 && r < 255 && g > 0 && g < 255 && b > 0 && b < 255,
            "glyph {i}: {r},{g},{b}"
        );
    }
}

#[test]
fn paint_clips_safely_on_a_zero_size_terminal() {
    // The dispatcher never passes a zero size; the painter stays total.
    let mut frame = Frame::new(1, 1, None);
    paint_wordmark(&mut frame, 0, 0, 1.0, None, (0, 0, 0));
    assert_eq!(frame.get(0, 0).map(|c| c.ch), Some(' '));
}
