//! T-REX Engine for ArpeggiGator v0.0.8.1.
//!
//! Predator Chase / Accelerando-Stomp sequencer adapted to `StepEngine`.
//! SHIFT+B2 = CHASE (`TrexChase`), SHIFT+B3 = DANGER (`TrexDanger`).

use crate::dsp::sanitize_f32;
use crate::arp::{Step, StepEngine};

pub const MAX_NOTES: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TrexChase {
    #[default]
    Stalk,
    Hunt,
    Chase,
    Frenzy,
}

impl TrexChase {
    pub const ALL: [Self; 4] = [Self::Stalk, Self::Hunt, Self::Chase, Self::Frenzy];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Stalk => "STALK",
            Self::Hunt => "HUNT",
            Self::Chase => "CHASE",
            Self::Frenzy => "FRENZY",
        }
    }

    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Stalk => Self::Hunt,
            Self::Hunt => Self::Chase,
            Self::Chase => Self::Frenzy,
            Self::Frenzy => Self::Stalk,
        }
    }

    #[must_use]
    pub const fn base_interval(self) -> usize {
        match self {
            Self::Stalk => 12,
            Self::Hunt => 8,
            Self::Chase => 4,
            Self::Frenzy => 2,
        }
    }

    #[must_use]
    pub const fn accel_rate(self) -> usize {
        match self {
            Self::Stalk => 0,
            Self::Hunt => 1,
            Self::Chase => 2,
            Self::Frenzy => 3,
        }
    }

    #[must_use]
    pub const fn chomp_prob(self) -> u8 {
        match self {
            Self::Stalk => 16,
            Self::Hunt => 48,
            Self::Chase => 112,
            Self::Frenzy => 192,
        }
    }

    #[must_use]
    pub const fn ratchet_max(self) -> usize {
        match self {
            Self::Stalk => 1,
            Self::Hunt => 2,
            Self::Chase => 4,
            Self::Frenzy => 6,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TrexDanger {
    #[default]
    Low,
    Med,
    High,
    Extreme,
}

impl TrexDanger {
    pub const ALL: [Self; 4] = [Self::Low, Self::Med, Self::High, Self::Extreme];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Med => "MED",
            Self::High => "HIGH",
            Self::Extreme => "EXTREME",
        }
    }

    #[must_use]
    pub const fn cycle(self) -> Self {
        match self {
            Self::Low => Self::Med,
            Self::Med => Self::High,
            Self::High => Self::Extreme,
            Self::Extreme => Self::Low,
        }
    }

    #[must_use]
    pub const fn stomp_vel(self) -> u8 {
        match self {
            Self::Low => 78,
            Self::Med => 98,
            Self::High => 116,
            Self::Extreme => 127,
        }
    }

    #[must_use]
    pub const fn chomp_vel(self) -> u8 {
        match self {
            Self::Low => 92,
            Self::Med => 110,
            Self::High => 124,
            Self::Extreme => 127,
        }
    }

    /// SHIFT+B3 must be audible. `stomp_vel`/`chomp_vel` are irrelevant at the
    /// audio output (it takes velocity from the latched pad), so danger needs
    /// its own clearly distinct pitch offset in the emitted note sequence.
    #[must_use]
    pub const fn pitch_offset(self) -> i8 {
        match self {
            Self::Low => -12,
            Self::Med => 0,
            Self::High => 7,
            Self::Extreme => 19,
        }
    }

    #[must_use]
    pub const fn panic_threshold(self) -> u8 {
        match self {
            Self::Low => 20,
            Self::Med => 40,
            Self::High => 60,
            Self::Extreme => 80,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TrexEvent {
    note: u8,
    velocity: f32,
    transpose: i8,
}

#[derive(Debug)]
pub struct TrexEngine {
    chase: TrexChase,
    danger: TrexDanger,
    distance: u8,
    step_tick: usize,
    notes: [u8; MAX_NOTES],
    note_count: usize,
    note_idx: usize,
    current_interval: usize,
    interval_counter: usize,
    ratchet_remaining: usize,
    last_event: Option<TrexEvent>,
}

impl Default for TrexEngine {
    fn default() -> Self {
        Self {
            chase: TrexChase::default(),
            danger: TrexDanger::default(),
            distance: 75,
            step_tick: 0,
            notes: [0; MAX_NOTES],
            note_count: 0,
            note_idx: 0,
            current_interval: TrexChase::default().base_interval(),
            interval_counter: 0,
            ratchet_remaining: 0,
            last_event: None,
        }
    }
}

impl TrexEngine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn chase(&self) -> TrexChase {
        self.chase
    }

    #[must_use]
    pub fn danger(&self) -> TrexDanger {
        self.danger
    }

    pub fn set_chase(&mut self, chase: TrexChase) {
        if self.chase != chase {
            self.chase = chase;
            self.current_interval = chase.base_interval();
            self.interval_counter = 0;
        }
    }

    pub fn set_danger(&mut self, danger: TrexDanger) {
        self.danger = danger;
    }

    pub fn press(&mut self, pad: u8, _velocity: f32) {
        if pad >= 16 {
            return;
        }
        // C02: a re-press of an already held pad must restart the chase
        // phrase, not continue with a stale `step_tick`/`distance` and play
        // a different sequence than the first press.
        let was_empty = self.note_count == 0;
        let mut already_held = false;
        for i in 0..self.note_count {
            if self.notes[i] == pad {
                already_held = true;
                break;
            }
        }
        if already_held {
            self.step_tick = 0;
            self.note_idx = 0;
            self.distance = 75;
            self.current_interval = self.chase.base_interval();
            self.interval_counter = 0;
            self.ratchet_remaining = 0;
            self.last_event = None;
            return;
        }
        if self.note_count < MAX_NOTES {
            self.notes[self.note_count] = pad;
            self.note_count += 1;
            if was_empty {
                self.step_tick = 0;
                self.note_idx = 0;
                self.distance = 75;
                self.current_interval = self.chase.base_interval();
                self.interval_counter = 0;
                self.ratchet_remaining = 0;
                self.last_event = None;
            }
        }
    }

    pub fn release(&mut self, pad: u8) {
        let mut found = false;
        for i in 0..self.note_count {
            if self.notes[i] == pad {
                found = true;
            }
            if found && i + 1 < self.note_count {
                self.notes[i] = self.notes[i + 1];
            }
        }
        if found {
            self.note_count = self.note_count.saturating_sub(1);
            if self.note_idx >= self.note_count {
                self.note_idx = 0;
            }
            self.ratchet_remaining = 0;
            if self.note_count == 0 {
                self.last_event = None;
            }
        }
    }

    pub fn clear(&mut self) {
        self.step_tick = 0;
        self.note_idx = 0;
        self.note_count = 0;
        self.distance = 75;
        self.current_interval = self.chase.base_interval();
        self.interval_counter = 0;
        self.ratchet_remaining = 0;
        self.last_event = None;
    }

    fn next_note(&mut self) -> u8 {
        if self.note_count == 0 {
            return 0;
        }
        let n = self.notes[self.note_idx];
        self.note_idx = (self.note_idx + 1) % self.note_count;
        n
    }

    pub fn next_step(&mut self, base_velocity: f32) -> Option<Step> {
        if self.note_count == 0 {
            return None;
        }

        if self.ratchet_remaining > 0 {
            self.ratchet_remaining -= 1;
            if let Some(prev) = self.last_event {
                return Some(Step {
                    pad: prev.note % 16,
                    velocity: sanitize_f32(prev.velocity * 0.78, 0.05, 1.0, 0.6),
                    transpose: (prev.transpose + 12).clamp(-24, 24),
                });
            }
        }

        self.step_tick = self.step_tick.wrapping_add(1);
        let danger_factor = if self.distance < self.danger.panic_threshold() { 2 } else { 1 };
        let floor_interval = (self.chase.base_interval() / danger_factor).max(1);
        if self.current_interval > floor_interval {
            self.current_interval = floor_interval;
        }

        let note = self.next_note();
        self.interval_counter += 1;

        let is_stomp = self.interval_counter >= self.current_interval.max(1);
        if is_stomp {
            self.interval_counter = 0;
            let accel = self.chase.accel_rate();
            if accel > 0 {
                self.current_interval = self.current_interval.saturating_sub(accel).max(2);
            } else {
                self.current_interval = self.chase.base_interval();
            }
        }

        let chomp_roll = ((self.step_tick.wrapping_mul(17_351)) & 0xff) as u8;
        let is_chomp = !is_stomp && chomp_roll < self.chase.chomp_prob();

        let is_panic = self.distance < self.danger.panic_threshold();
        if is_panic && is_stomp && self.chase.ratchet_max() > 1 {
            let max_r = self.chase.ratchet_max();
            self.ratchet_remaining = (self.step_tick % max_r).max(1);
        }

        let (vel_u8, base_transpose) = if is_stomp {
            (self.danger.stomp_vel(), -12)
        } else if is_chomp {
            (self.danger.chomp_vel(), 12)
        } else {
            (84, 0)
        };
        // A real SHIFT+B3 change alters the very next emitted note's pitch.
        // No phrase reset, no extra note, no DSP change.
        let transpose = (base_transpose + self.danger.pitch_offset()).clamp(-24, 24);

        let velocity = sanitize_f32(
            base_velocity * (f32::from(vel_u8) / 127.0),
            0.01,
            1.0,
            0.8,
        );

        let ev = TrexEvent {
            note,
            velocity,
            transpose,
        };
        self.last_event = Some(ev);

        if is_stomp {
            self.distance = self.distance.saturating_sub(8);
            if self.distance == 0 {
                self.distance = 80;
            }
        } else {
            self.distance = (self.distance + 1).min(100);
        }

        Some(Step {
            pad: ev.note % 16,
            velocity: ev.velocity,
            transpose: ev.transpose.clamp(-24, 24),
        })
    }
}

/// Adapter connecting `TrexEngine` to `StepEngine`.
#[derive(Debug, Default)]
pub struct TrexAdapter {
    engine: TrexEngine,
    base_velocity: f32,
}

impl TrexAdapter {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn chase(&self) -> TrexChase {
        self.engine.chase()
    }

    #[must_use]
    pub fn danger(&self) -> TrexDanger {
        self.engine.danger()
    }

    pub fn set_chase(&mut self, chase: TrexChase) {
        self.engine.set_chase(chase);
    }

    pub fn set_danger(&mut self, danger: TrexDanger) {
        self.engine.set_danger(danger);
    }

    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        self.base_velocity = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        self.engine.press(pad, self.base_velocity);
    }

    pub fn release(&mut self, pad: u8) {
        if pad >= 16 {
            return;
        }
        self.engine.release(pad);
    }

    pub fn clear(&mut self) {
        self.engine.clear();
        self.base_velocity = 0.8;
    }

    #[must_use]
    pub fn held_count(&self) -> usize {
        self.engine.note_count
    }

    pub fn next_step(&mut self) -> Option<Step> {
        self.engine.next_step(self.base_velocity)
    }
}

impl StepEngine for TrexAdapter {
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
    fn repress_same_pad_restarts_the_chase_phrase() {
        // C02/E01: pressing the same pad again must not continue a stale
        // `step_tick`/`distance` generator and produce a different sequence.
        let mut fresh = TrexAdapter::new();
        fresh.set_chase(TrexChase::Chase);
        fresh.press(4, 0.8);
        let expected: Vec<_> = (0..8).map(|_| fresh.next_step().unwrap()).collect();

        let mut retriggered = TrexAdapter::new();
        retriggered.set_chase(TrexChase::Chase);
        retriggered.press(4, 0.8);
        for _ in 0..5 {
            let _ = retriggered.next_step().unwrap();
        }
        retriggered.press(4, 0.8); // same pad again
        let actual: Vec<_> = (0..8).map(|_| retriggered.next_step().unwrap()).collect();

        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected.iter()) {
            assert_eq!(a.pad, e.pad);
            assert_eq!(a.transpose, e.transpose);
            assert_eq!(a.velocity, e.velocity);
        }
    }

    #[test]
    fn chase_and_danger_drive_stomp_and_chomp() {
        let mut t = TrexAdapter::new();
        t.set_chase(TrexChase::Frenzy);
        t.set_danger(TrexDanger::Low);
        t.press(3, 0.9);
        let mut seen_stomp = false;
        for _ in 0..8 {
            let s = t.next_step().unwrap();
            assert_eq!(s.pad, 3);
            // Stomp at LOW: -12 base + (-12) danger offset = -24.
            if s.transpose == -24 {
                seen_stomp = true;
            }
        }
        assert!(seen_stomp);
    }

    #[test]
    fn danger_has_four_distinct_audible_offsets() {
        // Same generator state, same step, four danger levels -> four
        // different pitches. Pick a plain (base transpose 0) step so the
        // firmware clamp cannot mask the difference.
        let mut pitches = Vec::new();
        for danger in TrexDanger::ALL {
            let mut t = TrexAdapter::new();
            t.set_chase(TrexChase::Stalk);
            t.set_danger(danger);
            t.press(4, 0.8);
            loop {
                let step = t.next_step().unwrap();
                if step.transpose - danger.pitch_offset() == 0 {
                    pitches.push(step.transpose);
                    break;
                }
            }
        }
        assert_eq!(pitches, vec![-12, 0, 7, 19]);
    }

    #[test]
    fn danger_changes_first_note_without_restarting_phrase() {
        let mut control = TrexAdapter::new();
        let mut changed = TrexAdapter::new();
        for t in [&mut control, &mut changed] {
            t.set_chase(TrexChase::Stalk);
            t.set_danger(TrexDanger::Low);
            t.press(4, 0.8);
            for _ in 0..5 {
                let _ = t.next_step().unwrap();
            }
        }
        let tick = changed.engine.step_tick;
        let distance = changed.engine.distance;

        changed.set_danger(TrexDanger::Extreme);
        // No phrase restart: generator position is intact.
        assert_eq!(changed.engine.step_tick, tick);
        assert_eq!(changed.engine.distance, distance);

        let old = control.next_step().unwrap();
        let new = changed.next_step().unwrap();
        assert_eq!(new.pad, old.pad);
        assert_ne!(new.transpose, old.transpose);
    }

    #[test]
    fn release_last_note_clears_pending_ratchet() {
        let mut t = TrexAdapter::new();
        t.set_chase(TrexChase::Frenzy);
        t.set_danger(TrexDanger::Extreme);
        t.press(2, 0.9);
        for _ in 0..8 {
            let _ = t.next_step();
        }
        t.release(2);
        assert_eq!(t.held_count(), 0);
        t.press(11, 0.9);
        let first = t.next_step().unwrap();
        assert_eq!(first.pad, 11);
    }
}
