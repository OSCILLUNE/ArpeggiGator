//! Fixed MELODY 2 phrases. No mutation, clock changes or velocity accents.
use crate::arp::{Step, StepEngine};
use crate::dsp::sanitize_f32;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum BombardinoDensity {
    #[default]
    Pulse,
    Sparse,
    Drive,
    Machine,
}
impl BombardinoDensity {
    pub const ALL: [Self; 4] = [Self::Pulse, Self::Sparse, Self::Drive, Self::Machine];
    pub const fn label(self) -> &'static str {
        ["TAXI", "CLIMB", "CRUISE", "AFTERBR"][self as usize]
    }
    pub const fn mask(self) -> &'static [u8; 16] {
        [
            b"X...X...X...X...",
            b"X..XX..XX..XX..X",
            b"X.XXX.XXX.XXX.XX",
            b"XXXXXXXXXXXXXXXX",
        ][self as usize]
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum BombardinoMelody {
    #[default]
    Sub,
    Rush,
    Tech,
    Machine,
}
impl BombardinoMelody {
    pub const ALL: [Self; 4] = [Self::Sub, Self::Rush, Self::Tech, Self::Machine];
    pub const fn label(self) -> &'static str {
        ["GLIDE", "BANK", "LOOP", "PULLUP"][self as usize]
    }
}
// Offsets in semitones relative to the pad pitch. Keep bass anchors natural.
// SUB is neutral; other phrases use only small upward intervals.
// TAXI (4/16) plays only steps 0/4/8/12, so every level must differ there.
const MELODIES: [[i8; 16]; 4] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [3, 0, 3, 0, 3, 0, 3, 0, 3, 0, 3, 0, 3, 0, 3, 0],
    [5, 2, 5, 2, 5, 2, 5, 2, 5, 2, 5, 2, 5, 2, 5, 2],
    [7, 5, 7, 5, 7, 5, 7, 5, 7, 5, 7, 5, 7, 5, 7, 5],
];
#[derive(Debug, Default)]
pub struct BombardinoAdapter {
    density: BombardinoDensity,
    melody: BombardinoMelody,
    position: usize,
    root: Option<u8>,
    velocity: f32,
    audible_next: bool,
}
impl BombardinoAdapter {
    pub fn density(&self) -> BombardinoDensity {
        self.density
    }
    pub fn melody(&self) -> BombardinoMelody {
        self.melody
    }
    pub fn set_density(&mut self, value: BombardinoDensity) {
        self.density = value;
    }
    pub fn set_melody(&mut self, value: BombardinoMelody) {
        self.melody = value;
    }
    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        self.root = Some(pad);
        self.velocity = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        self.position = 0;
        self.audible_next = true;
    }
    pub fn release(&mut self, pad: u8) {
        if self.root == Some(pad) {
            self.root = None;
        }
    }
    pub fn clear(&mut self) {
        self.root = None;
        self.position = 0;
        self.audible_next = false;
    }
    pub fn held_count(&self) -> usize {
        usize::from(self.root.is_some())
    }
    pub fn next_step(&mut self) -> Option<Step> {
        let pad = self.root?;
        let i = self.position;
        let active = self.audible_next || self.density.mask()[i] == b'X';
        let entry = self.audible_next;
        self.audible_next = false;
        self.position = (i + 1) % 16;
        Some(Step {
            pad,
            velocity: if active { self.velocity } else { 0.0 },
            transpose: if entry {
                0
            } else {
                MELODIES[self.melody as usize][i]
            },
        })
    }
}
impl StepEngine for BombardinoAdapter {
    fn held_count(&self) -> usize {
        self.held_count()
    }
    fn next_step(&mut self) -> Option<Step> {
        self.next_step()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn density_and_melody_labels_are_distinct_aviation_names() {
        let density = ["TAXI", "CLIMB", "CRUISE", "AFTERBR"];
        let melody = ["GLIDE", "BANK", "LOOP", "PULLUP"];
        for (i, d) in BombardinoDensity::ALL.iter().enumerate() {
            assert_eq!(d.label(), density[i]);
        }
        for (i, m) in BombardinoMelody::ALL.iter().enumerate() {
            assert_eq!(m.label(), melody[i]);
        }
        for d in density {
            for m in melody {
                assert_ne!(d, m);
            }
        }
    }

    #[test]
    fn fixed_distinct_phrases_and_pitch_anchors() {
        let mut phrases = Vec::new();
        for melody in BombardinoMelody::ALL {
            let mut e = BombardinoAdapter::default();
            e.set_density(BombardinoDensity::Machine);
            e.set_melody(melody);
            e.press(5, 0.8);
            let _ = e.next_step().unwrap(); // consume natural entry
            e.position = 0;
            let phrase: Vec<_> = (0..16).map(|_| e.next_step().unwrap()).collect();
            for _ in 0..8 {
                for expected in &phrase {
                    assert_eq!(e.next_step(), Some(*expected));
                }
            }
            for (i, step) in phrase.iter().enumerate() {
                assert_eq!(step.transpose, MELODIES[melody as usize][i]);
                assert!((0..=7).contains(&step.transpose));
                assert_eq!(step.pad, 5);
                assert_eq!(step.velocity, 0.8);
                if melody == BombardinoMelody::Sub {
                    assert_eq!(step.transpose, 0);
                }
            }
            assert!(!phrases.contains(&phrase));
            phrases.push(phrase);
        }
    }
    #[test]
    fn exact_density_masks_and_first_note() {
        for (density, expected) in BombardinoDensity::ALL.into_iter().zip([
            "X...X...X...X...",
            "X..XX..XX..XX..X",
            "X.XXX.XXX.XXX.XX",
            "XXXXXXXXXXXXXXXX",
        ]) {
            let mut e = BombardinoAdapter::default();
            e.set_density(density);
            e.press(3, 0.7);
            for _ in 0..3 {
                for c in expected.bytes() {
                    let s = e.next_step().unwrap();
                    assert_eq!(s.velocity, if c == b'X' { 0.7 } else { 0.0 });
                }
            }
        }
    }
    #[test]
    fn changes_at_every_position_keep_mask_and_no_restart() {
        for position in 0..16 {
            for density in BombardinoDensity::ALL {
                for melody in BombardinoMelody::ALL {
                    let mut e = BombardinoAdapter::default();
                    e.set_density(BombardinoDensity::ALL[(density as usize + 1) % 4]);
                    e.set_melody(BombardinoMelody::ALL[(melody as usize + 1) % 4]);
                    e.press(2, 0.8);
                    let _ = e.next_step().unwrap(); // consume natural entry
                    e.position = position;
                    e.set_density(density);
                    e.set_melody(melody);
                    assert_eq!(e.position, position);
                    let s = e.next_step().unwrap();
                    assert_eq!(s.pad, 2);
                    assert_eq!(s.transpose, MELODIES[melody as usize][position]);
                    assert_eq!(
                        s.velocity,
                        if density.mask()[position] == b'X' { 0.8 } else { 0.0 }
                    );
                    assert_eq!(e.position, (position + 1) % 16);
                    for offset in 1..33 {
                        // Audio callback reapplies unchanged parameters every buffer.
                        e.set_density(density);
                        e.set_melody(melody);
                        let i = (position + offset) % 16;
                        let s = e.next_step().unwrap();
                        assert_eq!(s.transpose, MELODIES[melody as usize][i]);
                        assert_eq!(
                            s.velocity,
                            if density.mask()[i] == b'X' { 0.8 } else { 0.0 }
                        );
                        assert!((0..=7).contains(&s.transpose));
                        assert_eq!(s.pad, 2);
                    }
                }
            }
        }
    }
    #[test]
    fn taxi_density_makes_every_melody_audible() {
        // TAXI mask is X...X...X...X...; B3 must be audible there.
        let mut heard = Vec::new();
        for melody in BombardinoMelody::ALL {
            let mut e = BombardinoAdapter::default();
            e.set_density(BombardinoDensity::Pulse);
            e.set_melody(melody);
            e.press(6, 0.8);
            let _ = e.next_step().unwrap(); // natural entry
            let hits: Vec<i8> = (0..4)
                .map(|_| {
                    let mut transpose = 0;
                    for _ in 0..4 {
                        let s = e.next_step().unwrap();
                        if s.velocity > 0.0 {
                            transpose = s.transpose;
                        }
                    }
                    transpose
                })
                .collect();
            if melody == BombardinoMelody::Sub {
                assert!(hits.iter().all(|&v| v == 0));
            } else {
                assert!(hits.iter().any(|&v| v > 0), "melody must sound in TAXI");
            }
            heard.push(hits);
        }
        assert!(heard.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn all_combinations_keep_pitch_gate_and_pad() {
        // Independent reference: changes to MELODIES must not silently alter the contract.
        let expected: [[i8; 16]; 4] = [
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            [3, 0, 3, 0, 3, 0, 3, 0, 3, 0, 3, 0, 3, 0, 3, 0],
            [5, 2, 5, 2, 5, 2, 5, 2, 5, 2, 5, 2, 5, 2, 5, 2],
            [7, 5, 7, 5, 7, 5, 7, 5, 7, 5, 7, 5, 7, 5, 7, 5],
        ];
        for density in BombardinoDensity::ALL {
            for melody in BombardinoMelody::ALL {
                let mut e = BombardinoAdapter::default();
                e.set_density(density);
                e.set_melody(melody);
                e.press(9, 0.7);
                let _ = e.next_step().unwrap(); // consume natural entry
                e.position = 0;
                for _ in 0..3 {
                    for i in 0..16 {
                        assert_eq!(e.position, i);
                        let s = e.next_step().unwrap();
                        assert_eq!(s.pad, 9);
                        assert_eq!(s.transpose, expected[melody as usize][i]);
                        assert!((0..=7).contains(&s.transpose));
                        assert_eq!(
                            s.velocity,
                            if density.mask()[i] == b'X' { 0.7 } else { 0.0 }
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn independent_setters_do_not_inject_extra_hit() {
        for position in 0..16 {
            for change_density in [false, true] {
                let mut e = BombardinoAdapter::default();
                e.set_density(BombardinoDensity::Sparse);
                e.set_melody(BombardinoMelody::Machine);
                e.press(7, 0.8);
                for _ in 0..16 + position {
                    e.next_step().unwrap();
                }
                assert!(!e.audible_next);
                if change_density {
                    e.set_density(BombardinoDensity::Pulse);
                } else {
                    e.set_melody(BombardinoMelody::Tech);
                }
                assert_eq!(e.position, position);
                assert!(!e.audible_next);
                let density = e.density();
                let melody = e.melody();
                e.set_density(density);
                e.set_melody(melody);
                let s = e.next_step().unwrap();
                assert_eq!(s.pad, 7);
                assert_eq!(s.transpose, MELODIES[melody as usize][position]);
                assert_eq!(
                    s.velocity,
                    if density.mask()[position] == b'X' { 0.8 } else { 0.0 }
                );
                assert_eq!(e.position, (position + 1) % 16);
                assert!(!e.audible_next);
                for offset in 1..=16 {
                    e.set_density(e.density());
                    e.set_melody(e.melody());
                    assert!(!e.audible_next);
                    let i = (position + offset) % 16;
                    let s = e.next_step().unwrap();
                    assert_eq!(s.pad, 7);
                    assert_eq!(s.transpose, MELODIES[e.melody() as usize][i]);
                    assert_eq!(
                        s.velocity,
                        if e.density().mask()[i] == b'X' { 0.8 } else { 0.0 }
                    );
                }
            }
        }
    }

    #[test]
    fn parameter_change_does_not_inject_double_hit() {
        // SHIFT+B2/B3 must not add a note outside the density mask.
        for melody in BombardinoMelody::ALL {
            for density in BombardinoDensity::ALL {
                let mut e = BombardinoAdapter::default();
                e.press(6, 0.8);
                for _ in 0..5 {
                    e.next_step().unwrap();
                }
                assert!(!e.audible_next);
                e.set_melody(melody);
                e.set_density(density);
                assert!(!e.audible_next);
                let hits: usize = (5..7)
                    .map(|i| {
                        let s = e.next_step().unwrap();
                        usize::from(s.velocity > 0.0)
                    })
                    .sum();
                let expected: usize = (5..7)
                    .map(|i| usize::from(density.mask()[i] == b'X'))
                    .sum();
                assert_eq!(hits, expected);
            }
        }
    }

    #[test]
    fn release_clear_and_invalid_pads() {
        let mut e = BombardinoAdapter::default();
        e.press(16, 0.8);
        assert_eq!(e.next_step(), None);
        e.press(2, f32::NAN);
        assert!(e.next_step().unwrap().velocity > 0.0);
        e.release(3);
        assert_eq!(e.held_count(), 1);
        e.release(2);
        assert_eq!(e.next_step(), None);
        e.press(1, 0.8);
        e.clear();
        assert_eq!(e.held_count(), 0);
    }
}
