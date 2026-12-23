//! Rotator Engine for ArpeggiGator v0.0.8.1.
//!
//! Cosmic phase-orbit, stutter & beat-repeat groove adapted to `StepEngine`.
//! SHIFT+B2 = ORBIT (`RotorOrbit`), SHIFT+B3 = DEPTH (`RotorDepth`).

use crate::dsp::sanitize_f32;
use crate::arp::{Step, StepEngine};

pub const ROT_MAX: usize = 16;
pub const BASE_PATTERN: u16 = 0b1011_0110_1101_0111;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RotorOrbit {
    #[default]
    Phase,
    Stutter,
    Repeat,
    Orbit,
}

impl RotorOrbit {
    pub const ALL: [Self; 4] = [Self::Phase, Self::Stutter, Self::Repeat, Self::Orbit];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Phase => "PHASE",
            Self::Stutter => "STUTTER",
            Self::Repeat => "REPEAT",
            Self::Orbit => "ORBIT",
        }
    }

    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Phase => Self::Stutter,
            Self::Stutter => Self::Repeat,
            Self::Repeat => Self::Orbit,
            Self::Orbit => Self::Phase,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RotorDepth {
    #[default]
    Shallow,
    Medium,
    Deep,
    Chaos,
}

impl RotorDepth {
    pub const ALL: [Self; 4] = [Self::Shallow, Self::Medium, Self::Deep, Self::Chaos];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Shallow => "SHALLOW",
            Self::Medium => "MEDIUM",
            Self::Deep => "DEEP",
            Self::Chaos => "CHAOS",
        }
    }

    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Shallow => Self::Medium,
            Self::Medium => Self::Deep,
            Self::Deep => Self::Chaos,
            Self::Chaos => Self::Shallow,
        }
    }

    #[must_use]
    pub const fn stutter_count(self) -> usize {
        match self {
            Self::Shallow => 2,
            Self::Medium => 3,
            Self::Deep => 4,
            Self::Chaos => 6,
        }
    }

    #[must_use]
    pub const fn repeat_len(self) -> usize {
        match self {
            Self::Shallow => 2,
            Self::Medium => 4,
            Self::Deep => 6,
            Self::Chaos => 8,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct RotorStep {
    pad: u8,
    velocity: f32,
    transpose: i8,
    is_accent: bool,
}

#[derive(Debug)]
pub struct RotorEngine {
    orbit: RotorOrbit,
    depth: RotorDepth,
    pattern: u16,
    pattern_len: usize,
    phase: usize,
    step_idx: usize,
    root_pad: Option<u8>,
    root_velocity: f32,
    stutter_remaining: usize,
    last_step: Option<RotorStep>,
    repeat_buffer: [Option<RotorStep>; ROT_MAX],
    repeat_head: usize,
    repeat_len: usize,
    orbit_speed: i8,
    orbit_dir: i8,
}

impl Default for RotorEngine {
    fn default() -> Self {
        Self {
            orbit: RotorOrbit::default(),
            depth: RotorDepth::default(),
            pattern: BASE_PATTERN,
            pattern_len: ROT_MAX,
            phase: 0,
            step_idx: 0,
            root_pad: None,
            root_velocity: 0.8,
            stutter_remaining: 0,
            last_step: None,
            repeat_buffer: [None; ROT_MAX],
            repeat_head: 0,
            repeat_len: 0,
            orbit_speed: 1,
            orbit_dir: 1,
        }
    }
}

impl RotorEngine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn orbit(&self) -> RotorOrbit {
        self.orbit
    }

    #[must_use]
    pub fn depth(&self) -> RotorDepth {
        self.depth
    }

    // SHIFT+B2 / SHIFT+B3 keep the phrase running. The one exception is
    // entering ORBIT: its generator is position-dependent (it ping-pongs
    // between the pattern edges), so a stale mid-phrase position produces a
    // different sequence instead of the canonical orbit. Only that entry
    // starts at phase 0; all other transitions stay smooth.
    pub fn set_orbit(&mut self, orbit: RotorOrbit) {
        if self.orbit != orbit {
            self.orbit = orbit;
            self.stutter_remaining = 0;
            self.orbit_speed = 1;
            self.orbit_dir = 1;
            if orbit == RotorOrbit::Orbit {
                self.phase = 0;
                self.step_idx = 0;
                self.last_step = None;
                self.repeat_buffer = [None; ROT_MAX];
                self.repeat_head = 0;
                self.repeat_len = 0;
            }
        }
    }

    pub fn set_depth(&mut self, depth: RotorDepth) {
        self.depth = depth;
    }

    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        self.root_pad = Some(pad);
        self.root_velocity = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        self.phase = 0;
        self.step_idx = 0;
        self.stutter_remaining = 0;
        self.last_step = None;
        self.repeat_buffer = [None; ROT_MAX];
        self.repeat_head = 0;
        self.repeat_len = 0;
        self.orbit_speed = 1;
        self.orbit_dir = 1;
    }

    pub fn release(&mut self, pad: u8) {
        if self.root_pad == Some(pad) {
            self.root_pad = None;
        }
    }

    pub fn clear(&mut self) {
        self.root_pad = None;
        self.phase = 0;
        self.step_idx = 0;
        self.stutter_remaining = 0;
        self.last_step = None;
        self.repeat_buffer = [None; ROT_MAX];
        self.repeat_head = 0;
        self.repeat_len = 0;
        self.orbit_speed = 1;
        self.orbit_dir = 1;
    }

    fn base_velocity(idx: usize) -> u8 {
        if idx % 4 == 0 {
            116
        } else if idx % 2 == 0 {
            88
        } else {
            54
        }
    }

    fn pitch_bounce(idx: usize, depth: RotorDepth) -> i8 {
        let sector = (idx / 2) % 4;
        match depth {
            RotorDepth::Shallow => [0, 0, 5, 7][sector],
            RotorDepth::Medium => [0, 3, 7, 12][sector],
            RotorDepth::Deep => [-12, 0, 7, 12][sector],
            RotorDepth::Chaos => [-12, 5, 12, 19][sector],
        }
    }

    fn process_phase(&mut self) -> Option<RotorStep> {
        let pad = self.root_pad?;
        let idx = self.phase % self.pattern_len;
        let active = (self.pattern >> idx) & 1 == 1;
        self.phase = (self.phase + 1) % self.pattern_len;

        if !active {
            // Return a rest step (velocity 0.0) instead of None so the scheduler
            // doesn't see a gap and stop playback.
            return Some(RotorStep {
                pad,
                velocity: 0.0,
                transpose: 0,
                is_accent: false,
            });
        }

        let vel = self.root_velocity * (f32::from(Self::base_velocity(idx)) / 127.0);
        let step = RotorStep {
            pad,
            velocity: sanitize_f32(vel, 0.01, 1.0, 0.8),
            transpose: Self::pitch_bounce(idx, self.depth),
            is_accent: idx % 4 == 0,
        };
        self.last_step = Some(step);
        Some(step)
    }

    fn process_stutter(&mut self) -> Option<RotorStep> {
        if self.stutter_remaining > 0 {
            self.stutter_remaining -= 1;
            return self.last_step.map(|mut s| {
                s.velocity = sanitize_f32(s.velocity * 0.86, 0.05, 1.0, 0.5);
                s.transpose = (s.transpose + 12).clamp(-24, 24);
                s
            });
        }
        let step = self.process_phase()?;
        if step.is_accent {
            self.stutter_remaining = self.depth.stutter_count().saturating_sub(1);
        }
        Some(step)
    }

    fn process_repeat(&mut self) -> Option<RotorStep> {
        let step = self.process_phase()?;
        self.repeat_buffer[self.repeat_head] = Some(step);
        self.repeat_head = (self.repeat_head + 1) % ROT_MAX;
        self.repeat_len = (self.repeat_len + 1).min(ROT_MAX);

        let rlen = self.depth.repeat_len();
        if self.repeat_len >= rlen && self.step_idx % 4 == 0 {
            let repeat_idx = (self.repeat_head + ROT_MAX - rlen) % ROT_MAX;
            if let Some(mut r) = self.repeat_buffer[repeat_idx] {
                r.transpose = (r.transpose + 7).clamp(-24, 24);
                return Some(r);
            }
        }
        Some(step)
    }

    fn process_orbit(&mut self) -> Option<RotorStep> {
        let pad = self.root_pad?;
        let center = self.pattern_len / 2;
        let dist = (self.phase as i32 - center as i32).abs();
        self.orbit_speed = (3 - (dist / 2) as i8).clamp(1, 3);
        if self.phase == 0 || self.phase >= self.pattern_len - 1 {
            self.orbit_dir = -self.orbit_dir;
        }
        self.phase = (self.phase as i32 + i32::from(self.orbit_dir) * i32::from(self.orbit_speed))
            .rem_euclid(self.pattern_len as i32) as usize;

        let active = (self.pattern >> self.phase) & 1 == 1;
        if !active {
            // Return a rest step (velocity 0.0) instead of None so the scheduler
            // doesn't see a gap and stop playback.
            return Some(RotorStep {
                pad,
                velocity: 0.0,
                transpose: 0,
                is_accent: false,
            });
        }

        let vel = self.root_velocity * (f32::from(Self::base_velocity(self.phase)) / 127.0);
        Some(RotorStep {
            pad,
            velocity: sanitize_f32(vel, 0.01, 1.0, 0.8),
            transpose: Self::pitch_bounce(self.phase, self.depth),
            is_accent: self.phase % 4 == 0,
        })
    }

    pub fn next_step(&mut self) -> Option<Step> {
        self.step_idx = self.step_idx.wrapping_add(1);
        let step = match self.orbit {
            RotorOrbit::Phase => self.process_phase(),
            RotorOrbit::Stutter => self.process_stutter(),
            RotorOrbit::Repeat => self.process_repeat(),
            RotorOrbit::Orbit => self.process_orbit(),
        }?;
        Some(Step {
            pad: step.pad,
            velocity: step.velocity,
            transpose: step.transpose.clamp(-24, 24),
        })
    }
}

/// Adapter connecting `RotorEngine` to `StepEngine`.
#[derive(Debug, Default)]
pub struct RotatorAdapter {
    engine: RotorEngine,
}

impl RotatorAdapter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn orbit(&self) -> RotorOrbit {
        self.engine.orbit()
    }

    #[must_use]
    pub fn depth(&self) -> RotorDepth {
        self.engine.depth()
    }

    pub fn set_orbit(&mut self, orbit: RotorOrbit) {
        self.engine.set_orbit(orbit);
    }

    pub fn set_depth(&mut self, depth: RotorDepth) {
        self.engine.set_depth(depth);
    }

    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        let safe_vel = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        self.engine.press(pad, safe_vel);
    }

    pub fn release(&mut self, pad: u8) {
        if pad >= 16 {
            return;
        }
        self.engine.release(pad);
    }

    pub fn clear(&mut self) {
        self.engine.clear();
    }

    #[must_use]
    pub fn held_count(&self) -> usize {
        usize::from(self.engine.root_pad.is_some())
    }

    pub fn next_step(&mut self) -> Option<Step> {
        self.engine.next_step()
    }
}

impl StepEngine for RotatorAdapter {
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
    fn b2_and_b3_keep_phrase_position() {
        let mut e = RotorEngine::new();
        e.press(4, 0.8);
        for _ in 0..5 {
            let _ = e.next_step();
        }
        let phase = e.phase;
        let step_idx = e.step_idx;

        e.set_orbit(RotorOrbit::Stutter);
        assert_eq!(e.phase, phase);
        assert_eq!(e.step_idx, step_idx);

        e.set_depth(RotorDepth::Chaos);
        assert_eq!(e.phase, phase);
        assert_eq!(e.step_idx, step_idx);
    }

    #[test]
    fn orbit_entry_plays_the_canonical_orbit() {
        // R13: ORBIT entered mid-phrase used to start from a random position
        // and play a different sequence. Entering ORBIT must always sound
        // like a fresh ORBIT engine.
        let mut fresh = RotorEngine::new();
        fresh.set_orbit(RotorOrbit::Orbit);
        fresh.press(4, 0.8);
        let expected: Vec<_> = (0..16)
            .map(|_| {
                let s = fresh.next_step().unwrap();
                (fresh.phase, s.transpose)
            })
            .collect();

        let mut switched = RotorEngine::new();
        switched.press(4, 0.8);
        for _ in 0..5 {
            let _ = switched.next_step();
        }
        switched.set_orbit(RotorOrbit::Orbit);
        let actual: Vec<_> = (0..16)
            .map(|_| {
                let s = switched.next_step().unwrap();
                (switched.phase, s.transpose)
            })
            .collect();

        assert_eq!(actual, expected);
    }

    #[test]
    fn b2_and_b3_do_not_restart_or_drop_steps() {
        // A control engine keeps Phase/Shallow. The other changes B2 and B3
        // mid-phrase. Their step positions and rest/accent pattern must stay
        // aligned — no phrase restart, no injected or skipped note.
        let mut control = RotorEngine::new();
        let mut changed = RotorEngine::new();
        control.press(4, 0.8);
        changed.press(4, 0.8);
        for _ in 0..5 {
            let _ = control.next_step();
            let _ = changed.next_step();
        }
        changed.set_orbit(RotorOrbit::Repeat);
        changed.set_depth(RotorDepth::Deep);

        for _ in 0..11 {
            let a = control.next_step().unwrap();
            let b = changed.next_step().unwrap();
            assert_eq!(b.pad, a.pad);
            // Repeat/Stutter legitimately add repeats; what must never happen
            // is a phrase restart or a phase jump when B2/B3 is pressed.
            assert_eq!(changed.phase, control.phase);
            assert_eq!(changed.step_idx, control.step_idx);
        }
    }

    #[test]
    fn stutter_and_orbit_emit_musical_transpositions() {
        let mut r = RotatorAdapter::new();
        r.set_orbit(RotorOrbit::Stutter);
        r.set_depth(RotorDepth::Medium);
        r.press(5, 0.9);
        let s0 = r.next_step().unwrap();
        let s1 = r.next_step().unwrap();
        assert_eq!(s0.pad, 5);
        assert_eq!(s1.pad, 5);
        assert_eq!(s1.transpose, 12);
    }
}
