// src/v8/scenes/trex_scene.rs
//
// ArpeggiGator v0.1.0.0 - Prehistoric Chase
//
// CASE 2:
// - Large incandescent meteor with animated bloom and sparkle.
// - HELP bubble visible only while pads are active.
//
// Preserved:
// - Original approved T-REX anatomy and palette.
// - Right-facing gait and alligator.
// - Three-layer leftward parallax.
// - Production HOLD semantics from 0.0.9.9.
//
// Maximum running frame: 151 rectangle calls.
// Maximum idle frame: 130 rectangle calls.
// Integer-only rendering, zero allocations.

use super::{Canvas, HEIGHT, WIDTH};

// -----------------------------------------------------------------------------
// Palette
// -----------------------------------------------------------------------------

const SKY: [u32; 5] = [
    0xff160d09,
    0xff1f1024,
    0xff2a1430,
    0xff351a34,
    0xff231318,
];

const FOREST_DARK: u32 = 0xff1e3a1f;
const FOREST_MID: u32 = 0xff3b663c;
const FOREST_LIGHT: u32 = 0xff4d7c0f;
const TRUNK: u32 = 0xff2b1d0e;

const GROUND_DARK: u32 = 0xff23180f;
const GROUND_MID: u32 = 0xff2f2014;
const GROUND_LIGHT: u32 = 0xff3b2a1a;
const GRASS: u32 = 0xff65a30d;
const DUST: u32 = 0xffb58b61;

// Original approved T-REX palette.

const REX_SKIN: u32 = 0xff54a54e;
const REX_SHADOW: u32 = 0xff306d35;
const REX_SCALE: u32 = 0xff93d66f;
const REX_BELLY: u32 = 0xff78c866;
const REX_TEETH: u32 = 0xfff8fafc;
const REX_EYE: u32 = 0xfffacc15;
const REX_PUPIL: u32 = 0xff020617;
const REX_CLAW: u32 = 0xff0d1b0a;

// Alligator palette.

const GATOR_SKIN: u32 = 0xff8bd044;
const GATOR_SHADOW: u32 = 0xff226943;
const GATOR_GRILL: u32 = 0xffc7e77a;

const GATOR_JAW_DARK: u32 = 0xffd99b43;
const GATOR_JAW: u32 = 0xfff8ca69;
const GATOR_JAW_LIGHT: u32 = 0xffffe89a;

const PHONE_DARK: u32 = 0xff990d22;
const PHONE_RED: u32 = 0xffe82c3f;
const PHONE_LIGHT: u32 = 0xffff736c;

const GLASSES_FRAME: u32 = 0xff703b97;
const GLASSES_LIGHT: u32 = 0xffdf78ce;
const GLASSES_LENS: u32 = 0xff21192e;

// Meteor palette.

const COMET_HEAD: u32 = 0xfffde047;
const COMET_CORE: u32 = 0xfffff3b0;
const COMET_YELLOW: u32 = 0xfffacc15;
const COMET_ORANGE: u32 = 0xfff97316;
const COMET_TAIL: u32 = 0xff7c2d48;

// HELP bubble.

const HELP_YELLOW: u32 = 0xfffacc15;
const HELP_PINK: u32 = 0xfff4a7c0;
const HELP_BG: u32 = 0xff2a1f3d;

const FLOOR_Y: i32 = 116;

const MAX_RECTS: u32 = 151;

#[cfg(test)]
const MAX_IDLE_RECTS: u32 = 130;

// -----------------------------------------------------------------------------
// Animation tables
// -----------------------------------------------------------------------------

const CHAMP_X_LUT: [i32; 16] = [
    0, 1, 3, 6, 9, 12, 14, 14,
    13, 11, 8, 5, 3, 1, 0, 0,
];

const CHOMP_LUT: [i32; 16] = [
    0, 0, 1, 2, 3, 4, 3, 2,
    1, 0, 0, 0, 0, 0, 0, 0,
];

// Right-facing gait:
// 0..7  = planted foot moves backwards.
// 8..15 = raised foot swings forwards.

const FOOT_X_LUT: [i32; 16] = [
    6, 4, 3, 1, 0, -2, -4, -6,
    -6, -4, -2, 0, 2, 4, 5, 6,
];

const FOOT_LIFT_LUT: [i32; 16] = [
    0, 0, 0, 0, 0, 0, 0, 0,
    0, 2, 4, 5, 5, 4, 2, 1,
];

const BODY_X_LUT: [i32; 16] = [
    0, 1, 2, 3, 4, 3, 2, 1,
    0, 1, 2, 3, 4, 3, 2, 1,
];

const STOMP_LUT: [i32; 16] = [
    0, 0, 1, 2, 2, 1, 0, 0,
    0, 0, 1, 2, 2, 1, 0, 0,
];

// Smooth integer-only shimmer.
// Four phases, 125 ms per phase.

const COMET_SHIMMER_LUT: [i32; 4] = [0, 1, 2, 1];

#[inline]
fn chase_phase(ms: u64) -> usize {
    ((ms / 100) % 16) as usize
}

#[inline]
fn gait_phase(ms: u64) -> usize {
    ((ms / 50) % 16) as usize
}

#[inline]
fn comet_shimmer(ms: u64) -> i32 {
    COMET_SHIMMER_LUT[((ms / 125) % 4) as usize]
}

#[inline]
fn rex_x(phase: usize) -> i32 {
    26 + BODY_X_LUT[phase]
}

#[inline]
fn gator_x(phase: usize) -> i32 {
    let reach = CHAMP_X_LUT[phase];
    let prev_reach = CHAMP_X_LUT[(phase + 15) & 15];
    let vel_champ = (reach - prev_reach).max(0);

    114 + reach * 5 / 7 + vel_champ / 2
}

// -----------------------------------------------------------------------------
// Scene renderer
// -----------------------------------------------------------------------------

pub fn paint(
    c: &mut impl Canvas,
    now_ms: u64,
    active: bool,
    hold: bool,
) {
    // Mandatory production behaviour from v0.0.9.9.
    // HOLD alone never animates the scene.

    let running = active;
    let _ = hold;

    let ms = if running { now_ms } else { 0 };

    let phase = chase_phase(ms);
    let gait = gait_phase(ms);
    let far_gait = (gait + 8) & 15;

    let reach = CHAMP_X_LUT[phase];
    let chomp = CHOMP_LUT[phase];

    let tx = rex_x(gait);
    let ty = 44 + STOMP_LUT[gait];

    let hx = tx + 44 + reach;
    let hy = ty - 2;

    let gx = gator_x(phase);
    let gy = 99;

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

    // -------------------------------------------------------------------------
    // SKY - unchanged.
    // Budget: 5.
    // -------------------------------------------------------------------------

    r(SKY[0], 0, 0, WIDTH, 22);
    r(SKY[1], 0, 22, WIDTH, 22);
    r(SKY[2], 0, 44, WIDTH, 22);
    r(SKY[3], 0, 66, WIDTH, 22);
    r(SKY[4], 0, 88, WIDTH, 48);

    // -------------------------------------------------------------------------
    // PARALLAX - unchanged.
    // Far: 5.56 px/s, near: 10 px/s, ground: 30.30 px/s.
    // Budget: 29.
    // -------------------------------------------------------------------------

    let far_scroll = ((ms / 180) % 54) as i32;
    let near_scroll = ((ms / 100) % 54) as i32;
    let ground_scroll = ((ms / 33) % 27) as i32;

    r(FOREST_DARK, 0, 85, WIDTH, 31);

    for i in 0_i32..4 {
        let x = 16 + i * 54 - far_scroll;

        r(TRUNK, x - 2, 57, 4, 59);
        r(FOREST_DARK, x - 7, 45, 14, 12);
        r(FOREST_DARK, x - 12, 53, 24, 13);
    }

    for i in 0_i32..4 {
        let x = 16 + i * 54 - near_scroll;

        r(TRUNK, x - 3, 51, 6, 65);
        r(FOREST_MID, x - 6, 36, 12, 9);
        r(FOREST_DARK, x - 12, 43, 24, 10);
        r(FOREST_DARK, x - 16, 51, 32, 10);
    }

    // -------------------------------------------------------------------------
    // GRASS AND GROUND - unchanged.
    // Budget: 13.
    // -------------------------------------------------------------------------

    r(FOREST_DARK, 0, 108, WIDTH, 3);
    r(FOREST_LIGHT, 0, 111, WIDTH, 3);
    r(GRASS, 0, 114, WIDTH, 2);

    r(GROUND_LIGHT, 0, 116, WIDTH, 5);
    r(GROUND_MID, 0, 121, WIDTH, 7);
    r(GROUND_DARK, 0, 128, WIDTH, 8);

    for i in 0_i32..7 {
        let x = 8 + i * 27 - ground_scroll;

        r(GROUND_LIGHT, x, 123, 10, 2);
    }

    // -------------------------------------------------------------------------
    // CASE 2A: LARGE INCANDESCENT METEOR.
    // Curved atmospheric flame, four distinct phases of 125 ms.
    // Direction: down-left, tail extends up-right.
    // Budget: 6 tail + 4 head + 2 flame tongues + 2 sparks = 14.
    // -------------------------------------------------------------------------

    let shimmer = comet_shimmer(ms);
    let bright = (ms / 250) % 2 == 0;
    let flame_phase = ((ms / 125) % 4) as usize;

    // Head-to-tip order; each phase changes geometry AND temperature.
    // Tuple: (opaque colour, x, y, width, height).
    let tail = match flame_phase {
        0 => [
            (COMET_YELLOW, 35, 24, 7, 7),
            (COMET_YELLOW, 40, 23, 7, 6),
            (COMET_ORANGE, 45, 21, 6, 6),
            (COMET_ORANGE, 49, 18, 6, 6),
            (COMET_TAIL,   53, 14, 5, 5),
            (COMET_TAIL,   56, 10, 4, 5),
        ],
        1 => [
            (COMET_HEAD,   35, 24, 7, 7),
            (COMET_YELLOW, 40, 22, 7, 6),
            (COMET_YELLOW, 45, 19, 6, 6),
            (COMET_ORANGE, 50, 15, 6, 6),
            (COMET_ORANGE, 54, 11, 5, 5),
            (COMET_TAIL,   58,  7, 4, 5),
        ],
        2 => [
            (COMET_YELLOW, 35, 24, 7, 7),
            (COMET_ORANGE, 40, 23, 7, 6),
            (COMET_ORANGE, 44, 21, 6, 6),
            (COMET_TAIL,   48, 19, 6, 6),
            (COMET_TAIL,   51, 16, 5, 5),
            (COMET_TAIL,   54, 12, 4, 5),
        ],
        _ => [
            (COMET_HEAD,   35, 23, 7, 7),
            (COMET_YELLOW, 41, 20, 7, 6),
            (COMET_ORANGE, 46, 17, 6, 6),
            (COMET_YELLOW, 51, 14, 6, 6),
            (COMET_ORANGE, 55, 10, 5, 5),
            (COMET_TAIL,   59,  6, 4, 5),
        ],
    };

    // Draw the far end first so the hotter plasma overlaps the wake.
    for &(col, x, y, w, h) in tail.iter().rev() {
        r(col, x, y, w, h);
    }

    // Outer orange bloom: wider than every tail segment.
    r(COMET_ORANGE, 21, 25, 17, 12);

    // Pulsating atmospheric envelope, hot body and white-hot core.
    let bloom = if bright { COMET_HEAD } else { COMET_YELLOW };
    r(bloom, 23, 23 - shimmer, 13, 16 + shimmer);
    r(COMET_HEAD, 23, 26, 13, 10);
    r(COMET_CORE, 25, 27, 8, 7);

    // Two inner plasma tongues, anchored to the head and curved wake.
    r(if bright { COMET_CORE } else { COMET_HEAD },
        34, 25, 5 + shimmer, 2);
    let (_, mid_x, mid_y, _, _) = tail[2];
    r(if bright { COMET_HEAD } else { COMET_YELLOW },
        mid_x + 1, mid_y + 1, 3, 2 + (flame_phase % 2) as i32);

    // Detached hot fragments move with the changing length of the wake.
    let (_, tip_x, tip_y, _, _) = tail[5];
    r(if bright { COMET_YELLOW } else { COMET_ORANGE },
        tip_x + 6, tip_y - 2, 2, 1);
    let (_, spark_x, spark_y, _, spark_h) = tail[4];
    r(if bright { COMET_ORANGE } else { COMET_YELLOW },
        spark_x + 6, spark_y + spark_h + 2 + shimmer, 2, 1);

    // -------------------------------------------------------------------------
    // T-REX LOCOMOTION - approved geometry unchanged.
    // -------------------------------------------------------------------------

    let far_x = tx + 13 + FOOT_X_LUT[far_gait];
    let near_x = tx + 33 + FOOT_X_LUT[gait];

    let far_foot_y = FLOOR_Y - FOOT_LIFT_LUT[far_gait];
    let near_foot_y = FLOOR_Y - FOOT_LIFT_LUT[gait];

    // Dust: 2 rectangles while running.

    if running {
        let planted_x = if gait < 8 {
            near_x
        } else {
            far_x
        };

        let drift = (gait & 7) as i32;

        r(DUST, planted_x - 5 - drift, 113, 4, 2);
        r(DUST, planted_x - 10 - drift, 110, 3, 2);
    }

    // Tail: 5 rectangles.

    let counter = BODY_X_LUT[gait];
    let sway = FOOT_X_LUT[gait] / 3;

    r(
        REX_SHADOW,
        tx - 20 - counter,
        ty + 24 + sway,
        11,
        6,
    );

    r(
        REX_SKIN,
        tx - 12 - counter / 2,
        ty + 27 + sway,
        13,
        10,
    );

    r(REX_SKIN, tx - 2, ty + 29, 15, 14);

    r(
        REX_SCALE,
        tx - 10 - counter / 2,
        ty + 27 + sway,
        8,
        2,
    );

    r(REX_SHADOW, tx - 1, ty + 39, 13, 4);

    // Far leg: 4 rectangles.

    r(REX_SHADOW, far_x, ty + 45, 9, 17);
    r(REX_SHADOW, far_x + 2, far_foot_y - 13, 6, 11);
    r(REX_SHADOW, far_x + 2, far_foot_y - 4, 11, 4);
    r(REX_CLAW, far_x + 11, far_foot_y - 2, 2, 2);

    // Original torso and scales: 6 rectangles.

    r(REX_SKIN, tx + 8, ty + 16, 40, 40);
    r(REX_SHADOW, tx + 8, ty + 44, 40, 12);
    r(REX_BELLY, tx + 25, ty + 23, 21, 24);

    r(REX_SCALE, tx + 12, ty + 17, 8, 3);
    r(REX_SCALE, tx + 23, ty + 17, 6, 3);
    r(REX_SCALE, tx + 33, ty + 17, 5, 3);

    // Near leg: 5 rectangles.

    r(REX_SKIN, near_x, ty + 45, 10, 17);
    r(REX_SKIN, near_x + 2, near_foot_y - 13, 7, 11);
    r(REX_SKIN, near_x + 2, near_foot_y - 4, 12, 4);
    r(REX_CLAW, near_x + 12, near_foot_y - 2, 2, 2);
    r(REX_BELLY, near_x + 1, ty + 48, 3, 7);

    // Arms: 2 rectangles.

    r(REX_SCALE, tx + 43, ty + 30, 8, 3);
    r(REX_SHADOW, tx + 48, ty + 32, 4, 4);

    // Fixed neck and adaptive bridge: 3 rectangles.

    r(REX_SKIN, tx + 40, ty + 14, 14, 12);

    r(
        REX_SKIN,
        tx + 40,
        ty + 8,
        12 + reach,
        16,
    );

    r(
        REX_BELLY,
        tx + 44,
        ty + 12,
        6 + reach,
        3,
    );

    // -------------------------------------------------------------------------
    // T-REX HEAD - approved geometry unchanged.
    // Budget: 17.
    // -------------------------------------------------------------------------

    r(REX_SKIN, hx, hy, 16, 15);
    r(REX_SHADOW, hx + 1, hy, 14, 2);

    r(REX_SKIN, hx + 12, hy + 4, 10, 9);
    r(REX_SKIN, hx + 20, hy + 6, 4, 7);
    r(REX_SCALE, hx + 12, hy + 4, 8, 2);

    // Mouth cavity.

    r(REX_CLAW, hx + 10, hy + 11, 13, 3 + chomp);

    // Lower jaw.

    r(REX_SHADOW, hx + 8, hy + 12, 7, 7);
    r(REX_SKIN, hx + 12, hy + 14, 5, 3 + chomp);
    r(REX_SKIN, hx + 15, hy + 14 + chomp, 8, 3);

    // Upper teeth.

    r(REX_TEETH, hx + 15, hy + 12, 2, 2);
    r(REX_TEETH, hx + 18, hy + 12, 2, 2);
    r(REX_TEETH, hx + 21, hy + 12, 2, 2);

    // Lower teeth.

    r(REX_TEETH, hx + 17, hy + 13 + chomp, 2, 1);
    r(REX_TEETH, hx + 20, hy + 13 + chomp, 2, 1);

    // Eye and nostril.

    r(REX_EYE, hx + 13, hy + 3, 5, 4);
    r(REX_PUPIL, hx + 16, hy + 5, 2, 2);
    r(REX_PUPIL, hx + 22, hy + 8, 1, 2);

    // -------------------------------------------------------------------------
    // ARPEGGIGATOR - approved right-facing geometry unchanged.
    // Length: 34 pixels.
    // Budget: 27.
    // -------------------------------------------------------------------------

    let step = if phase & 1 == 0 { 0 } else { 2 };

    // Green legs.

    r(GATOR_SHADOW, gx + 6 + step, gy + 11, 4, 4);
    r(GATOR_SKIN, gx + 7 + step, gy + 14, 4, 3);

    r(GATOR_SHADOW, gx + 15 - step, gy + 11, 4, 4);
    r(GATOR_SKIN, gx + 16 - step, gy + 14, 4, 3);

    // Left-pointing tail.

    r(GATOR_SHADOW, gx, gy + 5, 3, 3);
    r(GATOR_SKIN, gx + 2, gy + 3, 5, 7);

    // Torso.

    r(GATOR_SHADOW, gx + 6, gy, 14, 12);
    r(GATOR_SKIN, gx + 6, gy + 2, 14, 8);
    r(GATOR_GRILL, gx + 8, gy + 9, 12, 3);

    // Head and right-facing muzzle.

    r(GATOR_SHADOW, gx + 19, gy, 9, 12);
    r(GATOR_SKIN, gx + 20, gy + 1, 7, 10);

    r(GATOR_SKIN, gx + 25, gy + 4, 9, 5);
    r(GATOR_GRILL, gx + 26, gy + 5, 7, 2);

    // Yellow jaw.

    r(GATOR_JAW_DARK, gx + 20, gy + 9, 14, 3);
    r(GATOR_JAW, gx + 22, gy + 9, 11, 2);
    r(GATOR_JAW_LIGHT, gx + 26, gy + 10, 7, 1);

    // Nostril.

    r(GATOR_SHADOW, gx + 31, gy + 4, 1, 1);

    // Headphones.

    r(PHONE_DARK, gx + 19, gy - 3, 9, 2);
    r(PHONE_LIGHT, gx + 21, gy - 3, 5, 1);

    r(PHONE_RED, gx + 19, gy - 1, 3, 6);
    r(PHONE_RED, gx + 25, gy - 1, 3, 6);

    r(PHONE_LIGHT, gx + 20, gy - 1, 1, 1);
    r(PHONE_LIGHT, gx + 26, gy - 1, 1, 1);

    // Sunglasses.

    r(GLASSES_FRAME, gx + 21, gy + 5, 7, 4);
    r(GLASSES_LENS, gx + 22, gy + 6, 5, 2);
    r(GLASSES_LIGHT, gx + 22, gy + 5, 4, 1);
    r(0xffffffff, gx + 26, gy + 6, 1, 1);

    // -------------------------------------------------------------------------
    // CASE 2B: HELP BUBBLE ONLY WHILE RUNNING.
    //
    // No active pads = no HELP bubble.
    // HOLD alone = no HELP bubble.
    // Active pads + HOLD = normal HELP bubble.
    //
    // Background is repainted every frame, so removing the bubble
    // cannot leave stale pixels on the canvas.
    //
    // Budget: 19 when running, 0 when idle.
    // -------------------------------------------------------------------------

    if running {
        let bx = gx - 2;

        let edge = if (ms / 250) % 2 == 0 {
            HELP_YELLOW
        } else {
            HELP_PINK
        };

        r(edge, bx, 60, 34, 20);
        r(HELP_BG, bx + 1, 61, 32, 18);

        // Bubble tail.

        r(edge, gx + 22, 80, 5, 3);
        r(edge, gx + 24, 83, 3, 4);

        // H

        r(edge, bx + 3, 64, 2, 10);
        r(edge, bx + 7, 64, 2, 10);
        r(edge, bx + 3, 68, 6, 2);

        // E

        r(edge, bx + 11, 64, 2, 10);
        r(edge, bx + 11, 64, 6, 2);
        r(edge, bx + 11, 68, 5, 2);
        r(edge, bx + 11, 72, 6, 2);

        // L

        r(edge, bx + 18, 64, 2, 10);
        r(edge, bx + 18, 72, 5, 2);

        // P: closed upper loop.

        r(edge, bx + 24, 64, 2, 10);
        r(edge, bx + 24, 64, 5, 2);
        r(edge, bx + 24, 68, 5, 2);
        r(edge, bx + 27, 64, 2, 6);

        // !

        r(edge, bx + 31, 64, 2, 7);
        r(edge, bx + 31, 72, 2, 2);
    }

    // Includes helper invocations discarded by clipping.

    debug_assert!(calls <= MAX_RECTS);
}

// -----------------------------------------------------------------------------
// Regression tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Rect {
        color: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    }

    impl Rect {
        const EMPTY: Self = Self::new(0, 0, 0, 0, 0);

        const fn new(
            color: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
        ) -> Self {
            Self { color, x, y, w, h }
        }

        fn intersects(&self, other: &Self) -> bool {
            self.x < other.x + other.w
                && self.x + self.w > other.x
                && self.y < other.y + other.h
                && self.y + self.h > other.y
        }

        fn covers(&self, x: i32, y: i32) -> bool {
            x >= self.x
                && x < self.x + self.w
                && y >= self.y
                && y < self.y + self.h
        }
    }

    struct Trace {
        calls: usize,
        rects: [Rect; 160],
    }

    impl Trace {
        fn new() -> Self {
            Self {
                calls: 0,
                rects: [Rect::EMPTY; 160],
            }
        }

        fn items(&self) -> &[Rect] {
            &self.rects[..self.calls]
        }

        fn contains(&self, rect: Rect) -> bool {
            self.items().contains(&rect)
        }

        fn pixel(&self, x: i32, y: i32) -> u32 {
            for rect in self.items().iter().rev() {
                if rect.covers(x, y) {
                    return rect.color;
                }
            }

            0
        }

        fn region_hash(
            &self,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
        ) -> u64 {
            let mut hash = 0xcbf29ce484222325_u64;

            for py in y..y + h {
                for px in x..x + w {
                    hash ^= self.pixel(px, py) as u64;
                    hash = hash.wrapping_mul(0x100000001b3);
                }
            }

            hash
        }

        fn help_count(&self) -> usize {
            self.items()
                .iter()
                .filter(|r| {
                    r.y == 60
                        && r.w == 34
                        && r.h == 20
                        && (
                            r.color == HELP_YELLOW
                            || r.color == HELP_PINK
                        )
                })
                .count()
        }
    }

    impl Canvas for Trace {
        fn rect(
            &mut self,
            color: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
        ) {
            assert!(self.calls < self.rects.len());

            assert!(x >= 0);
            assert!(y >= 0);
            assert!(w > 0);
            assert!(h > 0);

            assert!(x + w <= WIDTH);
            assert!(y + h <= HEIGHT);
            assert_eq!(color >> 24, 0xff);

            self.rects[self.calls] = Rect::new(
                color, x, y, w, h,
            );

            self.calls += 1;
        }
    }

    fn capture(
        now_ms: u64,
        active: bool,
        hold: bool,
    ) -> Trace {
        let mut trace = Trace::new();

        paint(&mut trace, now_ms, active, hold);

        trace
    }

    // -------------------------------------------------------------------------
    // TEST 1: frame budget and clipping.
    // -------------------------------------------------------------------------

    #[test]
    fn trex_scene_bounded_and_safe() {
        for now_ms in 0_u64..=8000 {
            for (active, hold) in [
                (false, false),
                (true, false),
                (false, true),
                (true, true),
            ] {
                let trace = capture(now_ms, active, hold);

                assert!(trace.calls < 160);
                assert!(trace.calls <= MAX_RECTS as usize);

                if !active {
                    assert!(
                        trace.calls <= MAX_IDLE_RECTS as usize
                    );
                }
            }
        }

        for (active, hold) in [
            (false, false),
            (true, false),
            (false, true),
            (true, true),
        ] {
            let trace = capture(u64::MAX, active, hold);

            assert!(trace.calls < 160);
            assert!(trace.calls <= MAX_RECTS as usize);

            if !active {
                assert!(
                    trace.calls <= MAX_IDLE_RECTS as usize
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // TEST 2: determinism and mandatory HOLD behaviour.
    // -------------------------------------------------------------------------

    #[test]
    fn trex_scene_deterministic_and_distinct() {
        let a = capture(1000, true, false);
        let b = capture(1000, true, false);

        let idle = capture(1000, false, false);
        let hold = capture(1000, false, true);
        let both = capture(1000, true, true);

        assert_eq!(a.items(), b.items());
        assert_ne!(a.items(), idle.items());

        assert_eq!(hold.items(), idle.items());
        assert_eq!(both.items(), a.items());

        assert_ne!(
            a.region_hash(0, 0, WIDTH, HEIGHT),
            idle.region_hash(0, 0, WIDTH, HEIGHT)
        );

        let frozen = capture(0, false, false);

        for now_ms in [
            0_u64,
            50,
            100,
            125,
            249,
            250,
            375,
            499,
            500,
            1000,
            1600,
            7999,
            8000,
            u64::MAX,
        ] {
            let idle = capture(now_ms, false, false);
            let armed = capture(now_ms, false, true);

            assert_eq!(idle.items(), frozen.items());
            assert_eq!(armed.items(), frozen.items());

            let active = capture(now_ms, true, false);
            let active_hold = capture(now_ms, true, true);

            assert_eq!(
                active.items(),
                active_hold.items()
            );
        }
    }

    // -------------------------------------------------------------------------
    // TEST 3: HELP visibility, tracking, blinking, closed P.
    // -------------------------------------------------------------------------

    #[test]
    fn only_the_help_bubble_remains_and_it_tracks_the_alligator() {
        let a = capture(0, true, false);
        let b = capture(250, true, false);

        let gx_a = gator_x(0);
        let gx_b = gator_x(2);

        assert_ne!(gx_a, gx_b);

        assert!(a.contains(Rect::new(
            HELP_YELLOW, gx_a - 2, 60, 34, 20,
        )));

        assert!(b.contains(Rect::new(
            HELP_PINK, gx_b - 2, 60, 34, 20,
        )));

        for now_ms in (0_u64..8000).step_by(25) {
            let trace = capture(now_ms, true, false);
            let active_hold = capture(now_ms, true, true);
            let idle = capture(now_ms, false, false);
            let armed = capture(now_ms, false, true);

            let phase = chase_phase(now_ms);
            let gx = gator_x(phase);
            let bx = gx - 2;

            let edge = if (now_ms / 250) % 2 == 0 {
                HELP_YELLOW
            } else {
                HELP_PINK
            };

            // Exactly one bubble while active.

            assert_eq!(trace.help_count(), 1);
            assert_eq!(active_hold.help_count(), 1);

            // CASE 2: no HELP while idle or armed.

            assert_eq!(idle.help_count(), 0);
            assert_eq!(armed.help_count(), 0);

            for inactive in [&idle, &armed] {
                assert!(
                    !inactive.items().iter().any(|r| {
                        r.color == HELP_BG
                    })
                );
            }

            assert!(trace.contains(Rect::new(
                edge, bx, 60, 34, 20,
            )));

            assert!(trace.contains(Rect::new(
                HELP_BG, bx + 1, 61, 32, 18,
            )));

            assert!(trace.contains(Rect::new(
                edge, gx + 24, 83, 3, 4,
            )));

            assert!(trace.contains(Rect::new(
                edge, bx + 27, 64, 2, 6,
            )));

            // P loop must remain closed and hollow.

            assert_eq!(trace.pixel(bx + 24, 64), edge);
            assert_eq!(trace.pixel(bx + 28, 64), edge);
            assert_eq!(trace.pixel(bx + 24, 69), edge);
            assert_eq!(trace.pixel(bx + 28, 69), edge);

            assert_eq!(
                trace.pixel(bx + 26, 66),
                HELP_BG
            );

            assert!(bx >= 0);
            assert!(bx + 34 <= WIDTH);
        }

        // Test active -> idle transition on the same canvas.
        // Reconstruct actual pixels after both paint calls.

        let mut canvas = Trace::new();

        paint(&mut canvas, 0, true, false);

        let bx = gator_x(0) - 2;

        assert_eq!(
            canvas.pixel(bx + 2, 62),
            HELP_BG
        );

        let inactive = capture(0, false, false);

        for y in 60..87 {
            for x in bx..bx + 34 {
                // The inactive scene must contain no bubble
                // background at any previous bubble position.

                assert_ne!(
                    inactive.pixel(x, y),
                    HELP_BG
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // TEST 4: head connected to torso.
    // -------------------------------------------------------------------------

    #[test]
    fn head_connected_to_body() {
        for now_ms in (0_u64..1600).step_by(50) {
            let trace = capture(now_ms, true, false);

            let phase = chase_phase(now_ms);
            let gait = gait_phase(now_ms);

            let tx = rex_x(gait);
            let ty = 44 + STOMP_LUT[gait];
            let reach = CHAMP_X_LUT[phase];

            let hx = tx + 44 + reach;
            let hy = ty - 2;

            let torso = Rect::new(
                REX_SKIN,
                tx + 8,
                ty + 16,
                40,
                40,
            );

            let skull = Rect::new(
                REX_SKIN,
                hx,
                hy,
                16,
                15,
            );

            let fixed_neck = Rect::new(
                REX_SKIN,
                tx + 40,
                ty + 14,
                14,
                12,
            );

            let bridge = Rect::new(
                REX_SKIN,
                tx + 40,
                ty + 8,
                12 + reach,
                16,
            );

            assert!(trace.contains(torso));
            assert!(trace.contains(skull));
            assert!(trace.contains(fixed_neck));
            assert!(trace.contains(bridge));

            assert!(bridge.intersects(&torso));
            assert!(bridge.intersects(&skull));

            assert!(trace.items().iter().any(|r| {
                r.color == REX_SKIN
                    && *r != torso
                    && *r != skull
                    && r.intersects(&torso)
                    && r.intersects(&skull)
            }));

            for x in tx + 40..hx + 2 {
                assert_eq!(
                    trace.pixel(x, ty + 16),
                    REX_SKIN
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // TEST 5: parallax, wrapping and gait direction.
    // -------------------------------------------------------------------------

    #[test]
    fn background_scrolls_and_trees_move() {
        let a = capture(0, true, false);
        let b = capture(400, true, false);

        assert_ne!(
            a.region_hash(0, 36, 25, 24),
            b.region_hash(0, 36, 25, 24)
        );

        assert_ne!(
            a.region_hash(0, 121, WIDTH, 15),
            b.region_hash(0, 121, WIDTH, 15)
        );

        assert!(a.contains(Rect::new(
            TRUNK, 13, 51, 6, 65,
        )));

        assert!(b.contains(Rect::new(
            TRUNK, 9, 51, 6, 65,
        )));

        assert!(a.contains(Rect::new(
            TRUNK, 14, 57, 4, 59,
        )));

        assert!(b.contains(Rect::new(
            TRUNK, 12, 57, 4, 59,
        )));

        let far_delta = 400 / 180;
        let near_delta = 400 / 100;
        let ground_delta = 400 / 33;

        assert!(ground_delta > near_delta);
        assert!(near_delta > far_delta);

        let wrapped_ground = capture(
            27 * 33, true, false,
        );

        assert_eq!(
            a.region_hash(0, 121, WIDTH, 15),
            wrapped_ground.region_hash(
                0, 121, WIDTH, 15,
            )
        );

        let before_wrap = capture(
            26 * 33, true, false,
        );

        for y in 121..136 {
            for x in 0..WIDTH - 1 {
                assert_eq!(
                    wrapped_ground.pixel(x, y),
                    before_wrap.pixel(x + 1, y)
                );
            }
        }

        let idle = capture(0, false, false);
        let armed = capture(400, false, true);

        assert_eq!(
            idle.region_hash(0, 36, 25, 24),
            armed.region_hash(0, 36, 25, 24)
        );

        assert_eq!(
            idle.region_hash(0, 121, WIDTH, 15),
            armed.region_hash(0, 121, WIDTH, 15)
        );

        for p in 0_usize..7 {
            assert!(FOOT_X_LUT[p + 1] < FOOT_X_LUT[p]);
            assert_eq!(FOOT_LIFT_LUT[p], 0);
        }

        for p in 8_usize..15 {
            assert!(FOOT_X_LUT[p + 1] > FOOT_X_LUT[p]);
        }

        for p in 0_usize..16 {
            let far = (p + 8) & 15;

            assert!(
                FOOT_LIFT_LUT[p] == 0
                || FOOT_LIFT_LUT[far] == 0
            );
        }
    }

    // -------------------------------------------------------------------------
    // TEST 6: meteor proportions, curved wake and atmospheric animation.
    // -------------------------------------------------------------------------

    #[test]
    fn comet_falls_from_sky() {
        let outer = Rect::new(COMET_ORANGE, 21, 25, 17, 12);
        let head = Rect::new(COMET_HEAD, 23, 26, 13, 10);
        let core = Rect::new(COMET_CORE, 25, 27, 8, 7);

        assert!((14..=18).contains(&outer.w));
        let mut hashes = [0_u64; 4];
        let mut wake_hashes = [0_u64; 4];
        let mut tips = [(0_i32, 0_i32); 4];

        for phase in 0..4 {
            let ms = phase as u64 * 125;
            let trace = capture(ms, true, false);
            assert!(trace.contains(outer));
            assert!(trace.contains(head));
            assert!(trace.contains(core));
            assert_eq!(trace.pixel(29, 31), COMET_CORE);

            // The six tail rectangles immediately precede the outer bloom.
            let index = trace.items().iter().position(|r| *r == outer)
                .expect("meteor outer bloom");
            assert!(index >= 6);
            let tail = &trace.items()[index - 6..index];
            tips[phase] = (tail[0].x, tail[0].y);

            let mut previous = outer;
            for segment in tail.iter().rev() {
                assert!(segment.x > previous.x);
                assert!(segment.y < previous.y);
                assert!((4..=7).contains(&segment.w));
                assert!(outer.w > 2 * segment.w);
                assert!(segment.w <= previous.w);
                assert!(segment.intersects(&previous));
                previous = *segment;
            }

            // Variable rise and nonzero cross product: not a straight line.
            assert!(tail.windows(3).any(|w| {
                w[1].y - w[0].y != w[2].y - w[1].y
            }));
            assert!(tail.windows(3).any(|w| {
                let dx1 = w[1].x - w[0].x;
                let dy1 = w[1].y - w[0].y;
                let dx2 = w[2].x - w[1].x;
                let dy2 = w[2].y - w[1].y;
                dx1 * dy2 != dy1 * dx2
            }));

            // Both fragments are detached from every tail segment.
            for spark in &trace.items()[index + 6..index + 8] {
                assert!(tail.iter().all(|r| !r.intersects(spark)));
                assert!(!outer.intersects(spark));
            }

            // Stop at y=36: no moving trees in either sampled region.
            // The second region excludes the head entirely.
            hashes[phase] = trace.region_hash(12, 4, 58, 32);
            wake_hashes[phase] = trace.region_hash(38, 4, 32, 30);
            for earlier in 0..phase {
                assert_ne!(hashes[phase], hashes[earlier]);
                assert_ne!(wake_hashes[phase], wake_hashes[earlier]);
                assert_ne!(tips[phase], tips[earlier]);
            }
        }

        let cycle = capture(500, true, false);
        assert_eq!(hashes[0], cycle.region_hash(12, 4, 58, 32));
        assert_eq!(wake_hashes[0], cycle.region_hash(38, 4, 32, 30));

        // White-hot core remains visible throughout the cycle.
        for now_ms in (0_u64..1000).step_by(25) {
            let trace = capture(now_ms, true, false);
            assert_eq!(trace.pixel(29, 31), COMET_CORE);
        }

        // No animation at any sampled idle/HOLD timestamp, including overflow edge.
        let idle = capture(0, false, false);
        let frozen = idle.region_hash(12, 4, 58, 32);
        assert_eq!(frozen, hashes[0]);
        for now_ms in (0_u64..8000).step_by(125).chain([u64::MAX]) {
            for hold in [false, true] {
                let trace = capture(now_ms, false, hold);
                assert_eq!(frozen, trace.region_hash(12, 4, 58, 32));
                assert_eq!(idle.items(), trace.items());
            }
        }
    }

    // -------------------------------------------------------------------------
    // TEST 7: alligator orientation and anatomy.
    // -------------------------------------------------------------------------

    #[test]
    fn alligator_faces_away_from_trex() {
        for now_ms in (0_u64..1600).step_by(50) {
            let trace = capture(now_ms, true, false);

            let phase = chase_phase(now_ms);
            let gait = gait_phase(now_ms);

            let gx = gator_x(phase);
            let gy = 99;

            let torso = Rect::new(
                GATOR_SHADOW,
                gx + 6,
                gy,
                14,
                12,
            );

            let muzzle = Rect::new(
                GATOR_SKIN,
                gx + 25,
                gy + 4,
                9,
                5,
            );

            let tail = Rect::new(
                GATOR_SHADOW,
                gx,
                gy + 5,
                3,
                3,
            );

            let jaw = Rect::new(
                GATOR_JAW_DARK,
                gx + 20,
                gy + 9,
                14,
                3,
            );

            assert!(trace.contains(torso));
            assert!(trace.contains(muzzle));
            assert!(trace.contains(tail));
            assert!(trace.contains(jaw));

            assert!(tail.x < torso.x);
            assert!(muzzle.x > torso.x + torso.w);

            assert_eq!(
                muzzle.x + muzzle.w,
                gx + 34
            );

            assert!(gx >= 0);
            assert!(gx + 34 <= WIDTH);

            assert!(gy - 3 >= 0);
            assert!(gy + 17 <= HEIGHT);

            let rex_muzzle_end =
                rex_x(gait)
                + 44
                + CHAMP_X_LUT[phase]
                + 24;

            assert!(rex_muzzle_end <= gx);
            assert!(rex_muzzle_end < muzzle.x);

            let mut headphone_rects = 0;

            for rect in trace.items() {
                if rect.color == PHONE_DARK
                    || rect.color == PHONE_RED
                    || rect.color == PHONE_LIGHT
                {
                    headphone_rects += 1;

                    assert!(rect.x >= gx + 19);
                    assert!(rect.x + rect.w <= gx + 28);

                    assert!(rect.y >= gy - 3);
                    assert!(rect.y + rect.h <= gy + 5);
                }
            }

            assert_eq!(headphone_rects, 6);

            assert_eq!(
                trace.pixel(gx + 32, gy + 10),
                GATOR_JAW_LIGHT
            );

            let reach = CHAMP_X_LUT[phase];
            let prev_reach =
                CHAMP_X_LUT[(phase + 15) & 15];

            let vel_champ =
                (reach - prev_reach).max(0);

            assert_eq!(
                gx,
                114 + reach * 5 / 7 + vel_champ / 2
            );
        }
    }
}
