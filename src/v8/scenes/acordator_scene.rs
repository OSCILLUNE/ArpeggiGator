//! Acordator 2.0 Scene: Jean-Michel Gator with Keytar, Concert Stage & DJ Kotek.
//! Designed in the grand Matejko concert style: massive speaker towers,
//! laser light shows, smoke atmosphere, a prominent DJ Kotek on twin turntables,
//! and floating chord harmonics.
//! Viewport: 160×136, zero allocation, bounded draw calls, UI thread only.

use super::{Canvas, HEIGHT, WIDTH};

pub const COL_BG: u32 = 0xff090716;
pub const COL_FLOOR: u32 = 0xff16112c;
pub const COL_GRID: u32 = 0xff2d1e57;
pub const COL_RIGGING: u32 = 0xff251a44;

pub const COL_LASER_CYAN: u32 = 0xff00f0ff;
pub const COL_LASER_MAGENTA: u32 = 0xffff007f;
pub const COL_LASER_GREEN: u32 = 0xff00ff66;
pub const COL_LASER_GOLD: u32 = 0xffffd700;

pub const COL_STACK: u32 = 0xff1a1727;
pub const COL_STACK_CONE: u32 = 0xff2e2942;
pub const COL_STACK_TRIM: u32 = 0xfff43f5e;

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

pub fn paint(c: &mut impl Canvas, now_ms: u64, active: bool, hold: bool) {
    let mut r = |col, x: i32, y: i32, w: i32, h: i32| {
        let x0 = x.clamp(0, WIDTH);
        let y0 = y.clamp(0, HEIGHT);
        let x1 = (x + w).clamp(0, WIDTH);
        let y1 = (y + h).clamp(0, HEIGHT);
        if x1 > x0 && y1 > y0 {
            c.rect(col, x0, y0, x1 - x0, y1 - y0);
        }
    };

    // 1. Opaque concert hall background with overhead lighting truss
    r(COL_BG, 0, 0, WIDTH, HEIGHT);
    r(COL_RIGGING, 0, 4, WIDTH, 3);
    for i in 0..6 {
        let tx = 14 + i * 26;
        r(COL_RIGGING, tx, 0, 2, 8);
        r(0xff3b2d66, tx - 3, 7, 8, 3);
    }

    // 2. Stage floor with illuminated perspective lines
    r(COL_FLOOR, 0, 96, WIDTH, 40);
    for i in 0..9 {
        let x = i * 19 + 4;
        r(COL_GRID, x, 96, 1, 40);
    }
    r(COL_GRID, 0, 108, WIDTH, 1);
    r(COL_GRID, 0, 122, WIDTH, 1);

    // 3. Massive concert speaker stacks (stage left & right)
    r(COL_STACK, 0, 52, 16, 70);
    r(COL_STACK_TRIM, 15, 52, 1, 70);
    r(COL_STACK, 144, 52, 16, 70);
    r(COL_STACK_TRIM, 144, 52, 1, 70);

    // Woofer cones with beat pulse
    let woofer_pulse = if active { ((now_ms / 100) % 2) as i32 } else { 0 };
    for y_cone in [58, 76, 94] {
        r(COL_STACK_CONE, 2, y_cone, 12, 12);
        r(0xff0f0c1a, 5, y_cone + 3, 6 + woofer_pulse, 6 + woofer_pulse);

        r(COL_STACK_CONE, 146, y_cone, 12, 12);
        r(0xff0f0c1a, 149, y_cone + 3, 6 + woofer_pulse, 6 + woofer_pulse);
    }

    // 4. Grand stage laser show
    let sweep = if active { ((now_ms / 110) % 24) as i32 - 12 } else { 0 };
    let l_col1 = if hold { COL_LASER_GOLD } else { COL_LASER_CYAN };
    let l_col2 = if hold { 0xffff9900 } else { COL_LASER_MAGENTA };
    let l_col3 = if hold { 0xffffff66 } else { COL_LASER_GREEN };

    r(l_col1, 22 + sweep, 10, 2, 86);
    r(l_col1, 30 + sweep * 2, 40, 2, 56);
    r(l_col2, 79 - sweep, 10, 3, 44);
    r(l_col3, 136 - sweep, 10, 2, 86);
    r(l_col3, 128 - sweep * 2, 40, 2, 56);

    // 5. Big prominent DJ Kotek on twin-turntable console (stage left)
    let scratch = if active { [0, 2, 1, 3, 1, 0][((now_ms / 90) % 6) as usize] } else { 0 };
    let kx = 18;
    let ky = 78;

    // Turntable console with dual decks & LED meter
    r(COL_TURNTABLE, kx, ky + 24, 38, 22);
    r(0xff475569, kx + 1, ky + 25, 36, 2);
    r(COL_VINYL, kx + 3, ky + 28, 14, 14);
    r(0xffdc2626, kx + 8, ky + 33, 4, 4); // Red vinyl center
    r(COL_VINYL, kx + 21, ky + 28, 14, 14);
    r(0xff0284c7, kx + 26, ky + 33, 4, 4); // Blue vinyl center

    // VU meter bar
    let vu = if active { [4, 7, 10, 8, 12, 6][((now_ms / 80) % 6) as usize] } else { 2 };
    r(0xff00ff66, kx + 15, ky + 43, vu.min(8), 2);
    if vu > 8 {
        r(0xffef4444, kx + 23, ky + 43, vu - 8, 2);
    }

    // Prominent DJ Cat body & face (large, expressive cat!)
    r(COL_CAT_SHADOW, kx + 9, ky + 4, 20, 22);
    r(COL_CAT_WHITE, kx + 10, ky + 4, 18, 20);

    // Spiky cat ears
    r(COL_CAT_SHADOW, kx + 9, ky - 3, 5, 8);
    r(COL_CAT_EARS, kx + 10, ky - 2, 3, 6);
    r(COL_CAT_SHADOW, kx + 24, ky - 3, 5, 8);
    r(COL_CAT_EARS, kx + 25, ky - 2, 3, 6);

    // Cat eyes, pink nose & whiskers
    r(0xff0f172a, kx + 13, ky + 8, 3, 3);
    r(0xff0f172a, kx + 22, ky + 8, 3, 3);
    r(0xffffffff, kx + 14, ky + 8, 1, 1);
    r(0xffffffff, kx + 23, ky + 8, 1, 1);
    r(COL_CAT_EARS, kx + 18, ky + 12, 2, 2);
    r(0xffcbd5e1, kx + 8, ky + 13, 4, 1);
    r(0xffcbd5e1, kx + 26, ky + 13, 4, 1);

    // DJ Headset across Kotek's ears
    r(COL_CAT_PHONES, kx + 7, ky + 5, 3, 9);
    r(COL_CAT_PHONES, kx + 28, ky + 5, 3, 9);
    r(COL_CAT_PHONES, kx + 9, ky - 1, 20, 3);

    // Cat scratching paws on the vinyl
    r(COL_CAT_WHITE, kx + 8 + scratch, ky + 25, 6, 5);
    r(COL_CAT_WHITE, kx + 23, ky + 26, 5, 5);

    // 6. Jean-Michel Gator center stage
    let bob = if active { [0, 0, 1, 1, 0, 0, -1, -1][((now_ms / 130) % 8) as usize] } else { 0 };
    let gx = 68;
    let gy = 44 + bob;

    // Gator body & stage stance
    r(COL_GATOR_DARK, gx, gy + 15, 32, 40);
    r(COL_GATOR_SKIN, gx + 2, gy + 17, 28, 36);

    // Platform boots
    r(COL_GATOR_DARK, gx + 3, 96, 11, 7);
    r(COL_GATOR_DARK, gx + 18, 96, 11, 7);

    // Head, snout & golden sunglasses
    r(COL_GATOR_SKIN, gx + 4, gy - 2, 24, 19);
    r(COL_GATOR_SKIN, gx + 22, gy + 5, 18, 10);
    r(COL_GATOR_LIGHT, gx + 24, gy + 5, 14, 2);
    r(COL_GATOR_DARK, gx + 38, gy + 7, 2, 2);

    r(COL_SHADES_FRAME, gx + 8, gy + 2, 19, 8);
    r(COL_SHADES_GLASS, gx + 10, gy + 4, 6, 4);
    r(COL_SHADES_GLASS, gx + 19, gy + 4, 6, 4);
    r(0xffffffff, gx + 11, gy + 4, 2, 1);

    // 7. Concert Keytar
    r(COL_KEYTAR_BODY, gx - 12, gy + 26, 38, 14);
    r(0xffff3385, gx - 10, gy + 28, 34, 3);
    r(COL_KEYTAR_NECK, gx - 24, gy + 20, 14, 7);
    r(COL_LASER_CYAN, gx - 22, gy + 22, 6, 2);

    r(COL_KEYTAR_KEYS, gx - 6, gy + 32, 28, 6);
    for k in 0..6 {
        r(COL_KEYTAR_BLACKS, gx - 3 + k * 4, gy + 32, 2, 3);
    }
    r(COL_GATOR_SKIN, gx - 18, gy + 22, 5, 5);
    r(COL_GATOR_SKIN, gx + 8, gy + 30, 6, 4);

    // 8. Atmospheric concert smoke puffs & floating harmonic chords
    if active {
        let smoke = ((now_ms / 140) % 12) as i32;
        r(COL_SMOKE, 12 + smoke, 92 - smoke * 2, 10 + smoke, 6);
        r(0x66443355, 120 - smoke, 90 - smoke, 14, 6);

        for chord in 0..2 {
            let phase = ((now_ms / 80 + chord as u64 * 17) % 36) as i32;
            let cx = 104 + chord * 16;
            let cy = (gy + 22) - phase;
            let note_col = if hold { COL_LASER_GOLD } else { COL_LASER_CYAN };
            r(note_col, cx, cy, 3, 3);
            r(note_col, cx + 5, cy - 3, 3, 3);
            r(note_col, cx + 10, cy - 6, 3, 3);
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
            for (active, hold) in [(false, false), (true, false), (true, true)] {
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
}
