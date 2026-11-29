//! Rotator Scene: Crocodile in Retro Spaceship pulled into Black Hole Accretion Disk.
//! Viewport: 160×136, zero allocation, deterministic, UI thread only.

use super::{Canvas, HEIGHT, WIDTH};

const SPACE: u32 = 0xff090e20;
// 0.0.9.9 (R02): warm-only black-hole shadows, no blue cast.
const SHADOW_OUTER: u32 = 0xff140a1a;
const SHADOW_MID: u32 = 0xff2e1030;
const SHADOW_INNER: u32 = 0xff6d1b3a;
const PENUMBRA: u32 = 0xffb03a50;
const RIM: u32 = 0xfff28b50;
const CORE: u32 = 0xff000000;
const NEBULA: u32 = 0xff201b40;
const VIOLET: u32 = 0xff6846a6;
const PURPLE: u32 = 0xffaa66e8;
const PINK: u32 = 0xffff8bcb;
const GOLD: u32 = 0xffffc76b;
const ORANGE: u32 = 0xfff28b50;
const WHITE: u32 = 0xffffefcf;
const CYAN: u32 = 0xff87e4eb;
const TEAL: u32 = 0xff368eaa;
const STEEL: u32 = 0xffb9c9ce;
const SHADE: u32 = 0xff627b91;
const HULL: u32 = 0xffe3ded0;
const INK: u32 = 0xff172334;
const GLASS: u32 = 0xff244c64;
const GLASS_DARK: u32 = 0xff183244;
const SKIN: u32 = 0xff93bd69;
const SKIN_DARK: u32 = 0xff527d49;
const SUIT: u32 = 0xffe5a453;

// Sixteen fixed angular samples, scaled by sixteen.
const ORBIT: [(i32, i32); 16] = [
    (16, 0), (15, 6), (11, 11), (6, 15),
    (0, 16), (-6, 15), (-11, 11), (-15, 6),
    (-16, 0), (-15, -6), (-11, -11), (-6, -15),
    (0, -16), (6, -15), (11, -11), (15, -6),
];

fn block(c: &mut impl Canvas, color: u32, x: i32, y: i32, w: i32, h: i32) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(WIDTH);
    let y1 = (y + h).min(HEIGHT);
    if x0 < x1 && y0 < y1 {
        c.rect(color, x0, y0, x1 - x0, y1 - y0);
    }
}

// Exact quarter-turn rotation of an entire local rectangle.
// The cockpit, pilot and controls rotate together with the capsule.
fn ship_block(
    c: &mut impl Canvas,
    color: u32,
    center: (i32, i32),
    turn: usize,
    r: (i32, i32, i32, i32),
) {
    let (x, y, w, h) = r;
    let (rx, ry, rw, rh) = match turn & 3 {
        0 => (x, y, w, h),
        1 => (-y - h, x, h, w),
        2 => (-x - w, -y - h, w, h),
        _ => (y, -x - w, h, w),
    };
    block(c, color, center.0 + rx, center.1 + ry, rw, rh);
}

/// Integer-only, deterministic rendering with no heap allocation.
/// All loops have fixed bounds; fewer than 140 rect() calls per frame.
/// Motion follows UI time and does not imply audio-clock synchronization.
pub fn paint(c: &mut impl Canvas, now_ms: u64, active: bool, hold: bool) {
    // 0.0.9.9: HOLD armed without pads must not animate the stage (Variant S).
    let running = active;
    // Freeze the raw wall clock when idle: using `now_ms` directly made the
    // phase jump one frame on every repaint (the HOLD one-frame bug).
    let anim_ms = if running { now_ms } else { 0 };
    let orbit_index = ((anim_ms / 180) % 16) as usize;
    let disk_index = ((anim_ms / 90) % 16) as usize;
    let pulse = ((anim_ms / 120) % 4) as i32;

    block(c, SPACE, 0, 0, 160, 136);
    block(c, NEBULA, 35, 37, 99, 47);
    block(c, NEBULA, 48, 26, 72, 69);

    const STARS: [(i32, i32); 12] = [
        (8, 33), (24, 20), (48, 9), (77, 18),
        (109, 10), (145, 27), (153, 61), (137, 112),
        (108, 126), (59, 130), (18, 112), (7, 75),
    ];
    for (i, &(x, y)) in STARS.iter().enumerate() {
        let bright = (i + disk_index) % 4 == 0;
        block(c, if bright { WHITE } else { SHADE }, x, y, 2, 2);
    }

    // Distant accretion disk: nested, stepped ellipses.
    block(c, VIOLET, 24, 57, 120, 16);
    block(c, VIOLET, 34, 49, 100, 32);
    block(c, VIOLET, 49, 46, 70, 41);
    block(c, PURPLE, 29, 59, 110, 11);
    block(c, PURPLE, 40, 52, 88, 24);
    block(c, PURPLE, 57, 50, 54, 31);
    block(c, NEBULA, 37, 59, 94, 10);
    block(c, NEBULA, 48, 54, 72, 22);
    block(c, NEBULA, 62, 52, 44, 27);

    // Two interleaved spiral arms. Radius changes along each arm.
    for i in 0..16 {
        let angle = (i + disk_index) & 15;
        let (dx, dy) = ORBIT[angle];
        let radius = 28 + (i % 8) as i32 * 4;
        let x = 84 + dx * radius / 16;
        let y = 64 + dy * (radius / 3) / 16;
        let color = match i % 4 {
            0 => WHITE,
            1 => GOLD,
            2 => ORANGE,
            _ => PINK,
        };
        block(c, color, x - 2, y - 1, 4, 2);
    }

    // Lensed glow above and below the black event horizon.
    block(c, ORANGE, 66, 42, 36, 3);
    block(c, GOLD, 72, 38, 24, 4);
    block(c, PINK, 64, 50, 4, 26);
    block(c, PURPLE, 101, 50, 4, 26);
    block(c, ORANGE, 69, 80, 30, 4);

    // Warm shadow gradient: outer -> inner -> photon rim -> pure black core.
    block(c, SHADOW_OUTER, 54, 28, 60, 72);
    block(c, SHADOW_MID, 60, 34, 48, 60);
    block(c, SHADOW_INNER, 66, 40, 36, 48);
    block(c, PENUMBRA, 70, 44, 28, 40);
    block(c, RIM, 74, 48, 20, 32);
    block(c, CORE, 76, 50, 16, 28);

    // Near side of the disk passes in front of the dark core.
    block(c, ORANGE, 38, 72, 23, 3);
    block(c, GOLD, 58, 74, 21, 3);
    block(c, WHITE, 78, 73, 18, 3);
    block(c, GOLD, 95, 70, 20, 3);
    block(c, ORANGE, 114, 66, 18, 3);

    let center = if running {
        let (dx, dy) = ORBIT[orbit_index];
        (84 + dx * 40 / 16, 66 + dy * 38 / 16)
    } else {
        (58, 102)
    };
    let turn = if running { (orbit_index / 4 + 1) & 3 } else { 0 };

    if running {
        // Fading orbital wake follows earlier angular positions.
        for lag in 1..=3 {
            let (dx, dy) = ORBIT[(orbit_index + 16 - lag) & 15];
            block(
                c,
                if lag == 1 { CYAN } else { TEAL },
                84 + dx * 40 / 16 - 3,
                66 + dy * 38 / 16 - 1,
                7 - lag as i32,
                2,
            );
        }

        let flame = 4 + pulse;
        ship_block(c, VIOLET, center, turn, (-7, 22, 14, flame));
        ship_block(c, CYAN, center, turn, (-4, 22, 8, flame - 1));
        ship_block(c, WHITE, center, turn, (-2, 22, 4, 3));
    }

    // Retro capsule silhouette: swept fins, broad shell, engine bell.
    ship_block(c, INK, center, turn, (-26, 0, 52, 17));
    ship_block(c, SHADE, center, turn, (-25, 3, 9, 12));
    ship_block(c, SHADE, center, turn, (16, 3, 9, 12));
    ship_block(c, ORANGE, center, turn, (-25, 11, 8, 4));
    ship_block(c, ORANGE, center, turn, (17, 11, 8, 4));
    ship_block(c, INK, center, turn, (-20, -14, 40, 33));
    ship_block(c, INK, center, turn, (-14, -22, 28, 43));
    ship_block(c, HULL, center, turn, (-18, -12, 36, 29));
    ship_block(c, HULL, center, turn, (-12, -20, 24, 39));
    ship_block(c, STEEL, center, turn, (-12, 15, 24, 5));
    ship_block(c, SHADE, center, turn, (-8, 20, 16, 3));

    // Stepped oval porthole with a bright metal rim.
    ship_block(c, SHADE, center, turn, (-16, -12, 32, 25));
    ship_block(c, STEEL, center, turn, (-11, -17, 22, 34));
    ship_block(c, GLASS_DARK, center, turn, (-14, -10, 28, 22));
    ship_block(c, GLASS, center, turn, (-10, -15, 20, 29));

    // Pilot's suit and three-quarter crocodile profile.
    ship_block(c, SUIT, center, turn, (-9, 1, 19, 11));
    ship_block(c, SKIN_DARK, center, turn, (-9, -10, 15, 14));
    ship_block(c, SKIN, center, turn, (-6, -12, 12, 14));
    ship_block(c, SKIN, center, turn, (3, -6, 10, 8));
    ship_block(c, SKIN_DARK, center, turn, (3, 1, 10, 3));
    ship_block(c, INK, center, turn, (10, -5, 2, 2));

    // Oversized sunglasses, bridge and tiny reflected star.
    ship_block(c, INK, center, turn, (-9, -9, 19, 2));
    ship_block(c, INK, center, turn, (-8, -8, 7, 5));
    ship_block(c, INK, center, turn, (2, -8, 7, 5));
    ship_block(c, CYAN, center, turn, (-7, -8, 3, 1));
    ship_block(c, CYAN, center, turn, (3, -8, 3, 1));

    if running {
        // Clenched teeth and a single cartoon bead of sweat.
        ship_block(c, INK, center, turn, (4, -1, 8, 3));
        ship_block(c, WHITE, center, turn, (5, -1, 2, 2));
        ship_block(c, WHITE, center, turn, (9, -1, 2, 2));
        ship_block(c, CYAN, center, turn, (-11, -8, 2, 4));
    } else {
        ship_block(c, INK, center, turn, (5, 0, 7, 1));
    }

    // Steering yoke and both gripping paws, visible through the glass.
    ship_block(c, INK, center, turn, (-10, 7, 21, 3));
    ship_block(c, INK, center, turn, (-10, 4, 3, 6));
    ship_block(c, INK, center, turn, (8, 4, 3, 6));
    ship_block(c, INK, center, turn, (-1, 9, 3, 5));
    ship_block(c, SKIN, center, turn, (-11, 4, 5, 4));
    ship_block(c, SKIN, center, turn, (7, 4, 5, 4));

    // Window glint and hull fasteners.
    ship_block(c, CYAN, center, turn, (-10, -13, 6, 1));
    ship_block(c, CYAN, center, turn, (-12, -11, 1, 5));
    ship_block(c, WHITE, center, turn, (-16, 13, 2, 2));
    ship_block(c, WHITE, center, turn, (14, 13, 2, 2));

    // Top-left orbital energy badge; HOLD remains visibly latched.
    block(c, INK, 4, 4, 29, 15);
    block(c, TEAL, 7, 8, 6, 6);
    block(c, SPACE, 9, 10, 2, 2);
    for i in 0..4 {
        let lit = running && i <= pulse;
        block(c, if lit { CYAN } else { SHADE }, 16 + i * 4, 13 - i, 2, 3 + i);
    }
    if hold {
        block(c, GOLD, 7, 6, 6, 2);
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
                .wrapping_add(u64::from(c) ^ ((x as u64) << 8) ^ (y as u64)
                    ^ ((w as u64) << 24) ^ ((h as u64) << 32));
        }
    }

    #[test]
    fn rotator_scene_bounded_and_safe() {
        for time in (0..5000).step_by(43).chain([u64::MAX]) {
            for (active, hold) in [
                (false, false), (true, false), (false, true), (true, true),
            ] {
                let mut a = Audit { calls: 0, hash: 0 };
                paint(&mut a, time, active, hold);
                assert!(a.calls < 140, "Too many rect calls: {}", a.calls);
            }
        }
    }

    #[test]
    fn rotator_scene_deterministic_and_distinct() {
        let mut a = Audit { calls: 0, hash: 0 };
        let mut b = Audit { calls: 0, hash: 0 };
        paint(&mut a, 1024, true, false);
        paint(&mut b, 1024, true, false);
        assert_eq!(a.hash, b.hash);

        let mut idle = Audit { calls: 0, hash: 0 };
        paint(&mut idle, 1024, false, false);
        assert_ne!(a.hash, idle.hash);

        // Variant S: HOLD without pads freezes the animation. The single
        // gold HOLD badge may differ from idle; the moving frame may not.
        let mut hold = Audit { calls: 0, hash: 0 };
        paint(&mut hold, 1024, false, true);
        let mut hold_later = Audit { calls: 0, hash: 0 };
        paint(&mut hold_later, 1774, false, true);
        assert_eq!(hold.hash, hold_later.hash);
    }
}
