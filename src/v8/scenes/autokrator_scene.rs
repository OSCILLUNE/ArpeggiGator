//! AUTOKRATOR Scene: Military Dictator Alligator with Cat & Missile Silos.
//! Procedural scene with rocket launches, dictator gator with mustache in 3/4 profile,
//! cat companion on detonator box, and anime/manga comic countdown 3 -> 2 -> 1 -> "67 !!!".
//! Viewport: 160×136, zero allocation, deterministic, UI thread only.

use super::{Canvas, HEIGHT, WIDTH};

const SKY: u32 = 0xff172638;
const HORIZON: u32 = 0xff334552;
const GROUND: u32 = 0xff303a32;
const SILO: u32 = 0xff68716c;
const SILO_DARK: u32 = 0xff414b48;
const STEEL: u32 = 0xffbec9c4;
const SMOKE: u32 = 0xff89948c;
const RED: u32 = 0xffe44337;
const DARK_RED: u32 = 0xff922c30;
const ORANGE: u32 = 0xffff8b32;
const YELLOW: u32 = 0xffffdc69;
const GOLD: u32 = 0xffe9bc55;
const INK: u32 = 0xff171d22;
const SKIN: u32 = 0xff81a65c;
const SKIN_DARK: u32 = 0xff4a713e;
const OLIVE: u32 = 0xff586344;
const OLIVE_LIGHT: u32 = 0xff78835a;
const CREAM: u32 = 0xffffedc4;
const CAT: u32 = 0xffd7a06b;
const CAT_DARK: u32 = 0xff956441;
const PANEL: u32 = 0xff525e68;

// Clip every primitive to the 160 × 136 viewport.
fn block(c: &mut impl Canvas, color: u32, x: i32, y: i32, w: i32, h: i32) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w).min(WIDTH);
    let y1 = (y + h).min(HEIGHT);
    if x0 < x1 && y0 < y1 {
        c.rect(color, x0, y0, x1 - x0, y1 - y0);
    }
}

// Three-column, five-row glyphs; contiguous pixels share one rectangle.
fn glyph(c: &mut impl Canvas, rows: [u8; 5], x: i32, y: i32, scale: i32) {
    for (row, bits) in rows.into_iter().enumerate() {
        let mut col = 0;
        while col < 3 {
            if bits & (1 << (2 - col)) == 0 {
                col += 1;
                continue;
            }
            let start = col;
            col += 1;
            while col < 3 && bits & (1 << (2 - col)) != 0 {
                col += 1;
            }
            block(
                c,
                CREAM,
                x + start * scale,
                y + row as i32 * scale,
                (col - start) * scale,
                scale,
            );
        }
    }
}

fn rocket(c: &mut impl Canvas, x: i32, phase: u64, running: bool) {
    let rise = if running { (phase * 78 / 2400) as i32 } else { 0 };
    let y = 69 - rise;

    // Open silo, launch collar and segmented concrete base.
    block(c, SILO_DARK, x - 8, 91, 26, 23);
    block(c, SILO, x - 10, 88, 30, 5);
    block(c, INK, x - 3, 89, 16, 4);

    if running {
        let flicker = ((phase / 70) % 3) as i32;
        block(c, RED, x - 5, y + 24, 20, 20 + flicker * 3);
        block(c, ORANGE, x - 2, y + 24, 14, 17 + flicker * 2);
        block(c, YELLOW, x + 2, y + 23, 6, 15 + flicker);
        block(c, CREAM, x + 4, y + 24, 2, 8);

        let puff = ((phase / 120) % 3) as i32;
        block(c, SMOKE, x - 13 - puff, 99, 17, 9);
        block(c, STEEL, x - 7, 94 - puff, 13, 9);
        block(c, SMOKE, x + 8, 96, 16 + puff, 10);
    }

    block(c, STEEL, x, y + 6, 10, 21);
    block(c, CREAM, x + 1, y + 7, 3, 16);
    block(c, RED, x + 3, y, 4, 3);
    block(c, RED, x + 1, y + 3, 8, 4);
    block(c, DARK_RED, x - 3, y + 20, 3, 9);
    block(c, DARK_RED, x + 10, y + 20, 3, 9);
    block(c, INK, x + 2, y + 26, 6, 3);
}

/// Fixed-size procedural scene: no heap allocation, no floating point.
/// At most 146 rect() calls per frame, including the largest caption.
/// Animation is driven by UI time, not by an audio/BPM clock.
pub fn paint(c: &mut impl Canvas, now_ms: u64, active: bool, hold: bool) {
    // 0.0.9.9: HOLD without pads must freeze the stage (Variant S).
    let running = active;
    let _ = hold;
    let anim_ms = if running { now_ms } else { 0 };
    let cycle = anim_ms % 3200;
    let stage = (cycle / 800) as usize;
    let impact = running && stage == 3 && cycle % 800 < 180;
    let bob = if running { ((anim_ms / 240) % 2) as i32 } else { 0 };

    // Opaque background.
    block(c, SKY, 0, 0, 160, 136);
    block(c, HORIZON, 0, 76, 160, 40);
    block(c, GROUND, 0, 113, 160, 23);
    block(c, SILO_DARK, 0, 75, 160, 3);
    block(c, GOLD, 7, 9, 2, 2);
    block(c, STEEL, 44, 17, 2, 2);
    block(c, STEEL, 80, 8, 2, 2);

    let phase = anim_ms % 2400;
    rocket(c, 16, phase, running);
    rocket(c, 79, (phase + 1100) % 2400, running);

    // Alligator: tail behind the uniform, facing right in three-quarter view.
    block(c, SKIN_DARK, 18, 108 + bob, 31, 10);
    block(c, SKIN, 12, 111 + bob, 18, 6);
    block(c, SKIN_DARK, 6, 110 + bob, 10, 4);
    for i in 0..4 {
        block(c, GOLD, 20 + i * 7, 105 + bob, 4, 4);
    }

    // Boots, trousers, shaded torso and forward arm.
    block(c, INK, 42, 124, 18, 7);
    block(c, INK, 65, 124, 20, 7);
    block(c, OLIVE, 46, 109 + bob, 12, 17 - bob);
    block(c, OLIVE_LIGHT, 65, 109 + bob, 12, 17 - bob);
    block(c, INK, 40, 76 + bob, 39, 38);
    block(c, OLIVE, 43, 78 + bob, 31, 32);
    block(c, OLIVE_LIGHT, 64, 79 + bob, 10, 31);
    block(c, OLIVE, 75, 84 + bob, 9, 23);
    block(c, SKIN, 77, 104 + bob, 9, 7);
    block(c, GOLD, 40, 78 + bob, 14, 5);
    block(c, GOLD, 69, 78 + bob, 14, 5);
    block(c, INK, 44, 106 + bob, 31, 5);
    block(c, GOLD, 60, 106 + bob, 6, 5);
    block(c, GOLD, 55, 90 + bob, 4, 6);
    block(c, RED, 62, 88 + bob, 5, 3);
    block(c, GOLD, 63, 92 + bob, 3, 5);

    // Broad head, projecting toothed muzzle and heavy moustache.
    block(c, INK, 44, 48 + bob, 33, 29);
    block(c, SKIN_DARK, 47, 50 + bob, 27, 25);
    block(c, SKIN, 57, 53 + bob, 19, 22);
    block(c, INK, 70, 59 + bob, 29, 19);
    block(c, SKIN, 71, 60 + bob, 26, 9);
    block(c, SKIN_DARK, 72, 73 + bob, 24, 5);
    block(c, INK, 91, 62 + bob, 3, 2);
    block(c, CREAM, 63, 54 + bob, 8, 5);
    block(c, INK, 68, 54 + bob, 3, 5);
    for i in 0..4 {
        block(c, CREAM, 73 + i * 6, 69 + bob, 3, 3);
    }
    block(c, INK, 65, 63 + bob, 20, 5);
    block(c, INK, 60, 65 + bob, 10, 6);
    block(c, INK, 82, 65 + bob, 9, 6);

    // Sloping red beret and insignia.
    block(c, DARK_RED, 43, 47 + bob, 35, 5);
    block(c, RED, 45, 39 + bob, 28, 9);
    block(c, RED, 51, 36 + bob, 19, 4);
    block(c, GOLD, 64, 41 + bob, 5, 5);

    // Cat companion: angular ears and a visibly curled tail.
    block(c, CAT_DARK, 143, 91, 6, 23);
    block(c, CAT, 146, 88, 9, 5);
    block(c, CAT, 152, 92, 4, 10);
    block(c, CAT, 148, 100, 7, 4);
    block(c, INK, 116, 84, 27, 32);
    block(c, CAT_DARK, 119, 86, 21, 27);
    block(c, INK, 111, 65, 31, 26);
    block(c, INK, 112, 58, 5, 10);
    block(c, INK, 137, 58, 5, 10);
    block(c, CAT, 114, 62, 4, 9);
    block(c, CAT, 135, 62, 4, 9);
    block(c, CAT, 114, 69, 25, 19);
    block(c, CREAM, 118, 74, 5, 4);
    block(c, CREAM, 131, 74, 5, 4);
    block(c, INK, 120, 74, 2, 4);
    block(c, INK, 132, 74, 2, 4);
    block(c, CREAM, 121, 80, 12, 7);
    block(c, DARK_RED, 125, 80, 4, 3);
    block(c, INK, 127, 83, 1, 4);
    block(c, CREAM, 106, 80, 13, 1);
    block(c, CREAM, 108, 84, 11, 1);
    block(c, CREAM, 135, 80, 13, 1);
    block(c, CREAM, 135, 84, 11, 1);

    // Detonator console; the moving paw touches the button cap.
    block(c, INK, 104, 108, 44, 23);
    block(c, PANEL, 107, 110, 38, 18);
    block(c, GOLD, 110, 118, 6, 3);
    block(c, DARK_RED, 119, 105, 23, 8);
    let push = if impact { 3 } else { 0 };
    block(c, RED, 121, 100 + push, 19, 8 - push);
    block(c, ORANGE, 123, 100 + push, 12, 2);
    block(c, CAT_DARK, 131, 90, 7, 9 + push);
    block(c, CAT, 125, 97 + push, 12, 5);

    if running {
        // Caption plate keeps the glyphs legible against launch effects.
        block(c, INK, 94, 15, 65, 38);
        if stage < 3 {
            const COUNTDOWN: [[u8; 5]; 3] = [
                [0b111, 0b001, 0b111, 0b001, 0b111], // 3
                [0b111, 0b001, 0b111, 0b100, 0b111], // 2
                [0b010, 0b110, 0b010, 0b010, 0b111], // 1
            ];
            glyph(c, COUNTDOWN[stage], 123, 25, 2);
        } else {
            // Larger “67 !!!”, shaken as one coherent comic caption.
            let shake = ((anim_ms / 55) % 3) as i32 - 1;
            let x = 97 + shake;
            let y = 25 + ((anim_ms / 80) % 2) as i32;
            glyph(c, [0b111, 0b100, 0b111, 0b101, 0b111], x, y, 3);
            glyph(c, [0b111, 0b001, 0b010, 0b010, 0b010], x + 12, y - 2, 3);
            for i in 0..3 {
                glyph(
                    c,
                    [0b010, 0b010, 0b010, 0b000, 0b010],
                    x + 27 + i * 10,
                    y - (i & 1) * 2,
                    3,
                );
            }
            block(c, YELLOW, 96, 19, 8, 2);
            block(c, RED, 151, 43, 7, 3);
            block(c, YELLOW, 107, 45, 3, 6);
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
    fn autokrator_scene_bounded_and_safe() {
        for time in (0..5000).step_by(43).chain([u64::MAX]) {
            for (active, hold) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut a = Audit { calls: 0, hash: 0 };
                paint(&mut a, time, active, hold);
                assert!(a.calls < 160, "Too many rect calls: {}", a.calls);
            }
        }
    }

    #[test]
    fn autokrator_scene_deterministic_and_distinct() {
        let mut a = Audit { calls: 0, hash: 0 };
        let mut b = Audit { calls: 0, hash: 0 };
        paint(&mut a, 9999, true, false);
        paint(&mut b, 9999, true, false);
        assert_eq!(a.hash, b.hash);

        let mut idle = Audit { calls: 0, hash: 0 };
        paint(&mut idle, 9999, false, false);
        assert_ne!(a.hash, idle.hash);
    }
}
