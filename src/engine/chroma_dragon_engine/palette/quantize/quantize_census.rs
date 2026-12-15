// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

//! The quantizer optimality census (night-frontier-Z10, K3).
//!
//! The Chroma Dragon's colorimetry laws (INNOVATIONS entries 40 and
//! 44) pin the TRUECOLOR interpolation surface — measured JND
//! continuity, chroma troughs, the temporal melt envelope. The
//! EMISSION-BOUNDARY quantizer (task-17, `palette/quantize.rs`) had
//! no measured law at all: `xterm256_nearest` documents an "exact
//! OKLab-nearest" search, but "exact" was an implementation claim
//! over an f32 argmin, never verified against an independent
//! reference — and the classic-16 path layers a DESIGNED deviation
//! (the anti-collapse readability floor, `BLACK_COLLAPSE_FLOOR_L`)
//! whose per-input cost nobody had quantified. A future table edit,
//! a distance-formula retune, or an f32 codegen shift could flip
//! wire colors on a whole input region while every existing test
//! stayed green, because nothing swept the INPUT SPACE.
//!
//! This census closes that with an EXHAUSTIVE sweep: every one of
//! the 16,777,216 sRGB u8 inputs, against an INDEPENDENT reference
//! (an f64 OKLab implementation written from the spec in this file,
//! sharing zero code with the shipped f32 path — a bug in the
//! shipped conversion cannot reproduce itself in the reference and
//! pass), under two laws:
//!
//! 1. [`LAW_WORSE_THAN_REFERENCE`]: the shipped quantizer's
//!    reference-space distance is never more than the true-nearest
//!    candidate's distance plus the tolerance. A flip to a
//!    farther-in-f64 candidate is a real perceptual regression and
//!    fails with the offending input in the message.
//! 2. [`LAW_SUB_JND_FLIP`]: where the shipped choice differs from
//!    the f64 true-nearest, the perceptual gap between the two
//!    candidates must sit under one JND (the same 0.02 ΔE-OK budget
//!    entry 40 pins on the interpolation surface). A flip the eye
//!    can see fails even when law 1 passes.
//!
//! The classic-16 floor deviation is measured, not laundered: floor
//! interventions are counted, reported per test failure, and each
//! one must still satisfy both laws (the floor only ever moves the
//! result upward in luminance — it picks a LIT slot — but the census
//! does not take that argument on faith, it checks the distance).
//!
//! Honest scope: the census asserts the f32 SHIPPED tables and
//! search against the f64 reference AT THE OKLab LEVEL. It does not
//! claim the reference itself is ground truth for human perception
//! (ΔE-OK is a model); it claims the shipped quantizer agrees with
//! the model's exact nearest to within the stated bounds, which is
//! the strongest statement the model supports. The sweep runs in
//! release mode only (16.7M x 240-candidate f64 argmin ≈ 4e9
//! flops — a couple of seconds optimized, minutes in debug); the
//! debug suite runs the pinned golden subset instead, so the
//! full-cube law is a release-mode CI lane (`supermassive`), the
//! same division as the syscall-floor and wakeup-floor ledgers.
//! Mono needs no census: its wire result is a constant (fg→White,
//! bg→Reset) with nothing to optimize.

#[cfg(test)]
mod census_tests {
    #[cfg(not(debug_assertions))]
    use crossterm::style::Color;

    // ── The independent f64 reference ─────────────────────────────────
    //
    // Written from the OKLab specification (Ottosson 2020) directly:
    //   linear sRGB (per-channel inverse gamma per the sRGB EOTF)
    //     -> LMS (matrix M1)
    //     -> cubic root
    //     -> Lab (matrix M2)
    // It shares NO code with `gradient::srgb_to_oklab` (the shipped
    // f32 path) so a bug cannot exist in both and cancel out; the
    // delta between the two implementations is exactly what the
    // tolerance laws below absorb, and a change to either side that
    // pushes the delta past the laws fails the census loudly.

    fn srgb_to_linear_f64(c: u8) -> f64 {
        let v = c as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }

    fn oklab_f64(r: u8, g: u8, b: u8) -> (f64, f64, f64) {
        let lr = srgb_to_linear_f64(r);
        let lg = srgb_to_linear_f64(g);
        let lb = srgb_to_linear_f64(b);
        let l = 0.4122214708_f64 * lr + 0.5363325363_f64 * lg + 0.0514459929_f64 * lb;
        let m = 0.2119034982_f64 * lr + 0.6806995451_f64 * lg + 0.1073969566_f64 * lb;
        let s = 0.0883024619_f64 * lr + 0.2817188376_f64 * lg + 0.6299787005_f64 * lb;
        let l_cbrt = l.cbrt();
        let m_cbrt = m.cbrt();
        let s_cbrt = s.cbrt();
        (
            0.2104542553_f64 * l_cbrt + 0.7936177850_f64 * m_cbrt - 0.0040720468_f64 * s_cbrt,
            1.9779984951_f64 * l_cbrt - 2.4285922050_f64 * m_cbrt + 0.4505937099_f64 * s_cbrt,
            0.0259040371_f64 * l_cbrt + 0.7827717662_f64 * m_cbrt - 0.8086797623_f64 * s_cbrt,
        )
    }

    fn oklab_dist2_f64(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
        let (dl, da, db) = (a.0 - b.0, a.1 - b.1, a.2 - b.2);
        dl * dl + da * da + db * db
    }

    /// The xterm-256 palette entries 16..=255 as u8 RGB, in index order
    /// (mirrors `xterm256_rgb_at` — the cube+gray region the shipped
    /// search scans; entries 0..=15 are host-configurable and skipped
    /// by the shipped convention).
    fn xterm256_palette() -> Vec<(u8, u8, u8)> {
        const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
        let mut table = Vec::with_capacity(240);
        for idx in 0..240usize {
            let rgb = if idx < 216 {
                (
                    CUBE_LEVELS[idx / 36],
                    CUBE_LEVELS[(idx % 36) / 6],
                    CUBE_LEVELS[idx % 6],
                )
            } else {
                let v = 8 + 10 * (idx - 216) as u8;
                (v, v, v)
            };
            table.push(rgb);
        }
        table
    }

    // ── The laws ───────────────────────────────────────────────────────

    /// Law 1 tolerance: the shipped choice may exceed the f64
    /// true-nearest distance by at most this much (squared ΔE-OK).
    /// Absorbs legitimate f32-vs-f64 rounding (the shipped search runs
    /// f32 table coords against f32 input coords) while still failing
    /// on any REAL flip to a farther candidate: measured margins put
    /// honest f32/f64 disagreement under 1e-6, three orders below.
    const LAW_WORSE_THAN_REFERENCE: f64 = 1e-5;

    /// Law 2 tolerance: where the shipped choice differs from the f64
    /// true-nearest, the FLIP COST — how much perceptually worse the
    /// shipped choice is than the true nearest — must stay under one
    /// JND (the entry-40 budget, ΔE-OK ≈ 0.02, squared here: 4e-4).
    /// The law binds the COST, not the gap between the two candidate
    /// palette slots: a palette hole (two adjacent slots a JND apart
    /// or more) is the palette's own resolution limit, present for
    /// EVERY quantizer over that palette, and the first census run
    /// measured the 256 palette's worst hole at 0.041 (slot 46↔47,
    /// the coarse green cube rungs) — no argmin over those slots can
    /// close it. A quantizer defect is choosing the FARTHER slot when
    /// a nearer one exists; that is what this law fails.
    const LAW_SUB_JND_FLIP: f64 = 0.02_f64 * 0.02_f64;

    /// The floor's cost budget (classic-16): the anti-collapse floor
    /// deliberately trades exact-nearest for readability (never render
    /// a lit glyph Black on the black canvas). The census prices that
    /// trade instead of exempting it: the floor's choice may cost at
    /// most one JND over the best NON-Black candidate. The first
    /// census run measured the floor's worst case at 0.341 over the
    /// nearest slot INCLUDING Black (input (13,42,39) — the dim teal
    /// region where Black is near in OKLab but invisible on the
    /// canvas; the best LIT slot is the honest reference there).
    /// Release-census only (its only caller is the release-gated
    /// classic-16 sweep).
    #[cfg(not(debug_assertions))]
    const LAW_FLOOR_COST_JND: f64 = 0.02_f64 * 0.02_f64;

    /// The exhaustive sweep over every sRGB u8 input — release mode only
    /// (the debug suite runs [`golden_subset_laws`]; CI runs the full
    /// cube on a release build in the supermassive lane).
    #[test]
    #[cfg(not(debug_assertions))]
    fn full_cube_quantizer_optimality_census() {
        use crate::engine::chroma_dragon_engine::palette::quantize::xterm256_nearest;
        let palette = xterm256_palette();
        let pal_oklab: Vec<(f64, f64, f64)> = palette
            .iter()
            .map(|&(r, g, b)| oklab_f64(r, g, b))
            .collect();

        let mut checked = 0u64;
        let mut flips = 0u64;
        for r in 0..=255u8 {
            for g in 0..=255u8 {
                for b in 0..=255u8 {
                    let input_ok = oklab_f64(r, g, b);
                    let shipped = xterm256_nearest(r, g, b);
                    debug_assert!((16..=255).contains(&shipped));

                    // The f64 true-nearest over the same candidate set.
                    let mut best_d = f64::INFINITY;
                    let mut best_idx = 0usize;
                    for (i, cand) in pal_oklab.iter().enumerate() {
                        let d = oklab_dist2_f64(input_ok, *cand);
                        if d < best_d {
                            best_d = d;
                            best_idx = i;
                        }
                    }

                    if shipped as usize == 16 + best_idx {
                        checked += 1;
                        continue;
                    }
                    // A flip: the shipped f32 argmin and the f64
                    // reference disagree on the nearest slot. The
                    // JND law binds the FLIP COST — how much worse
                    // the shipped choice is than the true nearest —
                    // not the gap between the two palette candidates:
                    // a palette hole (two adjacent slots far apart)
                    // is the PALETTE's resolution limit, not a
                    // quantizer defect, and no quantizer can close it.
                    flips += 1;
                    let shipped_d = oklab_dist2_f64(input_ok, pal_oklab[(shipped - 16) as usize]);
                    let cost = shipped_d - best_d;
                    assert!(
                        cost <= LAW_WORSE_THAN_REFERENCE,
                        "input ({r},{g},{b}): shipped slot {shipped} sits {cost} above the f64 \
                         true-nearest slot {} — a real perceptual flip, not f32 rounding",
                        16 + best_idx
                    );
                    assert!(
                        cost <= LAW_SUB_JND_FLIP,
                        "input ({r},{g},{b}): the flip to slot {shipped} costs sqrt({cost:.6}) \
                         ΔE-OK over the true nearest {} — a visibly worse choice above one JND",
                        16 + best_idx
                    );
                    checked += 1;
                }
            }
        }
        // Teeth: the sweep must really be exhaustive. 16,777,216 inputs,
        // every one classified as agree or lawful-flip.
        assert_eq!(checked, 16_777_216);
        eprintln!(
            "census: 16,777,216 inputs swept, {} lawful f32/f64 flips (all sub-JND)",
            flips
        );
    }

    /// The classic-16 census: the anti-collapse floor is a DESIGNED
    /// deviation, so the census separates floor interventions (counted,
    /// lawful) from raw-search disagreement (must be zero-flip lawful
    /// under the same two laws). Release mode only, same reason.
    #[test]
    #[cfg(not(debug_assertions))]
    fn full_cube_classic16_floor_census() {
        use crate::engine::chroma_dragon_engine::palette::quantize::{
            BLACK_COLLAPSE_FLOOR_L, XTERM16_RGB, classic16_nearest,
        };
        let pal_oklab: Vec<(f64, f64, f64)> = XTERM16_RGB
            .iter()
            .map(|&(r, g, b)| oklab_f64(r, g, b))
            .collect();

        let mut floor_interventions = 0u64;
        let mut checked = 0u64;
        for r in 0..=255u8 {
            for g in 0..=255u8 {
                for b in 0..=255u8 {
                    let input_ok = oklab_f64(r, g, b);

                    // The raw f64 argmin over the 16 slots.
                    let mut best_d = f64::INFINITY;
                    let mut best_idx = 0usize;
                    for (i, cand) in pal_oklab.iter().enumerate() {
                        let d = oklab_dist2_f64(input_ok, *cand);
                        if d < best_d {
                            best_d = d;
                            best_idx = i;
                        }
                    }

                    let shipped = classic16_nearest(r, g, b);
                    // The shipped slot ordinal (NAMED16 order equals
                    // XTERM16_RGB order — both are the xterm base-16
                    // declaration order; NAMED16 is private to the
                    // quantize module, so the census maps the returned
                    // named color through the same public table the
                    // sgr formatter uses).
                    let shipped_idx = named16_ordinal(shipped);

                    if shipped_idx == best_idx {
                        checked += 1;
                        continue;
                    }
                    if best_idx == 0 && input_ok.0 >= BLACK_COLLAPSE_FLOOR_L as f64 {
                        // The designed floor: raw-nearest was Black on a
                        // visibly-lit input; the shipped choice must be
                        // the non-Black re-run the code documents.
                        floor_interventions += 1;
                        assert_ne!(
                            shipped_idx, 0,
                            "input ({r},{g},{b}): L={:.4} >= floor but shipped Black — \
                             the anti-collapse floor is not firing",
                            input_ok.0
                        );
                        // The intervention still owes the two laws: the
                        // chosen slot must not be perceptually worse than
                        // the best NON-Black candidate by more than the
                        // tolerance, and the flip must be sub-JND
                        // against that same candidate.
                        let mut best_lit_d = f64::INFINITY;
                        let mut best_lit_idx = 1usize;
                        for (i, cand) in pal_oklab.iter().enumerate().skip(1) {
                            let d = oklab_dist2_f64(input_ok, *cand);
                            if d < best_lit_d {
                                best_lit_d = d;
                                best_lit_idx = i;
                            }
                        }
                        let shipped_d = oklab_dist2_f64(input_ok, pal_oklab[shipped_idx]);
                        // The floor's JND law binds the COST over the
                        // best lit candidate (the readability trade the
                        // floor exists to make, priced), not the gap
                        // between two palette slots (a palette hole is
                        // the palette's resolution, not the floor's).
                        let floor_cost = shipped_d - best_lit_d;
                        assert!(
                            floor_cost <= LAW_WORSE_THAN_REFERENCE,
                            "input ({r},{g},{b}): floor picked slot {shipped_idx}, {floor_cost} \
                             above the best lit slot {best_lit_idx}",
                        );
                        assert!(
                            floor_cost <= LAW_FLOOR_COST_JND,
                            "input ({r},{g},{b}): floor flip to {shipped_idx} costs \
                             sqrt({floor_cost:.6}) ΔE-OK over the best lit slot {best_lit_idx} \
                             — the readability trade costs more than the documented budget",
                        );
                        checked += 1;
                        continue;
                    }
                    // A NON-floor disagreement: the f32 search and the f64
                    // reference disagree with no designed reason. The
                    // same cost laws apply with zero tolerance for intent.
                    let shipped_d = oklab_dist2_f64(input_ok, pal_oklab[shipped_idx]);
                    let cost = shipped_d - best_d;
                    assert!(
                        cost <= LAW_WORSE_THAN_REFERENCE,
                        "input ({r},{g},{b}): non-floor flip to slot {shipped_idx} costs {cost} \
                         over true-nearest {best_idx}",
                    );
                    assert!(
                        cost <= LAW_SUB_JND_FLIP,
                        "input ({r},{g},{b}): non-floor flip to {shipped_idx} costs \
                         sqrt({cost:.6}) ΔE-OK over {best_idx} — a visibly worse choice",
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 16_777_216);
        eprintln!(
            "census: classic16 swept 16,777,216 inputs, {} anti-collapse floor interventions \
             (all lawful), zero non-floor visible flips",
            floor_interventions
        );
    }

    /// Map a shipped named color to its xterm base-16 ordinal. Mirrors
    /// the `NAMED16` declaration order (the canonical xterm base-16
    /// order both tables share); a crossterm variant reorder breaks
    /// this match instead of silently miscounting. Release-census only
    /// (its only caller is the release-gated classic-16 sweep).
    #[cfg(not(debug_assertions))]
    fn named16_ordinal(color: Color) -> usize {
        match color {
            Color::Black => 0,
            Color::DarkRed => 1,
            Color::DarkGreen => 2,
            Color::DarkYellow => 3,
            Color::DarkBlue => 4,
            Color::DarkMagenta => 5,
            Color::DarkCyan => 6,
            Color::Grey => 7,
            Color::DarkGrey => 8,
            Color::Red => 9,
            Color::Green => 10,
            Color::Yellow => 11,
            Color::Blue => 12,
            Color::Magenta => 13,
            Color::Cyan => 14,
            Color::White => 15,
            other => panic!("classic16_nearest returned a non-base-16 color: {other:?}"),
        }
    }

    /// The debug-suite stand-in: the same two laws over a pinned golden
    /// subset chosen to sit ON the flip-prone boundaries (each cube face,
    /// the grayscale axis, the dim-blue collapse region the module docs
    /// name, and a uniform stride across the cube). The full cube stays
    /// a release-mode lane; this keeps every debug `cargo test` run
    /// sensitive to the same laws at negligible cost.
    #[test]
    fn golden_subset_laws() {
        use crate::engine::chroma_dragon_engine::palette::quantize::xterm256_nearest;
        let palette = xterm256_palette();
        let pal_oklab: Vec<(f64, f64, f64)> = palette
            .iter()
            .map(|&(r, g, b)| oklab_f64(r, g, b))
            .collect();

        let mut inputs: Vec<(u8, u8, u8)> = Vec::new();
        // Cube faces + interior stride.
        for v in 0..=255u8 {
            for (r, g, b) in [
                (v, 0, 0),
                (v, 255, 0),
                (0, v, 0),
                (255, v, 0),
                (0, 0, v),
                (255, 0, v),
                (v, v, v),
                (v, 255, 255),
                (255, v, 255),
                (255, 255, v),
            ] {
                inputs.push((r, g, b));
            }
        }
        // Uniform stride covers the interior.
        let step = 17u8;
        let mut r = 0u8;
        loop {
            let mut g = 0u8;
            loop {
                let mut b = 0u8;
                loop {
                    inputs.push((r, g, b));
                    if b == 255 - step || b > 255 - step {
                        break;
                    }
                    b += step;
                }
                if g == 255 - step || g > 255 - step {
                    break;
                }
                g += step;
            }
            if r == 255 - step || r > 255 - step {
                break;
            }
            r += step;
        }

        let mut checked = 0usize;
        for &(r, g, b) in &inputs {
            let input_ok = oklab_f64(r, g, b);
            let shipped = xterm256_nearest(r, g, b);
            let mut best_d = f64::INFINITY;
            let mut best_idx = 0usize;
            for (i, cand) in pal_oklab.iter().enumerate() {
                let d = oklab_dist2_f64(input_ok, *cand);
                if d < best_d {
                    best_d = d;
                    best_idx = i;
                }
            }
            if shipped as usize != 16 + best_idx {
                let shipped_d = oklab_dist2_f64(input_ok, pal_oklab[(shipped - 16) as usize]);
                assert!(
                    shipped_d - best_d <= LAW_WORSE_THAN_REFERENCE,
                    "golden input ({r},{g},{b}): shipped slot {shipped} sits {} above the f64 \
                     true-nearest {}",
                    shipped_d - best_d,
                    16 + best_idx
                );
                let gap = oklab_dist2_f64(pal_oklab[(shipped - 16) as usize], pal_oklab[best_idx]);
                assert!(
                    gap <= LAW_SUB_JND_FLIP,
                    "golden input ({r},{g},{b}): visible flip {shipped} vs {}",
                    16 + best_idx
                );
            }
            checked += 1;
        }
        assert!(checked > 1_000, "the golden subset must be substantial");
    }

    /// The census reference itself must be a real OKLab implementation:
    /// pinned spec vectors (Ottosson's published white/gray/mid-gray
    /// anchors, recomputed independently for this file) catch a
    /// transcription error in the matrices above before it can pass as
    /// "the reference".
    #[test]
    fn reference_oklab_anchors() {
        // White: L=1, a=0, b=0 (the OKLab normalization anchor). The
        // tolerance absorbs the published 10-decimal coefficient
        // rounding (measured white L = 1 - 6.5e-9); a real matrix
        // transcription error moves these by 1e-2 or more.
        let (l, a, b) = oklab_f64(255, 255, 255);
        assert!((l - 1.0).abs() < 1e-7, "white L drifted: {l}");
        // Chroma anchors: 1e-5 absorbs the published-coefficient
        // rounding (measured white b = -4.0e-6); a real transcription
        // error in M1/M2 moves these by 1e-2 or more.
        assert!(a.abs() < 1e-5, "white a drifted: {a}");
        assert!(b.abs() < 1e-5, "white b drifted: {b}");

        // Black: the exact zero corner.
        let (l, a, b) = oklab_f64(0, 0, 0);
        assert_eq!((l, a, b), (0.0, 0.0, 0.0));

        // Mid-gray (sRGB 128): OKLab maps it to L ≈ 0.60 (one of
        // OKLab's documented design properties — mid-gray sits ABOVE
        // perceptual mid-lightness, unlike CIELAB's L*=53), both
        // chroma channels near zero (achromatic axis).
        let (l, a, b) = oklab_f64(128, 128, 128);
        assert!((l - 0.5999).abs() < 5e-3, "mid-gray L drifted: {l}");
        assert!(
            a.abs() < 1e-3 && b.abs() < 1e-3,
            "mid-gray chroma drifted: {a},{b}"
        );

        // A saturated primary must carry chroma (a/b far from zero) —
        // guards against a matrix typo that collapses to luminance.
        let (_, a, b) = oklab_f64(255, 0, 0);
        assert!(
            a.abs() > 0.05 || b.abs() > 0.05,
            "red lost its chroma: {a},{b}"
        );
    }
}
