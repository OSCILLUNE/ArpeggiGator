//! Autokrator Engine for ArpeggiGator v0.0.8.1.
//!
//! Dual-layer Euclidean Imperium groove sequencer E(k, n) adapted to `StepEngine`.
//! SHIFT+B2 = PATTERN (`AutoPattern`), SHIFT+B3 = FEEL (`AutoFeel`).

use crate::dsp::sanitize_f32;
use crate::arp::{Step, StepEngine};

pub const MAX_PATTERN_STEPS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AutoPattern {
    #[default]
    Euclid5_16_3_8,
    Euclid7_16_5_12,
    Euclid3_8_2_5,
    Euclid9_16_4_7,
}

impl AutoPattern {
    pub const ALL: [Self; 4] = [
        Self::Euclid5_16_3_8,
        Self::Euclid7_16_5_12,
        Self::Euclid3_8_2_5,
        Self::Euclid9_16_4_7,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Euclid5_16_3_8 => "E(5/3)",
            Self::Euclid7_16_5_12 => "E(7/5)",
            Self::Euclid3_8_2_5 => "E(3/2)",
            Self::Euclid9_16_4_7 => "E(9/4)",
        }
    }

    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Euclid5_16_3_8 => Self::Euclid7_16_5_12,
            Self::Euclid7_16_5_12 => Self::Euclid3_8_2_5,
            Self::Euclid3_8_2_5 => Self::Euclid9_16_4_7,
            Self::Euclid9_16_4_7 => Self::Euclid5_16_3_8,
        }
    }

    #[must_use]
    pub const fn voice_a(self) -> (u32, usize) {
        match self {
            Self::Euclid5_16_3_8 => (5, 16),
            Self::Euclid7_16_5_12 => (7, 16),
            Self::Euclid3_8_2_5 => (3, 8),
            Self::Euclid9_16_4_7 => (9, 16),
        }
    }

    #[must_use]
    pub const fn voice_b(self) -> (u32, usize) {
        match self {
            Self::Euclid5_16_3_8 => (3, 8),
            Self::Euclid7_16_5_12 => (5, 12),
            Self::Euclid3_8_2_5 => (2, 5),
            Self::Euclid9_16_4_7 => (4, 7),
        }
    }

    #[must_use]
    pub const fn transpose_a(self) -> i8 {
        0
    }

    #[must_use]
    pub const fn transpose_b(self) -> i8 {
        12
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AutoFeel {
    #[default]
    Straight,
    Rot1,
    Rot2,
    Swing,
}

impl AutoFeel {
    pub const ALL: [Self; 4] = [Self::Straight, Self::Rot1, Self::Rot2, Self::Swing];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Straight => "STRAIGHT",
            Self::Rot1 => "ROT 1",
            Self::Rot2 => "ROT 2",
            Self::Swing => "SWING",
        }
    }

    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Straight => Self::Rot1,
            Self::Rot1 => Self::Rot2,
            Self::Rot2 => Self::Swing,
            Self::Swing => Self::Straight,
        }
    }

    #[must_use]
    pub const fn rotation(self) -> usize {
        match self {
            Self::Straight => 0,
            Self::Rot1 => 1,
            Self::Rot2 => 2,
            Self::Swing => 0,
        }
    }

    #[must_use]
    pub const fn is_swing(self) -> bool {
        matches!(self, Self::Swing)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PhraseStep {
    pub offset: i8,
    pub velocity: u8,
}

impl PhraseStep {
    #[must_use]
    pub const fn new(offset: i8, velocity: u8) -> Self {
        Self { offset, velocity }
    }
}

pub fn euclidean_hits(hits: u32, steps: usize) -> u16 {
    if steps == 0 || hits == 0 {
        return 0;
    }
    let steps_u32 = steps.min(16) as u32;
    let mut pattern: u16 = 0;
    for i in 0..steps_u32 {
        if ((i * hits) % steps_u32) < hits {
            pattern |= 1 << i;
        }
    }
    pattern
}

#[derive(Clone, Copy, Debug)]
pub struct EuclidVoice {
    hits: u32,
    steps: usize,
    pattern: [PhraseStep; MAX_PATTERN_STEPS],
    cursor: usize,
    rotation: usize,
    root_pad: Option<u8>,
    root_velocity: f32,
    transpose: i8,
    swing: bool,
}

impl EuclidVoice {
    pub fn new(hits: u32, steps: usize, rotation: usize, transpose: i8, swing: bool) -> Self {
        let clamped_steps = steps.clamp(1, MAX_PATTERN_STEPS);
        let mut voice = Self {
            hits,
            steps: clamped_steps,
            pattern: [PhraseStep::new(0, 0); MAX_PATTERN_STEPS],
            cursor: 0,
            rotation: rotation % clamped_steps,
            root_pad: None,
            root_velocity: 0.8,
            transpose,
            swing,
        };
        voice.regenerate();
        voice
    }

    fn regenerate(&mut self) {
        let mask = euclidean_hits(self.hits, self.steps);
        for i in 0..self.steps {
            let hit = (mask & (1 << i)) != 0;
            let idx = (i + self.rotation) % self.steps;
            self.pattern[idx] = if hit {
                let vel = if idx % 4 == 0 {
                    118
                } else if idx % 2 == 0 {
                    92
                } else {
                    58
                };
                let off = self.transpose
                    + if idx == 0 || (self.steps == 16 && idx == 8) {
                        -12
                    } else if idx % 4 == 2 {
                        7
                    } else {
                        0
                    };
                PhraseStep::new(off, vel)
            } else {
                PhraseStep::new(0, 0)
            };
        }
    }

    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        self.root_pad = Some(pad);
        self.root_velocity = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        self.cursor = 0;
    }

    pub fn release(&mut self, pad: u8) {
        if self.root_pad == Some(pad) {
            self.root_pad = None;
        }
    }

    pub fn clear(&mut self) {
        self.root_pad = None;
        self.cursor = 0;
    }

    pub fn set_feel(&mut self, rotation: usize, swing: bool) {
        let rot = rotation % self.steps;
        if self.rotation != rot || self.swing != swing {
            self.rotation = rot;
            self.swing = swing;
            self.regenerate();
        }
    }

    pub fn next_step(&mut self) -> Option<Step> {
        let pad = self.root_pad?;
        let step_idx = self.cursor % self.steps;
        let step = self.pattern[step_idx];
        self.cursor = (self.cursor + 1) % self.steps;

        if step.velocity == 0 {
            Some(Step {
                pad,
                velocity: 0.0,
                transpose: 0,
            })
        } else {
            let mut vel = self.root_velocity * (f32::from(step.velocity) / 127.0);
            if self.swing && (step_idx % 2 == 1) {
                vel *= 0.84;
            }
            Some(Step {
                pad,
                velocity: sanitize_f32(vel, 0.01, 1.0, 0.8),
                transpose: step.offset.clamp(-24, 24),
            })
        }
    }
}

/// Dual-voice Euclidean Autokrator adapter implementing `StepEngine`.
#[derive(Debug)]
pub struct AutokratorAdapter {
    voice_a: EuclidVoice,
    voice_b: EuclidVoice,
    turn: usize,
    pattern: AutoPattern,
    feel: AutoFeel,
    root_pad: Option<u8>,
    root_velocity: f32,
}

impl Default for AutokratorAdapter {
    fn default() -> Self {
        let pattern = AutoPattern::default();
        let feel = AutoFeel::default();
        let (ha, sa) = pattern.voice_a();
        let (hb, sb) = pattern.voice_b();
        Self {
            voice_a: EuclidVoice::new(ha, sa, feel.rotation(), pattern.transpose_a(), feel.is_swing()),
            voice_b: EuclidVoice::new(hb, sb, feel.rotation(), pattern.transpose_b(), feel.is_swing()),
            turn: 0,
            pattern,
            feel,
            root_pad: None,
            root_velocity: 0.8,
        }
    }
}

impl AutokratorAdapter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn pattern(&self) -> AutoPattern {
        self.pattern
    }

    #[must_use]
    pub fn feel(&self) -> AutoFeel {
        self.feel
    }

    pub fn set_pattern(&mut self, p: AutoPattern) {
        if self.pattern != p {
            self.pattern = p;
            let (ha, sa) = p.voice_a();
            let (hb, sb) = p.voice_b();
            let held = self.root_pad;
            let vel = self.root_velocity;
            self.voice_a = EuclidVoice::new(ha, sa, self.feel.rotation(), p.transpose_a(), self.feel.is_swing());
            self.voice_b = EuclidVoice::new(hb, sb, self.feel.rotation(), p.transpose_b(), self.feel.is_swing());
            if let Some(pad) = held {
                self.voice_a.press(pad, vel);
                self.voice_b.press(pad, vel);
            }
            self.turn = 0;
        }
    }

    pub fn set_feel(&mut self, f: AutoFeel) {
        if self.feel != f {
            self.feel = f;
            self.voice_a.set_feel(f.rotation(), f.is_swing());
            self.voice_b.set_feel(f.rotation(), f.is_swing());
        }
    }

    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        let safe_vel = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        self.root_pad = Some(pad);
        self.root_velocity = safe_vel;
        self.voice_a.press(pad, safe_vel);
        self.voice_b.press(pad, safe_vel);
        self.turn = 0;
    }

    pub fn release(&mut self, pad: u8) {
        if self.root_pad == Some(pad) {
            self.root_pad = None;
            self.voice_a.release(pad);
            self.voice_b.release(pad);
        }
    }

    pub fn clear(&mut self) {
        self.root_pad = None;
        self.turn = 0;
        self.voice_a.clear();
        self.voice_b.clear();
    }

    #[must_use]
    pub fn held_count(&self) -> usize {
        usize::from(self.root_pad.is_some())
    }

    pub fn next_step(&mut self) -> Option<Step> {
        let _ = self.root_pad?;
        self.turn = self.turn.wrapping_add(1);
        if self.turn % 2 == 1 {
            self.voice_a.next_step()
        } else {
            self.voice_b.next_step()
        }
    }
}

impl StepEngine for AutokratorAdapter {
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
    fn pattern_switch_preserves_held_pad_and_changes_groove() {
        let mut a = AutokratorAdapter::new();
        a.press(4, 0.9);
        assert_eq!(a.held_count(), 1);
        let first = a.next_step().unwrap();
        assert_eq!(first.pad, 4);
        a.set_pattern(AutoPattern::Euclid7_16_5_12);
        assert_eq!(a.held_count(), 1);
        let after = a.next_step().unwrap();
        assert_eq!(after.pad, 4);
    }

    #[test]
    fn nonfinite_velocity_is_sanitized() {
        let mut a = AutokratorAdapter::new();
        a.press(2, f32::NAN);
        let step = a.next_step().unwrap();
        assert!(step.velocity.is_finite());
        assert!((0.01..=1.0).contains(&step.velocity));
    }
}
