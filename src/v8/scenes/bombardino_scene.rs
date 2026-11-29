// ArpeggiGator 0.1.1.0 - BOMBARDINO
// Close, cropped three-quarter view; nose left, rear outside the right edge.
// Scene clock only: no audio, diagnostic clock, or scheduler dependency.
use super::{Canvas, HEIGHT, WIDTH};

const SKY: u32 = 0xff87ceeb;
const CLOUD: u32 = 0xffffffff;
const CLOUD_SHADE: u32 = 0xffc4e7f4;
const SUN: u32 = 0xffffcc00;
const SUN_HALO: u32 = 0xffffe066;
const SKIN: u32 = 0xff8bd044;
const SKIN_DARK: u32 = 0xff226943;
const SKIN_LIGHT: u32 = 0xffc7e77a;
const JAW_DARK: u32 = 0xffd99b43;
const JAW: u32 = 0xfff8ca69;
const JAW_LIGHT: u32 = 0xffffe89a;
const METAL_DARK: u32 = 0xff465463;
const METAL: u32 = 0xff8297a3;
const METAL_LIGHT: u32 = 0xffc6d6d8;
const METAL_SHADE: u32 = 0xff596d79;
const PROP_BLADE: u32 = 0xff253040;
const PROP_EDGE: u32 = 0xff40566a;
const PROP_TIP: u32 = 0xffa9c1ce;
const WIND: u32 = 0xffd5f3fa;
const WIND_SHADE: u32 = 0xffa6def2;
const WING_EDGE: u32 = 0xff354653;
const WING_FACE: u32 = 0xffafc5d0;
const INK: u32 = 0xff1a1a2e;
const MOUTH: u32 = 0xff30212a;
const TEETH: u32 = 0xfff8fafc;
const GLASSES: u32 = 0xff703b97;
const GLINT: u32 = 0xffdf78ce;
const LENS: u32 = 0xff21192e;
const PHONE_DARK: u32 = 0xff990d22;
const PHONE: u32 = 0xffe82c3f;
const PHONE_LIGHT: u32 = 0xffff736c;
const SMOKE: [u32; 3] = [0xff6b5b4f, 0xff5a4a3f, 0xff4a3d33];
const BOMB_DARK: u32 = 0xff384429;
const BOMB: u32 = 0xff748453;
const BOMB_LIGHT: u32 = 0xffc0c58a;

const MAX_RECTS: u32 = 151;
const MAX_IDLE_RECTS: u32 = 130;
// Exact helper counts: 148 active, 124 idle (including clipped rectangles).
const BOB: [(i32, i32); 4] = [(0, 0), (1, -1), (0, 1), (-1, 0)];
// Two independent free-falling bombs, both off-screen before the cycle resets.
const DROP_A: [i32; 10] = [91, 94, 98, 103, 109, 115, 122, 130, 138, 148];
const DROP_B: [i32; 10] = [88, 91, 95, 99, 104, 110, 117, 125, 139, 146];

type Tile = (u32, i32, i32, i32, i32);

// Broad near wing points down-left, rear wing is foreshortened and cropped.
const WINGS: &[Tile] = &[
    (METAL_DARK, 113, 12, 55, 20),
    (METAL, 120, 5, 49, 22),
    (METAL_LIGHT, 127, 5, 40, 3),
    (METAL_DARK, 78, 77, 88, 11),
    (METAL_DARK, 58, 85, 62, 11),
    (METAL_DARK, 36, 93, 55, 11),
    (METAL_DARK, 16, 101, 47, 10),
    (METAL_DARK, 3, 109, 30, 5),
    (METAL, 76, 78, 75, 8),
    (METAL, 56, 86, 61, 8),
    (METAL, 35, 94, 54, 8),
    (METAL, 16, 102, 45, 7),
    (METAL_LIGHT, 5, 110, 26, 2),
    (METAL_LIGHT, 37, 94, 26, 2),
];

// Visible right wing root: drawn over the fuselage, behind the engine.
// Two overlapping steps preserve the original diagonal perspective.
const RIGHT_WING: &[Tile] = &[
    (WING_EDGE, 103, 60, 34, 13),
    (WING_EDGE, 132, 52, 36, 13),
    (WING_FACE, 104, 59, 33, 8),
    (METAL_LIGHT, 133, 51, 35, 8),
];

// Engine cowlings lie behind the nose; propeller hubs remain visible.
const ENGINES: &[Tile] = &[
    (METAL_DARK, 127, 18, 43, 32),
    (METAL, 132, 16, 36, 31),
    (METAL_LIGHT, 140, 18, 28, 5),
    (METAL_SHADE, 134, 39, 32, 9),
    (INK, 126, 20, 16, 17),
    (METAL_DARK, 22, 76, 39, 22),
    (METAL, 27, 71, 34, 29),
    (METAL_LIGHT, 34, 73, 24, 4),
    (METAL_SHADE, 29, 91, 27, 7),
    (INK, 20, 78, 14, 16),
];

// Rear half deliberately extends past x=160, like the reference photo.
const FUSELAGE: &[Tile] = &[
    (METAL_DARK, 83, 36, 50, 51),
    (METAL_DARK, 125, 31, 42, 46),
    (METAL, 90, 34, 43, 45),
    (METAL, 125, 29, 42, 42),
    (METAL_LIGHT, 100, 34, 29, 6),
    (METAL_LIGHT, 130, 29, 37, 6),
    (METAL_LIGHT, 84, 20, 28, 18),
    (INK, 87, 23, 10, 11),
    (INK, 99, 23, 10, 11),
];

// Large crocodile nose. The muzzle widens towards the cheek at x=84.
// Open jaws are visibly separated at the left and joined on the right.
const HEAD: &[Tile] = &[
    (SKIN_DARK, 64, 28, 39, 46),
    (SKIN, 66, 30, 34, 39),
    (SKIN, 53, 33, 31, 24),
    (SKIN_DARK, 7, 36, 65, 20),
    (SKIN, 4, 39, 28, 11),
    (SKIN, 10, 34, 44, 17),
    (SKIN, 38, 36, 37, 18),
    (SKIN_LIGHT, 12, 35, 33, 3),
    (SKIN_LIGHT, 48, 36, 15, 3),
    (SKIN_DARK, 9, 42, 7, 4),
    (INK, 10, 42, 4, 2),
    (SKIN_DARK, 21, 40, 5, 3),
    // Dark, gaping mouth, stepped towards the hinge.
    (MOUTH, 8, 49, 28, 13),
    (MOUTH, 34, 50, 30, 15),
    (MOUTH, 61, 51, 25, 12),
    (INK, 69, 52, 15, 8),
    // Three-tone lower jaw; long snout facing left.
    (JAW_DARK, 9, 63, 29, 7),
    (JAW_DARK, 34, 66, 30, 9),
    (JAW_DARK, 60, 61, 29, 12),
    (JAW, 12, 62, 25, 5),
    (JAW, 36, 65, 27, 7),
    (JAW, 62, 60, 23, 10),
    (JAW_LIGHT, 15, 64, 19, 2),
    (JAW_LIGHT, 39, 68, 19, 2),
    (JAW_LIGHT, 65, 64, 16, 2),
    (SKIN_DARK, 84, 54, 15, 17),
    (SKIN, 88, 55, 9, 12),
    (SKIN_LIGHT, 91, 56, 4, 3),
];

// Upper and lower tooth rows are drawn individually for a serrated silhouette.
const UPPER_TEETH: [(i32, i32, i32); 9] = [
    (10, 49, 4), (16, 49, 6), (23, 49, 5), (30, 49, 7),
    (37, 50, 5), (44, 50, 7), (51, 50, 5), (58, 50, 6), (66, 49, 5),
];
const LOWER_TEETH: [(i32, i32, i32); 8] = [
    (13, 58, 4), (20, 57, 5), (27, 58, 4), (34, 59, 6),
    (42, 60, 5), (50, 59, 6), (57, 60, 5), (65, 56, 4),
];

const ACCESSORIES: &[Tile] = &[
    // Two lenses with a bridge; far lens is foreshortened.
    (GLASSES, 54, 31, 13, 10),
    (GLASSES, 68, 31, 16, 11),
    (GLASSES, 65, 34, 5, 3),
    (LENS, 56, 33, 9, 6),
    (LENS, 70, 33, 12, 7),
    (GLINT, 57, 33, 5, 2),
    (GLINT, 71, 33, 6, 2),
    // Headphones, only on the crocodile cheek and crown.
    (PHONE_DARK, 71, 24, 25, 4),
    (PHONE, 75, 23, 17, 3),
    (PHONE_LIGHT, 77, 23, 12, 1),
    (PHONE_DARK, 91, 27, 6, 9),
    (PHONE_DARK, 94, 35, 9, 24),
    (PHONE, 95, 37, 7, 19),
    (PHONE_LIGHT, 96, 38, 2, 10),
];

#[inline]
fn tiles(r: &mut impl FnMut(u32, i32, i32, i32, i32), data: &[Tile], dx: i32, dy: i32) {
    for &(color, x, y, w, h) in data {
        r(color, x + dx, y + dy, w, h);
    }
}

// Four phases of broad two-blade propellers, in local hub coordinates.
// Every blade reaches its hub; horizontal and vertical tips are highlighted.
const PROP_BLADES: [[Tile; 4]; 4] = [
    [(PROP_BLADE, -23, -3, 23, 6), (PROP_BLADE, 0, -3, 24, 6),
     (PROP_TIP, -23, -3, 3, 6), (PROP_TIP, 21, -3, 3, 6)],
    [(PROP_EDGE, -18, -20, 8, 12), (PROP_BLADE, -12, -11, 11, 12),
     (PROP_BLADE, 0, 0, 12, 12), (PROP_EDGE, 10, 9, 8, 12)],
    [(PROP_BLADE, -3, -23, 6, 23), (PROP_BLADE, -3, 0, 6, 25),
     (PROP_TIP, -3, -23, 6, 3), (PROP_TIP, -3, 22, 6, 3)],
    [(PROP_EDGE, 10, -20, 8, 12), (PROP_BLADE, 0, -11, 12, 12),
     (PROP_BLADE, -12, 0, 11, 12), (PROP_EDGE, -18, 9, 8, 12)],
];

// Seven opaque, thin wind streaks per engine. Two stepped, broken arcs
// rotate around each hub. The wind clock is independent of the blades.
// No alpha or extra drawing primitives.
const PROP_WIND: [[Tile; 7]; 4] = [
    [(WIND_SHADE, -24, -11, 1, 12), (WIND, -23, -17, 2, 7),
     (WIND, -21, -21, 5, 3), (WIND, -17, -23, 13, 2),
     (WIND_SHADE, 23, 7, 1, 10), (WIND, 19, 17, 4, 3),
     (WIND, 7, 21, 12, 2)],
    [(WIND, -23, -8, 2, 13), (WIND_SHADE, -22, 6, 2, 8),
     (WIND, -19, 14, 3, 5), (WIND, -15, 21, 15, 2),
     (WIND, 8, -22, 11, 2), (WIND, 19, -19, 3, 4),
     (WIND_SHADE, 22, -15, 2, 9)],
    [(WIND_SHADE, -17, -22, 14, 2), (WIND, -22, -18, 3, 6),
     (WIND, -24, -11, 1, 9), (WIND_SHADE, 23, -7, 1, 13),
     (WIND, 21, 7, 2, 10), (WIND, 17, 17, 5, 3),
     (WIND, 4, 22, 13, 2)],
    [(WIND, -23, 2, 2, 13), (WIND, -20, 15, 3, 4),
     (WIND, -17, 20, 12, 2), (WIND_SHADE, 3, 22, 14, 2),
     (WIND, 22, -14, 2, 10), (WIND, 18, -19, 4, 4),
     (WIND_SHADE, 6, -23, 12, 2)],
];

#[inline]
fn prop(r: &mut impl FnMut(u32, i32, i32, i32, i32), x: i32, y: i32,
        phase: u32, wind_phase: usize, running: bool) {
    if running {
        tiles(r, &PROP_WIND[wind_phase & 3], x, y);
    }
    tiles(r, &PROP_BLADES[(phase & 3) as usize], x, y);
    r(METAL_LIGHT, x - 3, y - 3, 7, 7);
}

#[inline]
fn bomb(r: &mut impl FnMut(u32, i32, i32, i32, i32), x: i32, y: i32) {
    // Olive, horizontally oriented bomb: nose left, fins right. No suspension.
    r(BOMB_DARK, x + 3, y, 14, 7);
    r(BOMB, x, y + 2, 18, 3);
    r(BOMB_LIGHT, x + 5, y + 1, 9, 2);
    r(BOMB_DARK, x + 15, y - 2, 5, 3);
    r(BOMB_DARK, x + 15, y + 6, 5, 3);
}

#[inline]
fn exhaust(r: &mut impl FnMut(u32, i32, i32, i32, i32), smoke_phase: i32, dx: i32, dy: i32) {
    for i in 0_i32..6 {
        let age = (i + smoke_phase) % 6;
        let x = 47 + age * 8 + smoke_phase / 2 + dx;
        let y = 99 + age * 3 + (i & 1) + dy;
        r(SMOKE[(age / 2) as usize], x, y, 5 + age, 3 + age / 2);
    }
}

pub fn paint(c: &mut impl Canvas, now_ms: u64, active: bool, hold: bool) {
    let running = active;
    let _ = hold;
    let ms = if running { now_ms } else { 0 };
    let (dx, dy) = BOB[((ms / 90) % 4) as usize];
    let prop_phase = ((ms / 60) % 4) as u32;
    let wind_phase = ((ms / 40) % 4) as usize;
    let smoke_phase = ((ms / 120) % 6) as i32;
    let drop_phase = ((ms / 200) % 10) as usize;
    let mut calls = 0_u32;
    let mut r = |col, x: i32, y: i32, w: i32, h: i32| {
        calls += 1;
        let x0 = x.clamp(0, WIDTH);
        let y0 = y.clamp(0, HEIGHT);
        let x1 = (x + w).clamp(0, WIDTH);
        let y1 = (y + h).clamp(0, HEIGHT);
        if x1 > x0 && y1 > y0 {
            c.rect(col, x0, y0, x1 - x0, y1 - y0);
        }
    };

    // Fixed background; clouds drift independently of the cropped aircraft.
    r(SKY, 0, 0, WIDTH, HEIGHT);
    let sun_pulse = ((ms / 450) % 2) as i32;
    r(SUN_HALO, 6 - sun_pulse, 4 - sun_pulse, 17 + 2 * sun_pulse, 13 + 2 * sun_pulse);
    r(SUN, 9, 6, 11, 9);
    let drift = ((ms / 180) % 12) as i32;
    for (x, y) in [(114, 5), (2, 120), (69, 116)] {
        let x = x + drift;
        r(CLOUD_SHADE, x, y + 5, 29, 6);
        r(CLOUD, x + 2, y + 2, 24, 7);
        r(CLOUD, x + 8, y, 13, 7);
    }

    // Six evolving exhaust footprints trail to the right/down of the near engine.
    // Smoke is behind the wing, not attached to the falling bombs.
    exhaust(&mut r, smoke_phase, dx, dy);

    tiles(&mut r, WINGS, dx, dy);
    tiles(&mut r, FUSELAGE, dx, dy);
    tiles(&mut r, RIGHT_WING, dx, dy);
    tiles(&mut r, ENGINES, dx, dy);
    // The right propeller is in front of its nacelle AND the fuselage.
    // The near propeller remains behind the crocodile head for occlusion.
    prop(&mut r, 132 + dx, 25 + dy, prop_phase, wind_phase, running);
    prop(&mut r, 25 + dx, 86 + dy, (prop_phase + 1) & 3,
         (wind_phase + 2) & 3, running);
    tiles(&mut r, HEAD, dx, dy);
    for (x, y, h) in UPPER_TEETH {
        r(TEETH, x + dx, y + dy, 2, h);
    }
    for (x, y, h) in LOWER_TEETH {
        r(TEETH, x + dx, y + dy, 2, h);
    }
    tiles(&mut r, ACCESSORIES, dx, dy);

    // Independent two-second drop cycle. No bombs are drawn while idle.
    // Both are off-screen in phases 8-9; respawn at the belly in phase 0.
    if running {
        bomb(&mut r, 104, DROP_A[drop_phase]);
        bomb(&mut r, 133, DROP_B[drop_phase]);
    }
    debug_assert!(calls <= if running { MAX_RECTS } else { MAX_IDLE_RECTS });
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Trace {
        rects: [Tile; 151],
        len: usize,
    }

    impl Trace {
        fn new() -> Self {
            Self { rects: [(0, 0, 0, 0, 0); 151], len: 0 }
        }
        fn items(&self) -> &[Tile] { &self.rects[..self.len] }
        fn pixel(&self, x: i32, y: i32) -> u32 {
            for &(col, rx, ry, w, h) in self.items().iter().rev() {
                if x >= rx && x < rx + w && y >= ry && y < ry + h { return col; }
            }
            0
        }
        fn hash(&self, x: i32, y: i32, w: i32, h: i32) -> u64 {
            let mut hash = 0xcbf29ce484222325_u64;
            for py in y..y+h {
                for px in x..x+w {
                    hash ^= self.pixel(px, py) as u64;
                    hash = hash.wrapping_mul(0x100000001b3);
                }
            }
            hash
        }
        fn bomb_rects(&self) -> usize {
            self.items().iter().filter(|t| is_bomb(t.0)).count()
        }
    }

    impl Canvas for Trace {
        fn rect(&mut self, col: u32, x: i32, y: i32, w: i32, h: i32) {
            assert!(self.len < self.rects.len());
            assert_eq!(col >> 24, 0xff);
            assert!(x >= 0 && y >= 0 && w > 0 && h > 0);
            assert!(x + w <= WIDTH && y + h <= HEIGHT);
            self.rects[self.len] = (col, x, y, w, h);
            self.len += 1;
        }
    }

    fn capture(ms: u64, active: bool, hold: bool) -> Trace {
        let mut t = Trace::new();
        paint(&mut t, ms, active, hold);
        t
    }

    fn is_bomb(col: u32) -> bool {
        col == BOMB || col == BOMB_DARK || col == BOMB_LIGHT
    }

    fn distinct(hashes: &[u64]) {
        for i in 0..hashes.len() {
            for j in 0..i { assert_ne!(hashes[i], hashes[j]); }
        }
    }

    #[test]
    fn bombardino_bounded_and_safe() {
        // Debug assertion in paint counts even completely clipped calls.
        for ms in 0_u64..=8000 {
            for (active, hold) in [(false,false), (false,true), (true,false), (true,true)] {
                let t = capture(ms, active, hold);
                assert!(t.len <= (if active { MAX_RECTS } else { MAX_IDLE_RECTS }) as usize);
            }
        }
        for (active, hold) in [(false,false), (false,true), (true,false), (true,true)] {
            capture(u64::MAX, active, hold);
        }
    }

    #[test]
    fn bombardino_idle_hold_freeze() {
        let frozen = capture(0, false, false);
        for ms in [0, 60, 90, 120, 125, 200, 500, 1999, 8000, u64::MAX] {
            assert_eq!(capture(ms, false, false).items(), frozen.items());
            assert_eq!(capture(ms, false, true).items(), frozen.items());
            assert_eq!(capture(ms, true, false).items(), capture(ms, true, true).items());
            assert_eq!(capture(ms, false, true).bomb_rects(), 0);
        }
        assert_ne!(capture(125, true, false).items(), frozen.items());
    }

    #[test]
    fn propellers_have_four_phases() {
        let mut hashes = [0_u64; 4];
        for p in 0..4 {
            let mut t = Trace::new();
            prop(&mut |col,x,y,w,h| t.rect(col,x,y,w,h), 60, 60, p as u32, 0, true);
            assert_eq!(t.len, 12);
            hashes[p] = t.hash(40, 40, 40, 40);
            // Actual rendered near engine also changes at each 60-ms boundary.
            let a = capture(p as u64 * 60, true, false);
            let b = capture((p as u64 + 1) * 60, true, false);
            assert_ne!(a.hash(4, 70, 42, 40), b.hash(4, 70, 42, 40));
        }
        distinct(&hashes);
    }

    #[test]
    fn right_propeller_survives_fuselage_compositing() {
        // Probe the actual lower vertical blade at each body-bob combination.
        for ms in (0_u64..1440).step_by(10) {
            let t = capture(ms, true, false);
            let (dx, dy) = BOB[((ms / 90) % 4) as usize];
            let x = 132 + dx;
            let y = 25 + dy;
            if (ms / 60) % 4 == 2 {
                assert_eq!(t.pixel(x, y + 17), PROP_BLADE);
                assert_eq!(t.pixel(x, y + 23), PROP_TIP);
                assert_eq!(t.pixel(x, y - 22), PROP_TIP);
            }
            // The central hub is always in the foreground.
            assert_eq!(t.pixel(x, y), METAL_LIGHT);
        }
    }

    #[test]
    fn wind_rotates_independently_and_wing_is_distinct() {
        let mut hashes = [0_u64; 4];
        for p in 0..4 {
            let mut t = Trace::new();
            prop(&mut |col,x,y,w,h| t.rect(col,x,y,w,h), 60, 60, 0, p, true);
            hashes[p] = t.hash(34, 34, 52, 52);
        }
        distinct(&hashes);
        for ms in (0_u64..1440).step_by(10) {
            let t = capture(ms, true, false);
            let (dx, dy) = BOB[((ms / 90) % 4) as usize];
            assert_eq!(t.pixel(116 + dx, 64 + dy), WING_FACE);
            assert_eq!(t.pixel(116 + dx, 70 + dy), WING_EDGE);
            for x in [25 + dx, 132 + dx] {
                let y = if x < 60 { 86 + dy } else { 25 + dy };
                let mut visible = 0;
                for py in (y - 24).max(0)..(y + 25).min(HEIGHT) {
                    for px in (x - 25).max(0)..(x + 25).min(WIDTH) {
                        let col = t.pixel(px, py);
                        if col == WIND || col == WIND_SHADE { visible += 1; }
                    }
                }
                assert!(visible >= 12);
            }
        }
        let idle = capture(0, false, false);
        assert!(!idle.items().iter().any(|r| r.0 == WIND || r.0 == WIND_SHADE));
    }

    #[test]
    fn smoke_has_six_phases() {
        let mut hashes = [0_u64; 6];
        for p in 0..6 {
            let mut t = Trace::new();
            exhaust(&mut |col,x,y,w,h| t.rect(col,x,y,w,h), p as i32, 0, 0);
            assert_eq!(t.len, 6);
            hashes[p] = t.hash(45, 96, 58, 28);
        }
        distinct(&hashes);
    }

    #[test]
    fn bombs_ten_phases_without_tethers() {
        for p in 0..10 {
            if p != 0 {
                assert!(DROP_A[p] > DROP_A[p-1]);
                assert!(DROP_B[p] > DROP_B[p-1]);
            }
            let t = capture(p as u64 * 200, true, false);
            if (2..=7).contains(&p) {
                assert!(t.items().iter().any(|r| is_bomb(r.0) && r.1 < 125));
                assert!(t.items().iter().any(|r| is_bomb(r.0) && r.1 >= 125));
            }
            for &(col, x, y, w, h) in t.items() {
                if !is_bomb(col) { continue; }
                let (ox, oy) = if x < 125 { (104, DROP_A[p]) } else { (133, DROP_B[p]) };
                assert!(x >= ox && x+w <= ox+20);
                assert!(y >= oy-2 && y+h <= oy+9);
                assert!(w >= 5 && h <= 7); // no narrow suspension lines
            }
            assert!(t.bomb_rects() <= 10);
            if p >= 8 { assert_eq!(t.bomb_rects(), 0); }
        }
        let a = capture(0, true, false);
        let b = capture(2000, true, false);
        let a_bombs = a.items().iter().filter(|r| is_bomb(r.0));
        let b_bombs = b.items().iter().filter(|r| is_bomb(r.0));
        assert!(a_bombs.eq(b_bombs));
    }

    #[test]
    fn aircraft_bobs_independently() {
        for p in 0..4 {
            let (dx, dy) = BOB[p];
            let t = capture(p as u64 * 90, true, false);
            // Visible lower jaw, which moves with the aircraft as a rigid unit.
            assert_eq!(t.pixel(18+dx, 67+dy), JAW_DARK);
            assert!(t.items().contains(&(JAW_DARK, 9+dx, 63+dy, 29, 7)));
        }
        // At 360 ms the body cycle resets but the propeller does not.
        assert_eq!(((360_u64 / 90) % 4) as usize, 0);
        assert_ne!((360_u64 / 60) % 4, 0);
    }

    #[test]
    fn yellow_jaw_visible_without_wing_letters() {
        let t = capture(0, false, false);
        assert_eq!(t.pixel(18, 67), JAW_DARK);
        assert_eq!(t.pixel(20, 63), JAW);
        assert_eq!(t.pixel(20, 65), JAW_LIGHT);

        // Clean wing metal, with no lettering or insignia colour.
        assert_eq!(t.pixel(71, 96), METAL);
        assert_eq!(t.pixel(150, 55), METAL_LIGHT);
        for p in 0..4 {
            let (dx, dy) = BOB[p];
            let t = capture(p as u64 * 90, true, false);
            assert_eq!(t.pixel(71 + dx, 96 + dy), METAL);
            assert_eq!(t.pixel(150 + dx, 55 + dy), METAL_LIGHT);
            assert!(!t.items().iter().any(|r| r.0 == 0xffffd700));
        }
    }

    #[test]
    fn four_distinct_frames_every_125_ms() {
        let mut hashes = [0_u64; 4];
        for p in 0..4 {
            hashes[p] = capture(p as u64 * 125, true, false).hash(2, 16, 156, 118);
        }
        distinct(&hashes);
    }

    #[test]
    fn dense_48_frames_at_least_fourteen_unique() {
        let mut hashes = [0_u64; 48];
        let mut unique = 0;
        for p in 0..48 {
            let h = capture(p as u64 * 125, true, false).hash(2, 16, 156, 118);
            if !hashes[..unique].contains(&h) {
                hashes[unique] = h;
                unique += 1;
            }
        }
        assert!(unique >= 14);
    }
}
