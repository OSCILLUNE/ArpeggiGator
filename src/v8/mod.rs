//! ArpeggiGator v0.0.8.1 V8 Groove Engine Adapters.
//!
//! Provides unified `#![no_std]` `StepEngine` adapters for the 3 focused groove engines:
//! 1. Autokrator (Dual Euclidean Imperium E(k, n))
//! 2. Rotator (Cosmic Phase-Orbit / Stutter / Repeat)
//! 3. T-REX (Predator Chase Accelerando-Stomp)

pub use crate::arp::{Step, StepEngine};
pub use crate::dsp::{sanitize_f32, saturate_pad_id, safe_div};

pub mod autokrator;
pub mod rotator;
pub mod scenes;
pub mod trex;
pub mod bombardino;
pub use bombardino::{BombardinoAdapter, BombardinoDensity, BombardinoMelody};

pub use autokrator::{AutoFeel, AutoPattern, AutokratorAdapter};
pub use rotator::{RotorDepth, RotorOrbit, RotatorAdapter};
pub use trex::{TrexAdapter, TrexChase, TrexDanger};

/// Identifiers for the 3 v0.0.8.1 groove engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum V8EngineKind {
    #[default]
    Autokrator = 0,
    Rotator = 1,
    Trex = 2,
    Bombardino = 3,
}

impl V8EngineKind {
    pub const ALL: [Self; 4] = [Self::Autokrator, Self::Rotator, Self::Trex, Self::Bombardino];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Autokrator => "AUTOKRATOR",
            Self::Rotator => "ROTATOR",
            Self::Trex => "T-REX",
            Self::Bombardino => "BOMBARDINO",
        }
    }
}

/// Unified stack-allocated dispatcher for the 3 v0.0.8.1 groove engines.
#[derive(Debug)]
pub enum V8Engine {
    Autokrator(AutokratorAdapter),
    Rotator(RotatorAdapter),
    Trex(TrexAdapter),
    Bombardino(BombardinoAdapter),
}

impl Default for V8Engine {
    fn default() -> Self {
        Self::Autokrator(AutokratorAdapter::default())
    }
}

impl V8Engine {
    #[must_use]
    pub fn new(kind: V8EngineKind) -> Self {
        match kind {
            V8EngineKind::Autokrator => Self::Autokrator(AutokratorAdapter::default()),
            V8EngineKind::Rotator => Self::Rotator(RotatorAdapter::default()),
            V8EngineKind::Trex => Self::Trex(TrexAdapter::default()),
            V8EngineKind::Bombardino => Self::Bombardino(BombardinoAdapter::default()),
        }
    }

    pub fn set_kind(&mut self, kind: V8EngineKind) {
        if self.kind() != kind {
            *self = Self::new(kind);
        }
    }

    #[must_use]
    pub fn kind(&self) -> V8EngineKind {
        match self {
            Self::Autokrator(_) => V8EngineKind::Autokrator,
            Self::Rotator(_) => V8EngineKind::Rotator,
            Self::Trex(_) => V8EngineKind::Trex,
            Self::Bombardino(_) => V8EngineKind::Bombardino,
        }
    }

    #[must_use]
    pub fn b2_label(&self) -> &'static str {
        match self {
            Self::Autokrator(e) => e.pattern().label(),
            Self::Rotator(e) => e.orbit().label(),
            Self::Trex(e) => e.chase().label(),
            Self::Bombardino(e) => e.density().label(),
        }
    }

    #[must_use]
    pub fn b3_label(&self) -> &'static str {
        match self {
            Self::Autokrator(e) => e.feel().label(),
            Self::Rotator(e) => e.depth().label(),
            Self::Trex(e) => e.danger().label(),
            Self::Bombardino(e) => e.melody().label(),
        }
    }

    pub fn set_auto_pattern(&mut self, pattern: AutoPattern) {
        if let Self::Autokrator(e) = self {
            e.set_pattern(pattern);
        }
    }

    pub fn set_auto_feel(&mut self, feel: AutoFeel) {
        if let Self::Autokrator(e) = self {
            e.set_feel(feel);
        }
    }

    pub fn set_rotor_orbit(&mut self, orbit: RotorOrbit) {
        if let Self::Rotator(e) = self {
            e.set_orbit(orbit);
        }
    }

    pub fn set_rotor_depth(&mut self, depth: RotorDepth) {
        if let Self::Rotator(e) = self {
            e.set_depth(depth);
        }
    }

    pub fn set_bombardino_density(&mut self, value: BombardinoDensity) {
        if let Self::Bombardino(e) = self { e.set_density(value); }
    }
    pub fn set_bombardino_melody(&mut self, value: BombardinoMelody) {
        if let Self::Bombardino(e) = self { e.set_melody(value); }
    }

    pub fn set_trex_chase(&mut self, chase: TrexChase) {
        if let Self::Trex(e) = self {
            e.set_chase(chase);
        }
    }

    pub fn set_trex_danger(&mut self, danger: TrexDanger) {
        if let Self::Trex(e) = self {
            e.set_danger(danger);
        }
    }

    pub fn press(&mut self, pad: u8, velocity: f32) {
        if pad >= 16 {
            return;
        }
        let safe_vel = sanitize_f32(velocity, 0.01, 1.0, 0.8);
        match self {
            Self::Autokrator(e) => e.press(pad, safe_vel),
            Self::Rotator(e) => e.press(pad, safe_vel),
            Self::Trex(e) => e.press(pad, safe_vel),
            Self::Bombardino(e) => e.press(pad, safe_vel),
        }
    }

    pub fn release(&mut self, pad: u8) {
        if pad >= 16 {
            return;
        }
        match self {
            Self::Autokrator(e) => e.release(pad),
            Self::Rotator(e) => e.release(pad),
            Self::Trex(e) => e.release(pad),
            Self::Bombardino(e) => e.release(pad),
        }
    }

    pub fn clear(&mut self) {
        match self {
            Self::Autokrator(e) => e.clear(),
            Self::Rotator(e) => e.clear(),
            Self::Trex(e) => e.clear(),
            Self::Bombardino(e) => e.clear(),
        }
    }

    #[must_use]
    pub fn held_count(&self) -> usize {
        match self {
            Self::Autokrator(e) => e.held_count(),
            Self::Rotator(e) => e.held_count(),
            Self::Trex(e) => e.held_count(),
            Self::Bombardino(e) => e.held_count(),
        }
    }

    pub fn next_step(&mut self) -> Option<Step> {
        match self {
            Self::Autokrator(e) => e.next_step(),
            Self::Rotator(e) => e.next_step(),
            Self::Trex(e) => e.next_step(),
            Self::Bombardino(e) => e.next_step(),
        }
    }
}

impl StepEngine for V8Engine {
    fn held_count(&self) -> usize {
        self.held_count()
    }

    fn next_step(&mut self) -> Option<Step> {
        self.next_step()
    }
}
