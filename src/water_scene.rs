//! Classic Headphones Gator in Water & Reeds Scene: 160×136 pixel stage, UI thread only.
//! Combines the iconic classic ARP headphones alligator head/snout with the moonlit water
//! surface, swaying reeds, and rising animated musical notes.
//! Refined in v0.0.8.2: seamless contours, eliminated newspaper-cutout black bands,
//! organic night water shading, and smooth wave/bob animations.

pub(crate) trait Canvas {
    fn rect(&mut self, color: u32, x: i32, y: i32, w: i32, h: i32);
}

pub(crate) const WIDTH: i32 = 160;
pub(crate) const HEIGHT: i32 = 136;

pub(crate) fn paint(c: &mut impl Canvas, now_ms: u64, active: bool, hold: bool) {
    let mut r = |col, x: i32, y: i32, w: i32, h: i32| {
        let x0 = x.clamp(0, WIDTH);
        let y0 = y.clamp(0, HEIGHT);
        let x1 = (x + w).clamp(0, WIDTH);
        let y1 = (y + h).clamp(0, HEIGHT);
        if x1 > x0 && y1 > y0 {
            c.rect(col, x0, y0, x1 - x0, y1 - y0);
        }
    };

    // 1. Night sky, moon & stars + calm water layers
    r(0xff091b26, 0, 0, WIDTH, HEIGHT);
    r(0xff102c36, 0, 62, WIDTH, 74);
    r(0xff123943, 0, 82, WIDTH, 54);
    r(0xff0c2935, 0, 108, WIDTH, 28);

    // Crescent moon & ambient glow
    r(0xff23424d, 118, 9, 22, 22);
    r(0xff33505a, 119, 10, 20, 20);
    r(0xffc9d6b3, 121, 11, 15, 16);
    r(0xff091b26, 118, 8, 10, 14);
    for i in 0..6 {
        let x = 9 + (i * 23) % 142;
        let y = 8 + (i * 13) % 36;
        r(0xff51737a, x, y, 1, 1);
    }

    // 2. Swaying back reeds
    let sway = ((now_ms / 700) % 2) as i32;
    for (x, h) in [(3, 28), (10, 36), (146, 35), (153, 26)] {
        r(0xff28534a, x, 72 - h, 2, h);
        r(0xff3f6a52, x + sway - 1, 69 - h, 3, 7);
        r(0xff5d6250, x + sway - 1, 65 - h, 3, 5);
    }

    // 3. Classic Headphones Alligator with tight, organic contours
    let phase = if active { (now_ms / 150) % 8 } else { 0 };
    let chewing = active && (3..=5).contains(&phase);
    let bob = if active {
        [0, -1, -2, -1, 0, 1, 2, 1][phase as usize]
    } else {
        0
    };
    let wave = if active { (phase % 3) as i32 - 1 } else { 0 };
    let ox = -8;
    let oy = 12 + bob * 2;
    let mut gr = |col, gx: i32, gy: i32, gw: i32, gh: i32| {
        r(col, ox + gx * 2, oy + gy * 2, gw * 2, gh * 2);
    };

    // Sculpted mascot silhouette. Dark ink is used only INSIDE glasses/mouth,
    // never as a large bounding rectangle behind the head or body.
    const SHADOW: u32 = 0xff226943;
    const MID: u32 = 0xff48a84a;
    const GREEN: u32 = 0xff8bd044;
    const LIGHT: u32 = 0xffc7e77a;
    const GOLD: u32 = 0xfff8ca69;
    const GOLD_SHADE: u32 = 0xffd99b43;
    const INK: u32 = 0xff21192e;
    const FRAME: u32 = 0xff703b97;
    const PINK: u32 = 0xffdf78ce;
    const CREAM: u32 = 0xfffff0d5;

    // Far ear FIRST. Head, muzzle and glasses occlude most of this cup.
    gr(0xff990d22, 45, 16, 6, 17);
    gr(0xffe82c3f, 47, 17, 4, 15);
    gr(0xffff736c, 50, 18, 1, 11);

    // Submerged shoulders and chest: bottom remains at screen y=116 even
    // when the head bobs. The same opaque water ripple covers the contact.
    let water_y = 52 - bob;
    gr(SHADOW, 19, 37, 28, water_y - 37);
    gr(SHADOW, 15, 44, 11, water_y - 44);
    gr(SHADOW, 17, 48, 5, water_y - 48);
    gr(MID, 23, 35, 23, water_y - 35);
    gr(MID, 19, 43, 8, water_y - 43);
    gr(SHADOW, 45, 41, 13, 5);
    gr(MID, 43, 45, 5, water_y - 45);
    gr(GOLD_SHADE, 33, 39, 12, water_y - 39);
    gr(GOLD, 35, 40, 8, water_y - 40);
    gr(GOLD_SHADE, 35, 47, 8, 1);
    gr(GOLD_SHADE, 35, 50, 8, 1);
    // Near shoulder, a tucked swimming foreleg and small scale highlights.
    gr(GREEN, 25, 43, 3, 1);
    gr(GREEN, 24, 44, 5, 2);
    gr(MID, 26, 47, 9, water_y - 47);
    gr(GREEN, 28, 48, 5, 2);

    // Rounded stepped cranium; no black rectangle can protrude below the ear.
    gr(SHADOW, 23, 20, 26, 21);
    gr(MID, 25, 15, 22, 26);
    gr(GREEN, 27, 15, 18, 8);
    gr(GREEN, 29, 14, 14, 1);
    gr(LIGHT, 29, 15, 11, 1);
    gr(GREEN, 25, 30, 21, 8);

    // A curved grin: raised cheek corner and nose, lower centre of the smile.
    // Keep the chin connected to the narrow throat through the chew cycle.
    let jaw_drop = if chewing { 2 } else { 0 };
    gr(GOLD_SHADE, 43, 38 + jaw_drop, 9, 6);
    gr(GOLD, 44, 38 + jaw_drop, 8, 4);
    gr(GOLD_SHADE, 51, 41 + jaw_drop, 16, 5);
    gr(GOLD, 51, 41 + jaw_drop, 16, 3);
    gr(GOLD_SHADE, 67, 39 + jaw_drop, 7, 5);
    gr(GOLD, 67, 39 + jaw_drop, 7, 3);
    gr(GOLD, 42, 41, 7, 5);

    gr(INK, 52, 36, 3, 3 + jaw_drop);
    gr(INK, 55, 37, 12, 5 + jaw_drop);
    gr(INK, 67, 36, 7, 4 + jaw_drop);
    if chewing {
        gr(PINK, 58, 41, 7, 2);
    }
    // Raised muzzle; the stepped lower edge follows the broad smiling arc.
    gr(MID, 42, 28, 35, 8);
    gr(MID, 51, 35, 16, 2);
    gr(GREEN, 45, 28, 31, 4);
    gr(MID, 75, 27, 5, 9);
    gr(GREEN, 75, 27, 4, 4);
    gr(LIGHT, 48, 28, 22, 1);
    gr(LIGHT, 76, 27, 2, 1);
    gr(SHADOW, 77, 30, 2, 2);
    // Keep a clear green cheek between the glasses and the compact smile.
    // A tiny skin-toned crease replaces the former black cheek square.
    gr(SHADOW, 50, 35, 2, 1);
    gr(LIGHT, 48, 34, 2, 1);
    gr(CREAM, 54, 37, 2, 2);
    gr(CREAM, 59, 37, 3, 3);
    gr(CREAM, 65, 37, 2, 3);
    gr(CREAM, 70, 36, 3, 2);

    // Original near cup/headband layers. Their dark edging is contained
    // within the headphone silhouette, not extended into the neck.
    gr(0xff0a1f29, 19, 13, 6, 17);
    gr(0xff0a1f29, 23, 9, 8, 6);
    gr(0xff0a1f29, 29, 7, 17, 5);
    gr(0xff0a1f29, 44, 10, 6, 9);
    gr(0xff0a1f29, 14, 21, 11, 23);
    gr(0xff990d22, 20, 14, 4, 14);
    gr(0xff990d22, 24, 10, 6, 4);
    gr(0xff990d22, 30, 8, 15, 3);
    gr(0xff990d22, 45, 12, 4, 7);
    gr(0xff990d22, 15, 22, 9, 21);
    gr(0xffe82c3f, 22, 14, 3, 9);
    gr(0xffe82c3f, 27, 9, 15, 2);
    gr(0xffe82c3f, 16, 23, 7, 19);
    gr(0xffff736c, 17, 24, 2, 11);
    gr(0xffff736c, 28, 9, 10, 1);

    // Violet sunglasses: stepped lower corners and narrow bright upper rim.
    gr(FRAME, 26, 23, 12, 7);
    gr(FRAME, 28, 30, 8, 2);
    gr(FRAME, 40, 22, 12, 7);
    gr(FRAME, 42, 29, 8, 2);
    gr(FRAME, 37, 24, 4, 2);
    gr(PINK, 27, 23, 10, 1);
    gr(PINK, 41, 22, 10, 1);
    gr(INK, 28, 25, 8, 5);
    gr(INK, 42, 24, 8, 5);
    gr(CREAM, 31, 25, 2, 2);
    gr(CREAM, 45, 24, 2, 2);

    // 4. Smooth, blended water ripples around gator
    r(0xff225d60, 10, 114, 138, 1);
    r(0xff2e7774, 16, 116, 128, 1);
    r(0xff3e9990, 24 + wave * 2, 119, 26, 2);
    r(0xff6be5d5, 62 - wave * 2, 120, 32, 1);
    r(0xff3e9990, 104 + wave * 2, 119, 26, 2);
    r(0xff24545e, 18 - wave, 126, 46, 1);
    r(0xff347079, 92 + wave, 127, 44, 1);

    // 5. Floating animated notes rising from snout when pads active
    if active {
        for i in 0..3 {
            let note_phase = ((now_ms / 70 + i as u64 * 11) % 36) as i32;
            let nx = 120 + (i * 9) % 24;
            let ny = 74 - note_phase;
            let color = if hold { 0xffedc85e } else { 0xff83d3bc };
            r(color, nx, ny, 4, 2);
            r(color, nx + 3, ny - 7, 1, 8);
            r(color, nx + 4, ny - 7, 3, 1);
        }
    }

    // 6. Foreground reeds framing corners
    for (x, h) in [(2, 22), (8, 15), (151, 20), (157, 26)] {
        r(0xff1d4940, x, 136 - h, 2, h);
        r(0xff46745a, x - 2, 136 - h, 4, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Audit {
        calls: usize,
        hash: u64,
    }

    impl Canvas for Audit {
        fn rect(&mut self, c: u32, x: i32, y: i32, w: i32, h: i32) {
            assert!(x >= 0 && y >= 0 && w > 0 && h > 0 && x + w <= WIDTH && y + h <= HEIGHT);
            self.calls += 1;
            self.hash = self
                .hash
                .wrapping_mul(31)
                .wrapping_add(u64::from(c) ^ ((x as u64) << 8) ^ (y as u64));
        }
    }

    #[test]
    fn frames_are_bounded_for_idle_playing_hold_and_large_clock() {
        for time in (0..5000).step_by(37).chain([u64::MAX]) {
            for (active, hold) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut a = Audit { calls: 0, hash: 0 };
                paint(&mut a, time, active, hold);
                assert!(a.calls < 130, "Too many rect calls: {}", a.calls);
            }
        }
    }

    #[test]
    fn deterministic_but_distinct_activity_states() {
        let mut a = Audit { calls: 0, hash: 0 };
        let mut b = Audit { calls: 0, hash: 0 };
        paint(&mut a, 1234, true, true);
        paint(&mut b, 1234, true, true);
        assert_eq!(a.hash, b.hash);
        let mut idle = Audit { calls: 0, hash: 0 };
        paint(&mut idle, 1234, false, false);
        assert_ne!(a.hash, idle.hash);
    }
}

#[cfg(test)]
mod silhouette_regressions {
    use super::*;
    struct Pixels([u32; 160 * 136]);
    impl Canvas for Pixels {
        fn rect(&mut self, color: u32, x: i32, y: i32, w: i32, h: i32) {
            for yy in y..y + h {
                for xx in x..x + w {
                    self.0[(yy * WIDTH + xx) as usize] = color;
                }
            }
        }
    }
    fn sample(p: &Pixels, x: i32, y: i32) -> u32 { p.0[(y * WIDTH + x) as usize] }
    fn is_red(c: u32) -> bool {
        matches!(c, 0xff990d22 | 0xffe82c3f | 0xffff736c)
    }
    #[test]
    fn rear_cup_is_occluded_by_face_and_muzzle() {
        for phase in 0..8 {
            let bob = [0, -1, -2, -1, 0, 1, 2, 1][phase];
            let mut p = Pixels([0; 160 * 136]);
            paint(&mut p, phase as u64 * 150, true, false);
            let oy = 12 + bob * 2;
            let mut visible = 0;
            for y in oy + 19 * 2..oy + 36 * 2 {
                for x in -8 + 44 * 2..-8 + 54 * 2 {
                    if is_red(sample(&p, x, y)) {
                        assert!(y < oy + 23 * 2, "rear cup crosses the face");
                        visible += 1;
                    }
                }
            }
            assert!(visible > 0 && visible <= 36, "only a narrow rear cup sliver: {visible}");
        }
    }
    #[test]
    fn muzzle_has_clear_water_below_its_tip() {
        for phase in 0..8 {
            let bob = [0, -1, -2, -1, 0, 1, 2, 1][phase];
            let mut p = Pixels([0; 160 * 136]);
            paint(&mut p, phase as u64 * 150, true, false);
            // Outside the tapered jaw; old broad black bounds occupied this pixel.
            assert_eq!(sample(&p, -8 + 76 * 2, 12 + bob * 2 + 43 * 2), 0xff123943);
        }
    }
    #[test]
    fn shoulder_reaches_water_through_entire_bob_cycle() {
        for phase in 0..8 {
            let mut p = Pixels([0; 160 * 136]);
            paint(&mut p, phase * 150, true, false);
            assert_eq!(sample(&p, -8 + 17 * 2, 110), 0xff226943);
            assert_eq!(sample(&p, -8 + 21 * 2, 112), 0xff48a84a);
            assert_eq!(sample(&p, -8 + 21 * 2, 116), 0xff2e7774);
        }
    }
    #[test]
    fn smile_leaves_clear_cheek_below_glasses() {
        for phase in 0..8 {
            let bob = [0, -1, -2, -1, 0, 1, 2, 1][phase];
            let mut p = Pixels([0; 160 * 136]);
            paint(&mut p, phase as u64 * 150, true, false);
            for gy in 32..40 {
                for gx in 40..52 {
                    assert_ne!(sample(&p, -8 + gx * 2, 12 + bob * 2 + gy * 2),
                        0xff21192e, "mouth ink encroaches on the cheek");
                }
            }
        }
    }
}
