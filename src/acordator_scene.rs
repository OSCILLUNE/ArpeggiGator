pub(crate) trait Canvas {
    fn rect(&mut self, color: u32, x: i32, y: i32, w: i32, h: i32);
}

pub(crate) const WIDTH: i32 = 160;
pub(crate) const HEIGHT: i32 = 136;




pub const COL_BG: u32 = 0xff090716;
pub const COL_FLOOR: u32 = 0xff16112c;
pub const COL_GRID: u32 = 0xff2d1e57;
pub const COL_RIGGING: u32 = 0xff251a44;

pub const COL_LASER_CYAN: u32 = 0xff00f0ff;
pub const COL_LASER_MAGENTA: u32 = 0xffff007f;
pub const COL_LASER_GREEN: u32 = 0xff00ff66;
pub const COL_LASER_GOLD: u32 = 0xffffd700;

pub const COL_STACK: u32 = 0xff27213e;
pub const COL_STACK_CONE: u32 = 0xff413763;
pub const COL_STACK_TRIM: u32 = 0xff52457c;

pub const COL_GATOR_SKIN: u32 = 0xff2db84d;
pub const COL_GATOR_DARK: u32 = 0xff145322;
pub const COL_GATOR_LIGHT: u32 = 0xff7ad36d;
pub const COL_SHADES_FRAME: u32 = 0xffffd700;
pub const COL_SHADES_GLASS: u32 = 0xff111111;

pub const COL_KEYTAR_BODY: u32 = 0xffe6005c;
pub const COL_KEYTAR_NECK: u32 = 0xff222222;
pub const COL_KEYTAR_KEYS: u32 = 0xffffffff;
pub const COL_KEYTAR_BLACKS: u32 = 0xff111111;

pub const COL_CAT_WHITE: u32 = 0xfff8fafc;
pub const COL_CAT_SHADOW: u32 = 0xff94a3b8;
pub const COL_CAT_EARS: u32 = 0xffff80bf;
pub const COL_CAT_PHONES: u32 = 0xff0284c7;

pub const COL_TURNTABLE: u32 = 0xff334155;
pub const COL_VINYL: u32 = 0xff0f172a;
pub const COL_SMOKE: u32 = 0xff583d72;

const BURST: [i32; 16] = [
    0, 18, 42, 60, 54, 40, 24, 10,
    0, 0, 28, 52, 64, 44, 20, 0,
];

/// Height of jet `jet` at animation phase `phase` (0..16).
///
/// Both nozzles must start dark: `BURST[0] == 0`. The per-jet offset is applied
/// only after the first phase step, so frame 0 shows no fire for either jet
/// while every later frame keeps the original offset and height.
fn burst_height(phase: usize, jet: usize) -> i32 {
    let index = if phase == 0 {
        0
    } else {
        (phase + jet * 5) % 16
    };
    BURST[index]
}

pub fn paint(c: &mut impl Canvas, now_ms: u64, active: bool, hold: bool) {
    let mut r = |color, x: i32, y: i32, w: i32, h: i32| {
        let x0 = x.clamp(0, WIDTH);
        let y0 = y.clamp(0, HEIGHT);
        let x1 = (x + w).clamp(0, WIDTH);
        let y1 = (y + h).clamp(0, HEIGHT);
        if x1 > x0 && y1 > y0 {
            c.rect(color, x0, y0, x1 - x0, y1 - y0);
        }
    };

    // Variant S (KOM 280/289/290): HOLD armed without active/latched pads
    // must keep the stage still so toggling HOLD does not jerk Accordator.
    let running = active;
    let frame = if running {
        ((now_ms / 150) % 12) as usize
    } else {
        0
    };
    // Calm in-place keytar groove: frame 0 matches idle (0 offset), feet stay
    // planted with only subtle +/-1 px sway and smooth torso/head bounce.
    let travel = if running {
        [0, 0, 1, 1, 1, 0, 0, 0, -1, -1, -1, 0][frame]
    } else { 0 };
    let lift = if running {
        [0, 0, 1, 1, 2, 1, 0, 0, -1, -1, -1, 0][frame]
    } else { 0 };
    let lean = if running {
        [0, 1, 1, 2, 2, 1, 0, -1, -1, -2, -1, 0][frame]
    } else { 0 };
    let step = if running {
        [0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0][frame]
    } else { 0 };
    let play_x = if running {
        [0, 2, 4, 5, 4, 2, 0, 1, 3, 5, 3, 1][frame]
    } else { 0 };
    let gx = 74 + travel;
    let gy = 52 + lift;
    let accents = if active && hold {
        [0xffffcf79, 0xffed91c8, 0xffaabaff]
    } else {
        [0xff75e1e8, 0xffee85c8, 0xffbba2ff]
    };

    // Scene architecture.
    r(COL_BG, 0, 0, WIDTH, HEIGHT);
    r(COL_RIGGING, 0, 4, WIDTH, 3);
    r(COL_FLOOR, 0, 96, WIDTH, 40);
    for x in [8, 80, 152] {
        r(COL_GRID, x, 96, 1, 40);
    }
    r(COL_GRID, 0, 112, WIDTH, 1);

    // Background layer (backdrop from 0.0.7.4): 4 bouncing equalizer bars in
    // violet-red tones, behind speakers, fire, and performers.
    const EQ_COLS: [u32; 4] = [0xff4b1668, 0xff6e1862, 0xff981b54, 0xffbe2144];
    const EQ_CAPS: [u32; 4] = [0xffa855f7, 0xffd946ef, 0xfff43f5e, 0xffff4d6d];
    const EQ_IDLE_COLS: [u32; 4] = [0xff2b1442, 0xff3b1548, 0xff4c1646, 0xff5e183f];
    const EQ_IDLE_CAPS: [u32; 4] = [0xff5b2c82, 0xff742d78, 0xff8c2d5c, 0xffa12f4b];
    const EQ_H: [i32; 8] = [18, 34, 50, 28, 42, 22, 54, 32];
    for (col, x) in [21, 47, 105, 129].into_iter().enumerate() {
        let (h, body_col, cap_col) = if running {
            let idx = ((now_ms / 120 + col as u64 * 2) % 8) as usize;
            (EQ_H[idx], EQ_COLS[col], EQ_CAPS[col])
        } else {
            ([10, 14, 14, 10][col], EQ_IDLE_COLS[col], EQ_IDLE_CAPS[col])
        };
        r(body_col, x, 96 - h, 14, h);
        r(cap_col, x, 96 - h, 14, 2);
    }

    // Two-way PA columns on both sides of the stage (upper satellite + lower sub),
    // no vertical bright 1x68 line imitating an LCD crack; rect budget unchanged (12 rect).
    const SUB_PULSE: [i32; 12] = [0, 1, -1, 0, 1, -1, 0, 1, -1, 0, 1, -1];
    const TW_PULSE: [i32; 12] = [0, -1, 1, 0, -1, 1, 0, -1, 1, 0, -1, 1];
    let sp_p = if running { SUB_PULSE[frame] } else { 0 };
    let tw_p = if running { TW_PULSE[frame] } else { 0 };
    let (tw_cone_col, tw_cap_col) = match tw_p {
        1 => (COL_STACK_TRIM, 0xff281c45),
        -1 => (0xff352d52, 0xff090712),
        _ => (COL_STACK_CONE, 0xff0e0b1a),
    };
    let (sub_cone_col, sub_cap_col) = match sp_p {
        1 => (COL_STACK_TRIM, 0xff281c45),
        -1 => (0xff352d52, 0xff090712),
        _ => (COL_STACK_CONE, 0xff0e0b1a),
    };
    for x in [0, 144] {
        // Upper satellite (tweeter/mid): y=54..79 (2 px gap above the sub).
        r(COL_STACK, x, 54, 16, 25);
        r(tw_cone_col, x + 3 - tw_p, 60 - tw_p, 10 + tw_p * 2, 13 + tw_p * 2);
        r(tw_cap_col, x + 5 - tw_p, 63 - tw_p, 6 + tw_p * 2, 7 + tw_p * 2);
        // Lower subwoofer: y=81..122, out-of-phase pumping +/-1 px in time with `frame`.
        r(COL_STACK, x, 81, 16, 41);
        r(sub_cone_col, x + 2 - sp_p, 87 - sp_p, 12 + sp_p * 2, 29 + sp_p * 2);
        r(sub_cap_col, x + 5 - sp_p, 94 - sp_p, 6 + sp_p * 2, 15 + sp_p * 2);
    }

    // Disco ball: fixed center, moving mirrored tiles.
    r(0xff748498, 79, 5, 2, 7);
    r(0xff3d4669, 72, 12, 16, 24);
    r(0xff677b9b, 68, 16, 24, 16);
    r(0xffc6dbe1, 75, 13, 10, 22);

    let spin = if running { ((now_ms / 120) % 4) as i32 } else { 0 };
    for row in 0..3 {
        for col in 0..3 {
            let color = match (row + col + spin) % 4 {
                0 => 0xfffff3df,
                1 => accents[0],
                2 => 0xff536689,
                _ => accents[2],
            };
            r(color, 72 + col * 5, 17 + row * 4, 3, 3);
        }
    }

    for i in 0..4 {
        let offset = if running {
            ((now_ms / 180 + i as u64) % 4) as i32
        } else { 0 };
        r(
            accents[i as usize % 3],
            18 + i * 36 + offset * 2,
            18 + (i % 3) * 12,
            2,
            2,
        );
    }

    // Stage pyrotechnics: short bursts, long flame tongues,
    // white cores and detaching sparks. Everything BEHIND the performers.
    for jet in 0..2 {
        let x = if jet == 0 { 25 } else { 130 };
        let phase = ((now_ms / 90) % 16) as usize;
        let height = if running { burst_height(phase, jet as usize) } else { 0 };
        let base = 99;

        if height > 0 {
            let flick = ((now_ms / 45 + jet as u64) % 3) as i32 - 1;
            let tip = x + flick * 2;

            // Red-orange glow at the base.
            r(0xff8b2920, x - 10, base - 6, 20, 8);

            // Wide base tapers into narrowing tongues.
            r(0xffbc3024, x - 7, base - height / 2, 14, height / 2);
            r(0xfff26426, x - 5, base - height * 3 / 4, 10, height * 3 / 4);
            r(0xffffa438, x - 3, base - height, 6, height);
            r(0xffffd66b, x - 2, base - height * 2 / 3, 4, height * 2 / 3);
            r(0xfffff0c2, x - 1, base - height / 3, 2, height / 3);

            // Asymmetric, flickering tips - not a rectangular pillar.
            r(0xfff26426, x - 7 + flick, base - height * 4 / 5, 3, height / 3);
            r(0xffffbd4c, x + 4 - flick, base - height * 2 / 3, 3, height / 3);
            r(0xffffd66b, tip, base - height - 5, 2, 6);

            // Two sparks above the stream.
            r(0xffffd66b, tip - 5, base - height - 9, 2, 2);
            r(0xffff8a36, tip + 5, base - height - 14, 1, 3);
        }

        // Nozzle and steel base remain visible even at rest.
        r(0xff202330, x - 7, base, 14, 6);
        r(0xff76808b, x - 4, base - 2, 8, 3);
        r(0xff11131e, x - 2, base - 2, 4, 2);
    }

    // DJ Kotek and spinning vinyl (background, behind the gator).
    let scratch = if running {
        [0, 2, 4, 2][((now_ms / 75) % 4) as usize]
    } else { 0 };
    let kx = 33;
    let ky = 54;

    r(COL_TURNTABLE, kx, ky + 24, 38, 22);
    r(0xff61718c, kx + 1, ky + 25, 36, 2);
    for dx in [3, 21] {
        r(COL_VINYL, kx + dx, ky + 28, 14, 12);
        r(accents[if dx == 3 { 1 } else { 0 }], kx + dx + 5, ky + 32, 4, 4);
        r(COL_CAT_WHITE, kx + dx + 2 + scratch, ky + 30, 3, 1);
    }
    let vu = if running {
        [4, 8, 12, 7][((now_ms / 90) % 4) as usize]
    } else { 2 };
    r(accents[0], kx + 15, ky + 43, vu, 2);

    r(COL_CAT_SHADOW, kx + 9, ky + 4, 20, 22);
    r(COL_CAT_WHITE, kx + 10, ky + 4, 18, 20);
    r(COL_CAT_WHITE, kx + 9, ky - 3, 5, 8);
    r(COL_CAT_EARS, kx + 10, ky - 1, 3, 4);
    r(COL_CAT_WHITE, kx + 24, ky - 3, 5, 8);
    r(COL_CAT_EARS, kx + 25, ky - 1, 3, 4);
    r(COL_VINYL, kx + 13, ky + 8, 3, 3);
    r(COL_VINYL, kx + 22, ky + 8, 3, 3);
    r(COL_CAT_EARS, kx + 18, ky + 12, 2, 2);
    r(COL_CAT_SHADOW, kx + 6, ky + 14, 7, 1);
    r(COL_CAT_SHADOW, kx + 26, ky + 14, 7, 1);
    r(COL_CAT_PHONES, kx + 7, ky + 5, 3, 9);
    r(COL_CAT_PHONES, kx + 28, ky + 5, 3, 9);
    r(COL_CAT_PHONES, kx + 9, ky - 1, 20, 3);
    r(COL_CAT_WHITE, kx + 8 + scratch, ky + 25, 6, 5);
    r(COL_CAT_WHITE, kx + 23, ky + 26, 5, 5);

    // Gator (foreground in front of DJ Kotek): calm groove with keytar.
    r(0xff080713, gx - 2, 114, 39, 3);
    r(COL_GRID, gx + 8, 118, 19, 1);
    r(COL_GATOR_DARK, gx + 24, gy + 40, 18, 9);
    r(COL_GATOR_SKIN, gx + 38, gy + 41 + lean, 10, 5);
    r(COL_GATOR_LIGHT, gx + 44, gy + 39 + lean, 4, 3);
    r(COL_GATOR_DARK, gx, gy + 16, 29, 35);
    r(COL_GATOR_SKIN, gx + 2, gy + 18, 25, 30);

    let jump = lift.min(0);
    r(COL_GATOR_SKIN, gx + 3 - step * 2, gy + 45, 8, 11);
    r(COL_GATOR_SKIN, gx + 18 + step * 2, gy + 45, 8, 11);
    r(COL_GATOR_DARK, gx + 1 - step * 2, 108 + jump - step * 2, 12, 6);
    r(COL_GATOR_DARK, gx + 18 + step * 2, 108 + jump - (1 - step) * 2, 12, 6);

    let hx = gx + lean;
    r(COL_GATOR_SKIN, hx + 4, gy - 2, 24, 19);
    r(COL_GATOR_SKIN, hx + 22, gy + 5 - lean, 18, 10);
    r(COL_GATOR_LIGHT, hx + 24, gy + 5 - lean, 14, 2);
    r(COL_GATOR_DARK, hx + 38, gy + 7 - lean, 2, 2);
    r(COL_SHADES_FRAME, hx + 8, gy + 2, 19, 8);
    r(COL_SHADES_GLASS, hx + 10, gy + 4, 6, 4);
    r(COL_SHADES_GLASS, hx + 19, gy + 4, 6, 4);
    r(COL_KEYTAR_KEYS, hx + 11, gy + 4, 2, 1);

    // Keytar strap across the right shoulder and ribcage of the gator (behind the instrument, on the torso).
    r(COL_KEYTAR_NECK, gx + 19, gy + 17, 5, 4);
    r(COL_KEYTAR_NECK, gx + 12, gy + 20, 8, 4);
    r(COL_KEYTAR_NECK, gx + 4, gy + 22, 9, 4);
    r(COL_LASER_GOLD, gx + 13, gy + 21, 2, 2);

    // Instrument and hands tilt together, opposite to the head.
    // Left arm and right arm grow out of the torso and connect to the hands.
    let tilt = -lean;
    r(COL_GATOR_DARK, gx - 11, gy + 22, 13, 5);
    {
        let mut kr = |color, x: i32, y: i32, w, h| {
            r(color, gx + x, gy + y + (x + 4) * tilt / 12, w, h);
        };
        // Long neck angled up to the left + head with pitch/mod controller and strips.
        kr(COL_KEYTAR_NECK, -22, 19, 14, 5);
        kr(COL_KEYTAR_NECK, -28, 16, 7, 5);
        kr(COL_LASER_CYAN, -26, 17, 4, 2);
        kr(0xff94a3b8, -17, 20, 1, 3);
        kr(0xff94a3b8, -13, 20, 1, 3);

        // Asymmetric keytar body: upper wing with strap clip, narrow
        // middle and chamfered right tail - no piano-style split.
        kr(COL_KEYTAR_BODY, -10, 22, 11, 7);
        kr(COL_KEYTAR_BODY, -2, 25, 13, 10);
        kr(COL_KEYTAR_BODY, 10, 27, 13, 9);
        kr(0xffff75b4, -8, 23, 10, 2);
        kr(COL_LASER_GOLD, -3, 23, 2, 2);

        // Clearly separated white and black keys running down the body.
        for k in 0..5 {
            kr(COL_KEYTAR_KEYS, k * 4, 29 + (k >= 3) as i32, 3, 5);
        }
        for k in [0, 1, 3] {
            kr(COL_KEYTAR_BLACKS, 2 + k * 4, 29 + (k >= 3) as i32, 2, 3);
        }

        // Left hand holds the neck from below and connects to the left arm.
        kr(COL_GATOR_SKIN, -20, 23, 11, 3);
        kr(COL_GATOR_LIGHT, -19, 22, 2, 2);
        kr(COL_GATOR_LIGHT, -15, 22, 2, 2);
    }
    // Right hand: arm behind the tail -> forearm under the keytar -> 2 fingers at the bottom of the keys.
    r(COL_GATOR_DARK, gx + 21, gy + 22, 6, 19);
    {
        let mut kr = |color, x: i32, y: i32, w, h| {
            r(color, gx + x, gy + y + (x + 4) * tilt / 12, w, h);
        };
        kr(COL_GATOR_SKIN, 4 + play_x, 36, 19 - play_x, 3);
        kr(COL_GATOR_LIGHT, 4 + play_x, 33, 2, 4);
        kr(COL_GATOR_LIGHT, 8 + play_x, 33, 2, 4);
    }

    // Audience wave.
    for i in 0..4 {
        let rise = if running {
            [0, 1, 3, 2][((now_ms / 120 + i as u64) % 4) as usize]
        } else { 0 };
        r(0xff9d8cad, 16 + i * 36, 129 - rise, 6, 5);
        r(0xff38234e, 13 + i * 36, 134 - rise, 12, 5 + rise);
    }

    if active && hold {
        for i in 0..4 {
            let age = ((now_ms / 60 + i as u64 * 19) % 110) as i32;
            r(accents[i as usize % 3], 17 + i * 24 + age % 3, 11 + age, 2, 2);
        }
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
    fn acordator_scene_bounded_and_safe() {
        for time in (0..5000).step_by(43).chain([u64::MAX]) {
            for (active, hold) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut a = Audit { calls: 0, hash: 0 };
                paint(&mut a, time, active, hold);
                assert!(a.calls < 160, "Too many rect calls: {}", a.calls);
            }
        }
    }

    #[test]
    fn acordator_scene_deterministic_and_distinct() {
        let mut a = Audit { calls: 0, hash: 0 };
        let mut b = Audit { calls: 0, hash: 0 };
        paint(&mut a, 2048, true, true);
        paint(&mut b, 2048, true, true);
        assert_eq!(a.hash, b.hash);

        let mut idle = Audit { calls: 0, hash: 0 };
        paint(&mut idle, 2048, false, false);
        assert_ne!(a.hash, idle.hash);
    }

    #[test]
    fn acordator_jets_are_dark_at_phase_zero() {
        // Before the fix the right jet started at BURST[5] == 40.
        assert_eq!(burst_height(0, 0), 0);
        assert_eq!(burst_height(0, 1), 0);
        // Later phases keep the original per-jet offset and height.
        assert_eq!(burst_height(1, 0), BURST[1]);
        assert_eq!(burst_height(1, 1), BURST[6]);
        assert_eq!(burst_height(8, 0), BURST[8]);
        assert_eq!(burst_height(8, 1), BURST[13]);
    }

    /// Variant S (KOM 280/290): HOLD armed without active/latched pads must keep
    /// Accordator completely still (matching all other 4 modes), while active
    /// pads animate cleanly with or without HOLD.
    #[test]
    fn variant_s_hold_without_pads_keeps_acordator_still_while_active_animates() {
        let mut idle_a = Audit { calls: 0, hash: 0 };
        let mut idle_b = Audit { calls: 0, hash: 0 };
        let mut hold_a = Audit { calls: 0, hash: 0 };
        let mut hold_b = Audit { calls: 0, hash: 0 };
        paint(&mut idle_a, 0, false, false);
        paint(&mut idle_b, 750, false, false);
        paint(&mut hold_a, 0, false, true);
        paint(&mut hold_b, 750, false, true);
        assert_eq!(idle_a.hash, idle_b.hash);
        assert_eq!(idle_a.hash, hold_a.hash);
        assert_eq!(idle_a.hash, hold_b.hash);

        let mut active_a = Audit { calls: 0, hash: 0 };
        let mut active_b = Audit { calls: 0, hash: 0 };
        paint(&mut active_a, 0, true, true);
        paint(&mut active_b, 750, true, true);
        assert_ne!(active_a.hash, active_b.hash);
    }
}
