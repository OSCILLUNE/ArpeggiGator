//! ArpeggiGator — standalone arpeggiator mod for AKAI MPC Sample 1.3.0.12.
//!
//! The GUI prototype keeps native Sample and 16 Levels screens intact, replacing
//! softkey captions only while SHIFT is held. The opt-in emulator build
//! runs generated pad retriggers on the native audio thread.

mod acordator;
mod acordator_scene;
mod arp;
mod diag;
mod dsp;
mod engine_browser;
mod melody;
mod mutator;
mod native_audio;
mod orbitator;
mod playback;
mod probe;
mod scheduler;
mod splash;
pub(crate) mod splash_art;
mod tempo;
mod transport_clock;
mod transport_playback;
mod v8;
mod water_scene;

pub use acordator::{AcordatorEngine, ChordMood, VoicingStyle};
pub use arp::{ArpEngine, Pattern, Step, StepEngine};
pub use melody::{BarLength, MelodyEngine, MelodyVariant};
pub use mutator::{MutatorEngine, MutationIntensity};
pub use orbitator::{OrbitAtmosphere, OrbitDynamics, OrbitatorEngine};
pub use playback::{EngineMode, Playback};
pub use scheduler::{ArpScheduler, ScheduledEvent, StepRate};
pub use v8::{AutoFeel, AutoPattern, AutokratorAdapter, RotorDepth, RotorOrbit, RotatorAdapter, TrexAdapter, TrexChase, TrexDanger, V8Engine, V8EngineKind};

use core::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};

use mpc_sample_sdk::{
    ButtonEvent, ButtonFlow, EncoderEvent, EncoderFlow, Mod, PadAction, PadEvent, PadFlow,
    PaintEvent, SurfaceEvent, draw,
    event::button,
    platform::{clock, lighting, page},
};

/// Confirmed control-surface values: B1=12, B2=13, B3=14.
const BUTTON_B1: u32 = 12;
const BUTTON_B2: u32 = 13;
const BUTTON_B3: u32 = 14;
const BUTTON_PAD_FX: u32 = 1;
const BUTTON_SAMPLE: u32 = 6;
const BUTTON_SEQ: u32 = 7;
const BUTTON_SAMPLE_SELECT: u32 = 36;
const BUTTON_MUTE: u32 = 43;
const BUTTON_SAMPLE_RECORD: u32 = 73;
static DASHBOARD_REFRESH_UNTIL_MS: AtomicI64 = AtomicI64::new(0);
const PREVIEW_ENABLED: u32 = 1 << 16;
const PAD_MASK: u32 = PREVIEW_ENABLED - 1;
const HOLD_ENABLED: u32 = 1 << 17;
const MODE_MELODY: u32 = 1 << 18;
static PHYSICAL_PADS: AtomicU32 = AtomicU32::new(0);
static SHORTCUT_PADS: AtomicU32 = AtomicU32::new(0);
static PREVIEW_STATE: AtomicU32 = AtomicU32::new(0);
static SHIFT_ACTIVE: AtomicBool = AtomicBool::new(false);
pub(crate) static IN_16_LEVELS_ACTIVE: AtomicBool = AtomicBool::new(false);
pub(crate) static BACKGROUND_PLAYBACK_ACTIVE: AtomicBool = AtomicBool::new(false);
static LAST_STOP_MS: AtomicI64 = AtomicI64::new(0);
static LAST_UI_REPAINT_MS: AtomicI64 = AtomicI64::new(0);
static IS_PAINTING: AtomicBool = AtomicBool::new(false);
static IS_DISPATCHING_EVENT: AtomicBool = AtomicBool::new(false);

struct PaintGuard;
impl PaintGuard {
    fn enter() -> Self {
        IS_PAINTING.store(true, Ordering::Release);
        Self
    }
}
impl Drop for PaintGuard {
    fn drop(&mut self) {
        IS_PAINTING.store(false, Ordering::Release);
    }
}

struct UiEventGuard;
impl UiEventGuard {
    fn enter() -> Self {
        IS_DISPATCHING_EVENT.store(true, Ordering::Release);
        Self
    }
}
impl Drop for UiEventGuard {
    fn drop(&mut self) {
        IS_DISPATCHING_EVENT.store(false, Ordering::Release);
    }
}

static CLEAR_FRAMES: AtomicU32 = AtomicU32::new(0);

// Runs on the input thread before the SDK's non-blocking module lock.
// Only scalar event fields and atomics cross the callback boundary.
fn observe_surface(event: SurfaceEvent) {
    // The physical pads use MIDI channel 10; ordinary buttons use channel 1.
    if event.status & 0x0f != 9 {
        return;
    }
    let Ok(pad) = u32::try_from(event.code) else {
        return;
    };
    if pad >= 16 {
        return;
    }
    let bit = 1_u32 << pad;
    match (event.kind, event.velocity) {
        (0x90, 1..) => {
            let was_down = PHYSICAL_PADS.fetch_or(bit, Ordering::AcqRel) & bit != 0;
            if !was_down {
                if SHIFT_ACTIVE.load(Ordering::Acquire) {
                    SHORTCUT_PADS.fetch_or(bit, Ordering::AcqRel);
                    return;
                }
                let is_background = BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire)
                    && !IN_16_LEVELS_ACTIVE.load(Ordering::Acquire)
                    && (PREVIEW_STATE.load(Ordering::Acquire) & PREVIEW_ENABLED != 0);
                if is_background {
                    let note = if event.note != 0 {
                        event.note
                    } else {
                        36 + pad as u8
                    };
                    native_audio::set_active_sample_pad(pad as u8, note);
                    return;
                }
                #[cfg(feature = "native-audio")]
                native_audio::begin_press(pad as usize);
                let _ = PREVIEW_STATE.try_update(Ordering::AcqRel, Ordering::Acquire, |state| {
                    (state & PREVIEW_ENABLED != 0).then_some(if state & MODE_MELODY != 0 {
                        if state & HOLD_ENABLED != 0 {
                            if state & PAD_MASK == bit {
                                state & !bit
                            } else {
                                (state & !PAD_MASK) | bit
                            }
                        } else {
                            (state & !PAD_MASK) | bit
                        }
                    } else if state & HOLD_ENABLED != 0 {
                        state ^ bit
                    } else {
                        state | bit
                    })
                });
            }
        }
        (0x80, _) | (0x90, 0) => {
            PHYSICAL_PADS.fetch_and(!bit, Ordering::AcqRel);
            if SHORTCUT_PADS.fetch_and(!bit, Ordering::AcqRel) & bit != 0 {
                return;
            }
            if BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire)
                && !IN_16_LEVELS_ACTIVE.load(Ordering::Acquire)
            {
                return;
            }
            let _ = PREVIEW_STATE.try_update(Ordering::AcqRel, Ordering::Acquire, |state| {
                (state & PREVIEW_ENABLED != 0).then_some(if state & HOLD_ENABLED != 0 {
                    state
                } else {
                    state & !bit
                })
            });
        }
        _ => return,
    }
    // Also repaint after the last latched pad is toggled off.
    DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 400, Ordering::Release);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Screen {
    #[default]
    Sample,
    Other,
}

/// Mode transition used by SHIFT+B1. Staging builds can cap the reachable
/// engines so each stage is tested in isolation.
/// Apply an engine selection through the one canonical path shared by
/// SHIFT+B1 and the SHIFT+DATA engine library (0.0.9.5). Returns the SDK
/// action code for the softkey repaint.
fn apply_engine_mode_to(
    module: &mut ArpeggiGator,
    mode: EngineMode,
) -> u32 {
    module.mode = mode;
    module.enabled = mode != EngineMode::Off;
    module.engine.clear();
    module.melody_engine.clear();
    module.mutator_engine.clear();
    module.acordator_engine.clear();
    module.orbitator_engine.clear();
    module.v8_engine.clear();
    match mode {
        EngineMode::Autokrator => {
            module.v8_engine.set_kind(crate::v8::V8EngineKind::Autokrator);
            // X01: `set_kind()` is a no-op when the kind is unchanged and
            // `clear()` keeps the old parameters, while native_audio::set_mode()
            // zeroes its atomics. Re-entering the same engine then showed a
            // stale B2/B3 label in UI and a default sequence in audio — a
            // completely different pattern, not a phase shift.
            module.v8_engine.set_auto_pattern(crate::v8::AutoPattern::default());
            module.v8_engine.set_auto_feel(crate::v8::AutoFeel::default());
        }
        EngineMode::Rotator => {
            module.v8_engine.set_kind(crate::v8::V8EngineKind::Rotator);
            module.v8_engine.set_rotor_orbit(crate::v8::RotorOrbit::default());
            module.v8_engine.set_rotor_depth(crate::v8::RotorDepth::default());
        }
        EngineMode::Trex => {
            module.v8_engine.set_kind(crate::v8::V8EngineKind::Trex);
            module.v8_engine.set_trex_chase(crate::v8::TrexChase::default());
            module.v8_engine.set_trex_danger(crate::v8::TrexDanger::default());
        }
        EngineMode::Bombardino => {
            module.v8_engine.set_kind(crate::v8::V8EngineKind::Bombardino);
            module.v8_engine.set_bombardino_density(crate::v8::BombardinoDensity::default());
            module.v8_engine.set_bombardino_melody(crate::v8::BombardinoMelody::default());
        }
        _ => {}
    }
    let hold_bit = PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED;
    if mode == EngineMode::Off {
        PREVIEW_STATE.store(0, Ordering::Release);
    } else if mode == EngineMode::Arp {
        PREVIEW_STATE.store(PREVIEW_ENABLED | hold_bit, Ordering::Release);
    } else {
        PREVIEW_STATE.store(PREVIEW_ENABLED | MODE_MELODY | hold_bit, Ordering::Release);
    }
    #[cfg(feature = "native-audio")]
    {
        native_audio::panic();
        native_audio::set_mode(mode);
    }
    match mode {
        EngineMode::Arp => 1,
        EngineMode::Melody => 8,
        EngineMode::Mutator => 9,
        EngineMode::Acordator => 10,
        EngineMode::Orbitator => 11,
        EngineMode::Autokrator => 12,
        EngineMode::Rotator => 13,
        EngineMode::Trex => 14,
        EngineMode::Bombardino => 15,
        EngineMode::Off => 2,
    }
}

fn next_engine_mode(mode: EngineMode) -> EngineMode {
    #[cfg(feature = "stage-arp-only")]
    if mode != EngineMode::Off {
        return EngineMode::Arp;
    }
    #[cfg(all(feature = "stage-melody-only", not(feature = "stage-arp-only")))]
    if matches!(mode, EngineMode::Melody | EngineMode::Mutator | EngineMode::Acordator | EngineMode::Orbitator) {
        return EngineMode::Melody;
    }
    match mode {
        EngineMode::Off => EngineMode::Arp,
        EngineMode::Arp => EngineMode::Melody,
        EngineMode::Melody => EngineMode::Mutator,
        EngineMode::Mutator => EngineMode::Acordator,
        EngineMode::Acordator => EngineMode::Orbitator,
        EngineMode::Orbitator => EngineMode::Autokrator,
        EngineMode::Autokrator => EngineMode::Rotator,
        EngineMode::Rotator => EngineMode::Trex,
        EngineMode::Trex => EngineMode::Bombardino,
        EngineMode::Bombardino => EngineMode::Off,
    }
}

/// Advance the UI-thread animation clock only while the scene is running.
///
/// `now` is the raw SDK wall clock (`clock::now_ms()` cast to `u64`). Passing
/// that value straight into the scenes makes a `running: false -> true`
/// transition start at `now % period` instead of phase 0. Accumulating only
/// the elapsed deltas gives every new run a phase-0 anchor. All arithmetic is
/// saturating so a backwards/jumping clock cannot wrap the phase.
const ANIMATION_PHASE_STEP_MS: u64 = 150;

fn advance_anim_ms(
    anim_ms: u64,
    last: Option<u64>,
    now: u64,
    running: bool,
) -> (u64, Option<u64>) {
    if running {
        match last {
            Some(prev) if now < prev => (anim_ms, Some(now)),
            Some(prev) => {
                // Only whole 150 ms steps advance the phase. An extra repaint
                // caused by SHIFT arrives with a partial delta; keeping the
                // unconsumed remainder in `last` prevents < 150 ms frame
                // intervals from starving the animation while capping phase to
                // real elapsed time.
                let dt = now - prev;
                let steps = dt / ANIMATION_PHASE_STEP_MS;
                let consumed = steps.saturating_mul(ANIMATION_PHASE_STEP_MS);
                (
                    anim_ms.saturating_add(consumed),
                    Some(prev.saturating_add(consumed)),
                )
            }
            None => (anim_ms, Some(now)),
        }
    } else {
        (0, None)
    }
}

#[derive(Default)]
struct ArpeggiGator {
    engine: ArpEngine,
    melody_engine: MelodyEngine,
    mutator_engine: MutatorEngine,
    acordator_engine: AcordatorEngine,
    chord_mood: ChordMood,
    voicing_style: VoicingStyle,
    orbitator_engine: OrbitatorEngine,
    orbit_atmosphere: OrbitAtmosphere,
    orbit_dynamics: OrbitDynamics,
    v8_engine: V8Engine,
    scheduler: ArpScheduler,
    mode: EngineMode,
    // 0.0.9.5: SHIFT+DATA engine library. Browsing is audition-safe: the
    // running engine and audio are untouched until DATA confirms the choice.
    browser: engine_browser::EngineBrowser,
    melody_bars: BarLength,
    melody_variant: MelodyVariant,
    mutator_intensity: MutationIntensity,
    mutator_frozen: bool,
    enabled: bool,
    current_screen: Screen,
    in_16_levels: bool,
    additional_notes: u8,
    consumed_buttons: u8,
    consumed_data: bool,
    led_mask: u32,
    loop_audition_active: bool,
    // UI-thread only: animation phase anchored at the last running edge.
    // `#[derive(Default)]` gives 0 / None, i.e. phase 0 on first paint.
    anim_ms: u64,
    last_anim_now_ms: Option<u64>,
}

impl ArpeggiGator {
    fn is_16_levels_active(&self) -> bool {
        if self.current_screen != Screen::Sample {
            return false;
        }
        if lighting::has_native_lighting() {
            self.in_16_levels && lighting::is_16_levels_lit()
        } else {
            self.in_16_levels
        }
    }

    /// SHIFT+B3 toggles freeze in MUTATOR; the softkey must show that state.
    fn mutator_b3_caption(&self) -> &'static str {
        if self.mutator_frozen { "FRZ ON" } else { "FRZ OFF" }
    }

    fn should_continue_in_background(&self) -> bool {
        let state = PREVIEW_STATE.load(Ordering::Acquire);
        let is_holding = (state & HOLD_ENABLED != 0) && (state & PAD_MASK != 0);
        let is_transport_playing = native_audio::is_transport_playing();
        self.mode != EngineMode::Off && self.enabled && (is_holding || is_transport_playing)
    }

    fn reset_engine_state(&mut self) {
        self.browser.close(); // G3: double-STOP / reset dismisses the library
        self.enabled = false;
        self.mode = EngineMode::Off;
        #[cfg(feature = "native-audio")]
        {
            native_audio::set_mode(EngineMode::Off);
            native_audio::panic();
        }
        self.engine.clear();
        self.melody_engine.clear();
        self.mutator_engine.clear();
        self.acordator_engine.clear();
        self.orbitator_engine.clear();
        self.v8_engine.clear();
        PREVIEW_STATE.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        LAST_STOP_MS.store(0, Ordering::Release);
        native_audio::set_active_sample_pad(0xff, 36);
        lighting::restore_pad_rgbs();
        self.led_mask = 0;
        CLEAR_FRAMES.store(3, Ordering::Release);
    }

    fn sync_navigation(&mut self, sample_page: bool, chop_mode: bool) {
        if sample_page {
            if self.current_screen != Screen::Sample {
                self.current_screen = Screen::Sample;
                self.in_16_levels = false;
                self.reset_engine_state();
            }
            if chop_mode {
                // Firmware chop view confirms 16 Levels. Enter/sync, never exit
                // just because the engine is armed (KOM 312/313, B1).
                self.in_16_levels = true;
            } else if lighting::has_native_lighting() {
                let native_16_levels = lighting::is_16_levels_lit();
                if self.in_16_levels != native_16_levels {
                    self.in_16_levels = native_16_levels;
                    if !native_16_levels {
                        CLEAR_FRAMES.store(3, Ordering::Release);
                        draw::repaint_painted();
                        if self.should_continue_in_background() {
                            BACKGROUND_PLAYBACK_ACTIVE.store(true, Ordering::Release);
                            lighting::restore_pad_rgbs();
                        } else {
                            self.reset_engine_state();
                            BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
                        }
                    } else {
                        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
                    }
                }
            }
        } else if self.current_screen != Screen::Other || self.in_16_levels || self.enabled || self.mode != EngineMode::Off {
            self.current_screen = Screen::Other;
            self.in_16_levels = false;
            self.reset_engine_state();
        }
        IN_16_LEVELS_ACTIVE.store(self.is_16_levels_active(), Ordering::Release);
    }

}

impl Mod for ArpeggiGator {
    fn on_start(&mut self) {
        self.current_screen = Screen::Sample;
        self.in_16_levels = false;
        self.led_mask = 0;
        self.loop_audition_active = false;
        IN_16_LEVELS_ACTIVE.store(false, Ordering::Release);
        CLEAR_FRAMES.store(0, Ordering::Release);
        DASHBOARD_REFRESH_UNTIL_MS.store(0, Ordering::Release);
        PREVIEW_STATE.store(0, Ordering::Release);
        PHYSICAL_PADS.store(0, Ordering::Release);
        SHORTCUT_PADS.store(0, Ordering::Release);
        SHIFT_ACTIVE.store(false, Ordering::Release);
        tempo::start_monitor();
        #[cfg(feature = "native-audio")]
        native_audio::install();
        // Stage 6.0-c1: no background repaint pump. The SDK requires repaint
        // on the owning UI thread; a core from 21:53 shows mod-repaint
        // faulting after ~645 notes (docs/backups/dev-core-6c-...).
    }

    fn on_button(&mut self, event: ButtonEvent) -> ButtonFlow {
        let _guard = UiEventGuard::enter();
        let mut action = 0;
        if event.code == 74 {
            if self.is_16_levels_active() {
                // In 16 Levels, LOOP button must not trigger background loop audition.
                return ButtonFlow::Consume;
            }
            if event.pressed {
                self.loop_audition_active = !self.loop_audition_active;
            }
        }
        if event.pressed && (event.code == 81 || event.code == button::LEVELS) {
            if self.loop_audition_active {
                unsafe {
                    let _ = mpc_sample_sdk::sites::replay_button(&event.bytes, 74);
                }
                self.loop_audition_active = false;
            }
        }
        if event.code == 81 && event.pressed {
            let now = clock::now_ms();
            let prev = LAST_STOP_MS.swap(now, Ordering::AcqRel);
            let is_double_stop = (now - prev) >= 0 && (now - prev) <= 650;
            if is_double_stop {
                LAST_STOP_MS.store(0, Ordering::Release);
                self.reset_engine_state();
            }
            DASHBOARD_REFRESH_UNTIL_MS.store(now + 500, Ordering::Release);
            draw::repaint_painted();
        }
        if event.code == button::SHIFT {
            SHIFT_ACTIVE.store(event.pressed, Ordering::Release);
            // Clear the softkey row a few frames after SHIFT is released so a
            // stale mod caption (e.g. "+0" under B3) does not stay on screen.
            if !event.pressed {
                // Let the firmware restore its own softkey captions. Scheduling
                // CLEAR_FRAMES here overpainted them with a black strip (KOM 309).
                draw::repaint_painted();
            }
            DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 500, Ordering::Release);
        }

        // 0.0.9.5 — engine library under SHIFT+DATA.
        // Browsing is audition-safe: no engine/audio change until DATA confirms.
        // Plain DATA (without SHIFT) below still toggles HOLD exactly as before.
        if self.browser.open && !self.is_16_levels_active() {
            self.browser.close(); // leaving 16 Levels dismisses the menu
        }
        if self.browser.open {
            // G4 (HH p1): SHIFT+B1/B2 must not switch the running engine or
            // its parameters underneath an open, audition-safe library.
            if event.pressed && (event.code == BUTTON_B1 || event.code == BUTTON_B2) {
                return ButtonFlow::Consume;
            }
            if event.code == BUTTON_B3 && event.pressed {
                self.browser.close();
                self.consumed_buttons |= 4; // swallow B3 release too
                draw::repaint_painted();
                return ButtonFlow::Consume;
            }
            if event.code == button::DATA && event.pressed {
                let chosen = self.browser.selected();
                self.browser.close();
                self.consumed_data = true; // swallow DATA release, no HOLD toggle
                action = apply_engine_mode_to(self, chosen);
                draw::repaint_painted();
                return ButtonFlow::Consume;
            }
        } else if event.code == button::DATA
            && event.pressed
            && event.shift
            && self.is_16_levels_active()
        {
            self.browser.show(self.mode);
            self.consumed_data = true; // G2b: swallow DATA release while open
            DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 500, Ordering::Release);
            draw::repaint_painted();
            return ButtonFlow::Consume;
        }

        let flow = if event.code == button::DATA && !event.pressed && self.consumed_data {
            self.consumed_data = false;
            ButtonFlow::Consume
        } else if event.code == button::DATA
            && event.pressed
            && self.enabled
            && self.is_16_levels_active()
            && !event.shift
        {
            self.consumed_data = true;
            let _ = PREVIEW_STATE.try_update(Ordering::AcqRel, Ordering::Acquire, |state| {
                (state & PREVIEW_ENABLED != 0).then_some(if state & HOLD_ENABLED != 0 {
                    // Disabling HOLD removes all latched pads.
                    if state & MODE_MELODY != 0 {
                        PREVIEW_ENABLED | MODE_MELODY
                    } else {
                        PREVIEW_ENABLED
                    }
                } else {
                    state | HOLD_ENABLED
                })
            });
            action = 7;
            ButtonFlow::Consume
        } else if event.code == button::LEVELS && event.pressed {
            if !event.shift {
                if self.current_screen == Screen::Sample {
                    let entering = if lighting::has_native_lighting() {
                        !lighting::is_16_levels_lit()
                    } else {
                        !self.in_16_levels
                    };
                    self.in_16_levels = entering;
                    IN_16_LEVELS_ACTIVE.store(self.is_16_levels_active(), Ordering::Release);
                    action = if entering { 4 } else { 5 };
                    if entering {
                        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
                        LAST_STOP_MS.store(0, Ordering::Release);
                    } else {
                        self.browser.close(); // G3: leaving 16 Levels closes menu
                        CLEAR_FRAMES.store(3, Ordering::Release);
                        draw::repaint_painted();
                        if self.should_continue_in_background() {
                            BACKGROUND_PLAYBACK_ACTIVE.store(true, Ordering::Release);
                            lighting::restore_pad_rgbs();
                        } else {
                            self.reset_engine_state();
                            BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
                        }
                    }
                }
            }
            ButtonFlow::Forward
        } else if event.pressed
            && matches!(
                event.code,
                BUTTON_SEQ | BUTTON_PAD_FX | BUTTON_SAMPLE_SELECT | BUTTON_MUTE | BUTTON_SAMPLE_RECORD
            )
        {
            self.current_screen = Screen::Other;
            self.in_16_levels = false;
            IN_16_LEVELS_ACTIVE.store(false, Ordering::Release);
            self.reset_engine_state();
            ButtonFlow::Forward
        } else if event.pressed && event.code == BUTTON_SAMPLE {
            if self.current_screen == Screen::Other {
                self.current_screen = Screen::Sample;
                self.in_16_levels = false;
                IN_16_LEVELS_ACTIVE.store(false, Ordering::Release);
                self.reset_engine_state();
            }
            ButtonFlow::Forward
        } else {
            let bit = match event.code {
                BUTTON_B1 => 1,
                BUTTON_B2 => 2,
                BUTTON_B3 => 4,
                _ => 0,
            };
            if bit == 0 {
                ButtonFlow::Forward
            } else if !event.pressed && self.consumed_buttons & bit != 0 {
                self.consumed_buttons &= !bit;
                ButtonFlow::Consume
            } else if !self.is_16_levels_active() || !event.shift || !event.pressed {
                ButtonFlow::Forward
            } else if bit == 1 {
                self.consumed_buttons |= bit;
                action = apply_engine_mode_to(self, next_engine_mode(self.mode));
                ButtonFlow::Consume
            } else if bit == 2 {
                self.consumed_buttons |= bit;
                if self.mode == EngineMode::Melody {
                    self.melody_bars = self.melody_bars.cycle();
                    #[cfg(feature = "native-audio")]
                    native_audio::set_melody_bars(self.melody_bars);
                } else if self.mode == EngineMode::Mutator {
                    self.mutator_intensity = self.mutator_intensity.cycle();
                    self.mutator_engine.set_intensity(self.mutator_intensity);
                    #[cfg(feature = "native-audio")]
                    native_audio::set_mutator_intensity(self.mutator_intensity);
                } else if self.mode == EngineMode::Acordator {
                    self.chord_mood = self.chord_mood.cycle();
                    self.acordator_engine.set_mood(self.chord_mood);
                    #[cfg(feature = "native-audio")]
                    native_audio::set_chord_mood(self.chord_mood);
                } else if self.mode == EngineMode::Orbitator {
                    self.orbit_atmosphere = self.orbit_atmosphere.cycle();
                    self.orbitator_engine.set_atmosphere(self.orbit_atmosphere);
                    #[cfg(feature = "native-audio")]
                    native_audio::set_orbit_atmosphere(self.orbit_atmosphere);
                } else if self.mode == EngineMode::Autokrator {
                    let p = self.v8_engine.b2_label();
                    // Find current pattern and cycle
                    if let Some(idx) = crate::v8::AutoPattern::ALL.iter().position(|&pat| pat.label() == p) {
                        let next = crate::v8::AutoPattern::ALL[(idx + 1) % crate::v8::AutoPattern::ALL.len()];
                        self.v8_engine.set_auto_pattern(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_auto_pattern(next);
                    }
                } else if self.mode == EngineMode::Rotator {
                    let o = self.v8_engine.b2_label();
                    if let Some(idx) = crate::v8::RotorOrbit::ALL.iter().position(|&orb| orb.label() == o) {
                        let next = crate::v8::RotorOrbit::ALL[(idx + 1) % crate::v8::RotorOrbit::ALL.len()];
                        self.v8_engine.set_rotor_orbit(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_rotor_orbit(next);
                    }
                } else if self.mode == EngineMode::Bombardino {
                    let c = self.v8_engine.b2_label();
                    if let Some(idx) = crate::v8::BombardinoDensity::ALL.iter().position(|&ch| ch.label() == c) {
                        let next = crate::v8::BombardinoDensity::ALL[(idx + 1) % crate::v8::BombardinoDensity::ALL.len()];
                        self.v8_engine.set_bombardino_density(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_bombardino_density(next);
                    }
                } else if self.mode == EngineMode::Trex {
                    let c = self.v8_engine.b2_label();
                    if let Some(idx) = crate::v8::TrexChase::ALL.iter().position(|&ch| ch.label() == c) {
                        let next = crate::v8::TrexChase::ALL[(idx + 1) % crate::v8::TrexChase::ALL.len()];
                        self.v8_engine.set_trex_chase(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_trex_chase(next);
                    }
                } else {
                    let _pattern = self.engine.cycle_pattern();
                    #[cfg(feature = "native-audio")]
                    native_audio::set_pattern(_pattern);
                }
                action = 3;
                ButtonFlow::Consume
            } else {
                self.consumed_buttons |= bit;
                if self.mode == EngineMode::Melody {
                    self.melody_variant = self.melody_variant.cycle();
                    #[cfg(feature = "native-audio")]
                    native_audio::set_melody_variant(self.melody_variant);
                } else if self.mode == EngineMode::Mutator {
                    // Stage 6.0-e: B3 toggles freeze; the caption below follows it.
                    self.mutator_frozen = self.mutator_engine.toggle_frozen();
                    #[cfg(feature = "native-audio")]
                    native_audio::set_mutator_frozen(self.mutator_frozen);
                } else if self.mode == EngineMode::Acordator {
                    self.voicing_style = self.voicing_style.cycle();
                    self.acordator_engine.set_style(self.voicing_style);
                    #[cfg(feature = "native-audio")]
                    native_audio::set_voicing_style(self.voicing_style);
                } else if self.mode == EngineMode::Orbitator {
                    self.orbit_dynamics = self.orbit_dynamics.cycle();
                    self.orbitator_engine.set_dynamics(self.orbit_dynamics);
                    #[cfg(feature = "native-audio")]
                    native_audio::set_orbit_dynamics(self.orbit_dynamics);
                } else if self.mode == EngineMode::Autokrator {
                    let f = self.v8_engine.b3_label();
                    if let Some(idx) = crate::v8::AutoFeel::ALL.iter().position(|&feel| feel.label() == f) {
                        let next = crate::v8::AutoFeel::ALL[(idx + 1) % crate::v8::AutoFeel::ALL.len()];
                        self.v8_engine.set_auto_feel(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_auto_feel(next);
                    }
                } else if self.mode == EngineMode::Rotator {
                    let d = self.v8_engine.b3_label();
                    if let Some(idx) = crate::v8::RotorDepth::ALL.iter().position(|&dep| dep.label() == d) {
                        let next = crate::v8::RotorDepth::ALL[(idx + 1) % crate::v8::RotorDepth::ALL.len()];
                        self.v8_engine.set_rotor_depth(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_rotor_depth(next);
                    }
                } else if self.mode == EngineMode::Bombardino {
                    let d = self.v8_engine.b3_label();
                    if let Some(idx) = crate::v8::BombardinoMelody::ALL.iter().position(|&dan| dan.label() == d) {
                        let next = crate::v8::BombardinoMelody::ALL[(idx + 1) % crate::v8::BombardinoMelody::ALL.len()];
                        self.v8_engine.set_bombardino_melody(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_bombardino_melody(next);
                    }
                } else if self.mode == EngineMode::Trex {
                    let d = self.v8_engine.b3_label();
                    if let Some(idx) = crate::v8::TrexDanger::ALL.iter().position(|&dan| dan.label() == d) {
                        let next = crate::v8::TrexDanger::ALL[(idx + 1) % crate::v8::TrexDanger::ALL.len()];
                        self.v8_engine.set_trex_danger(next);
                        #[cfg(feature = "native-audio")]
                        native_audio::set_trex_danger(next);
                    }
                } else {
                    self.additional_notes = (self.additional_notes + 1) % 4;
                    #[cfg(feature = "native-audio")]
                    native_audio::set_additional_octaves(self.additional_notes);
                }
                action = 6;
                ButtonFlow::Consume
            }
        };

        if action != 0 {
            DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 500, Ordering::Release);
            // Stage 6.0.1: SHIFT+B1..B3 change engine state but the paint loop
            // is pull-based; without a request the old frame stays until SHIFT
            // is released and native firmware paints again. on_button runs on
            // the owning UI thread, so this satisfies the SDK repaint contract.
            draw::repaint_painted();
        }
        probe::button_event(
            event.code,
            event.pressed,
            event.shift,
            self.is_16_levels_active(),
            action,
        );
        flow
    }

    fn on_encoder(&mut self, event: EncoderEvent) -> EncoderFlow {
        let _guard = UiEventGuard::enter();
        if self.browser.open {
            self.browser.turn(event.delta);
            DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 500, Ordering::Release);
            draw::repaint_painted();
            return EncoderFlow::Consume;
        }
        if !self.enabled || !self.is_16_levels_active() || SHIFT_ACTIVE.load(Ordering::Acquire) {
            return EncoderFlow::Forward;
        }
        let rate = self.scheduler.rate().shifted(event.delta);
        if self.scheduler.set_rate(rate) {
            #[cfg(feature = "native-audio")]
            native_audio::set_rate(rate);
            DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 500, Ordering::Release);
        }
        EncoderFlow::Consume
    }

    #[cfg(feature = "native-audio")]
    fn note_interceptor(&self) -> Option<mpc_sample_sdk::NoteInterceptor> {
        Some(native_audio::capture)
    }

    fn surface_observer(&self) -> Option<fn(SurfaceEvent)> {
        Some(observe_surface)
    }

    fn on_pad(&mut self, event: PadEvent) -> PadFlow {
        if event.action == PadAction::Press && SHIFT_ACTIVE.load(Ordering::Acquire) {
            self.current_screen = Screen::Other;
            self.in_16_levels = false;
            IN_16_LEVELS_ACTIVE.store(false, Ordering::Release);
            self.reset_engine_state();
        }
        if !self.is_16_levels_active() {
            if event.action == PadAction::Press && self.current_screen == Screen::Sample {
                if let Ok(pad) = u8::try_from(event.pad) {
                    if pad < 16 {
                        native_audio::set_active_sample_pad(pad, 36 + pad);
                    }
                }
            }
            return PadFlow::Forward;
        }
        if !self.enabled {
            return PadFlow::Forward;
        }
        if let Ok(pad) = u8::try_from(event.pad) {
            if pad < 16 && SHORTCUT_PADS.load(Ordering::Acquire) & (1 << pad) != 0 {
                return PadFlow::Forward;
            }
            match event.action {
                PadAction::Press => {
                    match self.mode {
                        EngineMode::Melody => self.melody_engine.press(pad, event.velocity),
                        EngineMode::Mutator => self.mutator_engine.press(pad, event.velocity),
                        EngineMode::Acordator => self.acordator_engine.press(pad, event.velocity),
                        EngineMode::Orbitator => self.orbitator_engine.press(pad, event.velocity),
                        EngineMode::Autokrator | EngineMode::Rotator | EngineMode::Trex | EngineMode::Bombardino => {
                            self.v8_engine.press(pad, event.velocity)
                        }
                        _ => self.engine.press(pad, event.velocity),
                    }
                }
                PadAction::Release => {
                    match self.mode {
                        EngineMode::Melody => self.melody_engine.release(pad),
                        EngineMode::Mutator => self.mutator_engine.release(pad),
                        EngineMode::Acordator => self.acordator_engine.release(pad),
                        EngineMode::Orbitator => self.orbitator_engine.release(pad),
                        EngineMode::Autokrator | EngineMode::Rotator | EngineMode::Trex | EngineMode::Bombardino => {
                            self.v8_engine.release(pad)
                        }
                        _ => self.engine.release(pad),
                    }
                    if self.enabled && self.is_16_levels_active() {
                        return PadFlow::Consume;
                    }
                }
            }
        }
        // Physical strikes remain audible. Scheduled retriggers will be
        // connected after the live input object and tempo clock are validated.
        PadFlow::Forward
    }

    fn on_pitch(&mut self, applied: i32) -> i32 {
        self.current_screen = Screen::Sample;
        self.in_16_levels = true;
        IN_16_LEVELS_ACTIVE.store(self.is_16_levels_active(), Ordering::Release);
        DASHBOARD_REFRESH_UNTIL_MS.store(clock::now_ms() + 500, Ordering::Release);
        applied
    }

    fn on_paint(&mut self, graphics: &mut mpc_sample_sdk::draw::Graphics, event: PaintEvent) {
        let _guard = PaintGuard::enter();
        self.sync_navigation(event.sample_page, event.chop_mode);
        if !event.sample_page {
            return;
        }
        probe::on_paint();
        if self.browser.open && !self.is_16_levels_active() {
            self.browser.close();
        }
        let now = clock::now_ms();
        // `diag::tick()` runs on the background tempo worker thread (src/tempo.rs),
        // keeping file I/O and stderr logging out of UI paint & module mutex.
        let preview = PREVIEW_STATE.load(Ordering::Acquire);
        // Variant S (KOM 280): HOLD armed without active/latched pads stays
        // still so SHIFT repaints cannot crank an idle scene.
        let running = (preview & PAD_MASK) != 0;
        let (anim_ms, last_anim_now_ms) =
            advance_anim_ms(self.anim_ms, self.last_anim_now_ms, now as u64, running);
        self.anim_ms = anim_ms;
        self.last_anim_now_ms = last_anim_now_ms;
        diag::set_context(
            self.mode as u8,
            self.enabled,
            preview & HOLD_ENABLED != 0,
            self.is_16_levels_active(),
            self.mutator_frozen,
        );
        let active = preview & PAD_MASK;
        let target_leds = if self.is_16_levels_active() { active } else { 0 };
        let changed = self.led_mask ^ target_leds;
        for pad in 0..16 {
            if changed & (1 << pad) != 0 {
                if target_leds & (1 << pad) != 0 {
                    let _ = lighting::send_pad_light(pad as u8, 0x00ff00, 1.0);
                } else {
                    lighting::restore_pad_rgb(pad as u8);
                }
            }
        }
        self.led_mask = target_leds;
        if !self.is_16_levels_active() {
            let frames = CLEAR_FRAMES.load(Ordering::Acquire);
            if frames > 0 {
                CLEAR_FRAMES.store(frames - 1, Ordering::Release);
                if frames == 1 {
                    // Last clearing frame: let the firmware redraw its own
                    // softkey captions instead of leaving black rectangles.
                    draw::repaint_painted();
                } else {
                    unsafe {
                        graphics.colour(0xff000000);
                        graphics.rect(14, 48, 292, 30);
                        graphics.rect(13, 5, 294, 25);
                    }
                }
            }
            return;
        }
        let shift_active = SHIFT_ACTIVE.load(Ordering::Acquire);
        let show_shift_menu = self.is_16_levels_active() && shift_active;
        let show_overlay = self.is_16_levels_active() && self.enabled;
        if !show_shift_menu && !show_overlay && !self.browser.open {
            let frames = CLEAR_FRAMES.load(Ordering::Acquire);
            if frames > 0 {
                CLEAR_FRAMES.store(frames - 1, Ordering::Release);
                if frames == 1 {
                    // Last clearing frame: let the firmware redraw its own
                    // softkey captions instead of leaving black rectangles.
                    draw::repaint_painted();
                } else {
                    unsafe {
                        graphics.colour(0xff000000);
                        graphics.rect(14, 48, 292, 30);
                        graphics.rect(13, 5, 294, 25);
                    }
                }
            }
            return;
        }
        let b2_label = match self.mode {
            EngineMode::Melody => self.melody_bars.label(),
            EngineMode::Mutator => self.mutator_intensity.label(),
            EngineMode::Acordator => self.chord_mood.label(),
            EngineMode::Orbitator => self.orbit_atmosphere.label(),
            EngineMode::Autokrator => self.v8_engine.b2_label(),
            EngineMode::Rotator => self.v8_engine.b2_label(),
            EngineMode::Trex => self.v8_engine.b2_label(),
            EngineMode::Bombardino => self.v8_engine.b2_label(),
            EngineMode::Off => "",
            _ => self.engine.pattern().label(),
        };
        let b3_formatted;
        let b3_label = match self.mode {
            EngineMode::Melody => self.melody_variant.label(),
            EngineMode::Mutator => self.mutator_b3_caption(),
            EngineMode::Acordator => self.voicing_style.label(),
            EngineMode::Orbitator => self.orbit_dynamics.label(),
            EngineMode::Autokrator => self.v8_engine.b3_label(),
            EngineMode::Rotator => self.v8_engine.b3_label(),
            EngineMode::Trex => self.v8_engine.b3_label(),
            EngineMode::Bombardino => self.v8_engine.b3_label(),
            EngineMode::Off => "",
            _ => {
                b3_formatted = format!("+{}", self.additional_notes);
                &b3_formatted
            }
        };
        // H03 (0.0.9.9): read HOLD fresh right before the splash draw. The
        // `preview` snapshot was taken at the top of on_paint and could be one
        // frame stale, shifting the graphics by one frame on HOLD toggle.
        // This is UI-only and does not touch PAD_MASK / audio.
        let hold_ui = PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED != 0;
        // SAFETY: on_paint supplies the live Graphics object on the app's
        // paint path.
        unsafe {
            splash::draw_arp_overlay(
                graphics,
                show_shift_menu,
                self.enabled || self.browser.open,
                self.mode,
                b2_label,
                b3_label,
                (
                    active.count_ones() as u8,
                    hold_ui,
                    self.scheduler.rate().label(),
                ),
                self.mutator_frozen,
                self.anim_ms,
            )
        }
        // 0.0.9.5: menu covers ONLY the left stage; the regular overlay above
        // has already painted the right info panel with its frozen lower card.
        if self.browser.open {
            // SAFETY: on_paint supplies the live Graphics handle.
            unsafe { self.browser.paint(graphics, self.mode); }
        }
        // Keep our overlay painted over the firmware's moving playhead. The
        // request stays on the UI thread (on_paint) and is throttled to ~30 Hz;
        // no background repaint thread is reintroduced (see 6.0-c/core).
        if show_shift_menu || show_overlay || self.browser.open {
            let last = LAST_UI_REPAINT_MS.load(Ordering::Relaxed);
            if now.saturating_sub(last) >= 33 {
                LAST_UI_REPAINT_MS.store(now, Ordering::Relaxed);
                draw::repaint_painted();
            }
        }
    }
}

/// Build marker: exported only when the real note engine (`native-audio`) is
/// compiled in. `scripts/verify-v070.py` checks for it in the deployed .so.
#[cfg(feature = "native-audio")]
#[unsafe(no_mangle)]
pub static GATOR_NATIVE_AUDIO: u8 = 1;

impl Drop for ArpeggiGator {
    fn drop(&mut self) {
        // Best-effort, non-blocking teardown. No firmware hook is unmapped here:
        // the SDK deliberately keeps committed branches live until process exit.
        // Everything installed by the card lives in volatile /run and in RAM and
        // is gone after the MPC restarts.
        crate::tempo::stop_monitor();
        #[cfg(feature = "native-audio")]
        crate::native_audio::panic();
        lighting::restore_pad_rgbs();
    }
}

mpc_sample_sdk::export_mod!(ArpeggiGator);

#[cfg(test)]
mod animation_input_tests {
    use super::*;
    use std::sync::Mutex;

    static INPUT_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn surface(code: i32, status: u8, velocity: u8) -> SurfaceEvent {
        SurfaceEvent {
            surface: 0,
            code,
            payload: 0,
            status,
            kind: status & 0xf0,
            note: 0,
            velocity,
        }
    }

    #[test]
    fn encoder_controls_rate_only_in_active_arp_without_shift() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        let turn = EncoderEvent {
            surface: 0,
            delta: 1,
        };
        SHIFT_ACTIVE.store(false, Ordering::Release);
        assert_eq!(module.on_encoder(turn), EncoderFlow::Forward);
        assert_eq!(module.scheduler.rate(), StepRate::Sixteenth);
        module.enabled = true;
        module.in_16_levels = true;
        assert_eq!(module.on_encoder(turn), EncoderFlow::Consume);
        assert_eq!(module.scheduler.rate(), StepRate::SixteenthTriplet);
        SHIFT_ACTIVE.store(true, Ordering::Release);
        assert_eq!(module.on_encoder(turn), EncoderFlow::Forward);
        assert_eq!(module.scheduler.rate(), StepRate::SixteenthTriplet);
        SHIFT_ACTIVE.store(false, Ordering::Release);
        module.in_16_levels = false;
        assert_eq!(module.on_encoder(turn), EncoderFlow::Forward);
    }

    #[test]
    fn animation_tracks_physical_pads_through_release_and_mode_changes() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        SHIFT_ACTIVE.store(false, Ordering::Release);
        PHYSICAL_PADS.store(0, Ordering::Release);
        SHORTCUT_PADS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        PREVIEW_STATE.store(0, Ordering::Release);
        observe_surface(surface(0, 0x99, 100));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0);
        observe_surface(surface(0, 0x89, 0));

        PREVIEW_STATE.store(PREVIEW_ENABLED, Ordering::Release);
        observe_surface(surface(0, 0x99, 100));
        observe_surface(surface(1, 0x99, 100));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b11);
        // Other buttons, pressure, and out-of-range codes do not alter the pads.
        observe_surface(surface(0, 0x80, 0));
        observe_surface(surface(1, 0xa9, 64));
        observe_surface(surface(16, 0x99, 100));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b11);
        observe_surface(surface(0, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b10);
        observe_surface(surface(1, 0x99, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0);
        assert!(DASHBOARD_REFRESH_UNTIL_MS.load(Ordering::Acquire) >= clock::now_ms());

        // A fast tap leaves no pad held.
        observe_surface(surface(15, 0x99, 127));
        observe_surface(surface(15, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0);
        PREVIEW_STATE.store(PREVIEW_ENABLED | HOLD_ENABLED, Ordering::Release);
        for pad in 0..4 {
            observe_surface(surface(pad, 0x99, 100));
            observe_surface(surface(pad, 0x89, 0));
        }
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b1111);
        observe_surface(surface(1, 0x99, 100));
        observe_surface(surface(1, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b1101);
        // A shortcut must neither toggle an existing latch nor add a new one,
        // even if SHIFT is released before the pad.
        SHIFT_ACTIVE.store(true, Ordering::Release);
        observe_surface(surface(0, 0x99, 100));
        observe_surface(surface(15, 0x99, 100));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b1101);
        assert_eq!(SHORTCUT_PADS.load(Ordering::Acquire), 1 | (1 << 15));
        SHIFT_ACTIVE.store(false, Ordering::Release);
        observe_surface(surface(0, 0x89, 0));
        observe_surface(surface(15, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0b1101);
        assert_eq!(SHORTCUT_PADS.load(Ordering::Acquire), 0);
        PREVIEW_STATE.store(0, Ordering::Release);
    }

    fn button_ev(code: u32, pressed: bool, shift: bool) -> ButtonEvent {
        ButtonEvent {
            event: 0,
            bytes: [0; 16],
            code,
            value: if pressed { button::PRESSED } else { 0 },
            pressed,
            shift,
            erase: false,
            surface: 0,
        }
    }

    #[test]
    fn shift_menu_and_softkeys_track_16_levels_and_navigation() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // 1. Initial state: on Sample screen, 16 Levels inactive.
        assert!(!module.is_16_levels_active());
        // SHIFT+B1/B2/B3 must be forwarded to native firmware.
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, true)),
            ButtonFlow::Forward
        );
        assert!(!module.enabled);

        // 2. Press 16 LEVELS: enters 16 Levels.
        assert_eq!(
            module.on_button(button_ev(button::LEVELS, true, false)),
            ButtonFlow::Forward
        );
        assert!(module.is_16_levels_active());
        // Now SHIFT+B1 toggles ARP and is consumed.
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, true)),
            ButtonFlow::Consume
        );
        assert!(module.enabled);
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, false, true)),
            ButtonFlow::Consume
        );

        // 3. Press SEQ, then SAMPLE: switches to SEQ, then returns to SAMPLE.
        assert_eq!(
            module.on_button(button_ev(BUTTON_SEQ, true, false)),
            ButtonFlow::Forward
        );
        assert!(!module.is_16_levels_active());
        assert_eq!(module.current_screen, Screen::Other);

        // Outside 16 Levels, SHIFT+B1 is forwarded to native.
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, true)),
            ButtonFlow::Forward
        );

        // Press SAMPLE to return to Sample screen.
        assert_eq!(
            module.on_button(button_ev(BUTTON_SAMPLE, true, false)),
            ButtonFlow::Forward
        );
        assert_eq!(module.current_screen, Screen::Sample);
        // Returning from SEQ leaves 16 Levels OFF!
        assert!(!module.is_16_levels_active());

        // In normal Sample mode, SHIFT+B1 is forwarded to native (Loop Lock / Normalize).
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, true)),
            ButtonFlow::Forward
        );

        // 4. Press 16 LEVELS again: re-enters 16 Levels!
        assert_eq!(
            module.on_button(button_ev(button::LEVELS, true, false)),
            ButtonFlow::Forward
        );
        assert!(module.is_16_levels_active());

        // In re-entered 16 Levels, SHIFT+B1 is consumed by ArpeggiGator!
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, true)),
            ButtonFlow::Consume
        );
    }

    #[test]
    fn pressing_sample_while_in_16_levels_preserves_16_levels() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // Enter 16 Levels.
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // Pressing SAMPLE while already on Sample page does not exit 16 Levels.
        assert_eq!(
            module.on_button(button_ev(BUTTON_SAMPLE, true, false)),
            ButtonFlow::Forward
        );
        assert!(module.is_16_levels_active());
    }

    #[test]
    fn pressing_16_levels_while_on_other_screen_is_ignored() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // Navigate to PAD FX.
        module.on_button(button_ev(BUTTON_PAD_FX, true, false));
        assert_eq!(module.current_screen, Screen::Other);
        assert!(!module.is_16_levels_active());

        // 16 LEVELS button on other screens does not enter 16 Levels.
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(!module.is_16_levels_active());
        assert_eq!(module.current_screen, Screen::Other);
    }

    #[test]
    fn shift_levels_type_selection_does_not_toggle_16_levels() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // Enter 16 Levels.
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // SHIFT + 16 LEVELS is TYPE selection; it must not exit 16 Levels.
        module.on_button(button_ev(button::LEVELS, true, true));
        assert!(module.is_16_levels_active());
    }

    #[test]
    fn shortcut_pad_press_exits_16_levels() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // Enter 16 Levels.
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // Press SHIFT + PAD 16 (pad index 15, Project shortcut).
        SHIFT_ACTIVE.store(true, Ordering::Release);
        module.on_pad(PadEvent {
            action: PadAction::Press,
            input: 0,
            source: 0,
            pad: 15,
            properties: 0,
            velocity: 1.0,
        });
        assert_eq!(module.current_screen, Screen::Other);
        assert!(!module.is_16_levels_active());
        SHIFT_ACTIVE.store(false, Ordering::Release);
    }

    #[test]
    fn native_lighting_synchronizes_16_levels_state() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        let unlit = u64::from(0.0_f32.to_bits()) << 32 | 0x00ff_ffff;
        let p1_lit = u64::from(1.0_f32.to_bits()) << 32 | 0x000a_000f;
        let p15_lit = u64::from(1.0_f32.to_bits()) << 32 | 0x0096_00ef;

        // Initial hardware state: outside 16 levels.
        lighting::observe(0x1000, 1, unlit);
        lighting::observe(0x1000, 15, unlit);
        assert!(lighting::has_native_lighting());
        assert!(!lighting::is_16_levels_lit());

        // Button LEVELS pressed to enter 16 Levels:
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.in_16_levels);

        // Hardware confirms 16 Levels by lighting chromatic purple pads:
        lighting::observe(0x1000, 1, p1_lit);
        lighting::observe(0x1000, 15, p15_lit);
        assert!(lighting::is_16_levels_lit());
        assert!(module.is_16_levels_active());

        // Native hardware turns off 16 Levels (e.g. shortcut pad dialog):
        lighting::observe(0x1000, 1, unlit);
        lighting::observe(0x1000, 15, unlit);
        assert!(!lighting::is_16_levels_lit());
        assert!(!module.is_16_levels_active());

        // When returning to Sample screen, navigation sync synchronizes in_16_levels:
        module.sync_navigation(true, false);
        assert!(!module.in_16_levels);

        // Next button LEVELS press correctly enters 16 levels (no inversion!):
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.in_16_levels);

        lighting::reset_lighting();
    }

    #[test]
    fn melody_mode_softkey_selection_and_pad_switching() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // Enter 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());
        assert_eq!(module.mode, EngineMode::Off);

        // 1st SHIFT+B1 -> enters Arp
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Arp);
        assert!(module.enabled);

        // 2nd SHIFT+B1 -> enters Melody
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Melody);
        assert!(module.enabled);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & MODE_MELODY, MODE_MELODY);

        // In Melody: SHIFT+B2 cycles bars
        assert_eq!(module.melody_bars, BarLength::Bars2);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.melody_bars, BarLength::Bars4);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.melody_bars, BarLength::Bars8);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.melody_bars, BarLength::Bars16);

        // In Melody: SHIFT+B3 cycles melody variants MEL1..MEL9
        assert_eq!(module.melody_variant, MelodyVariant::Mel1);
        for expected in [
            MelodyVariant::Mel2,
            MelodyVariant::Mel3,
            MelodyVariant::Mel4,
            MelodyVariant::Mel5,
            MelodyVariant::Mel6,
            MelodyVariant::Mel7,
            MelodyVariant::Mel8,
            MelodyVariant::Mel9,
            MelodyVariant::Mel1,
        ] {
            module.on_button(button_ev(BUTTON_B3, true, true));
            module.on_button(button_ev(BUTTON_B3, false, true));
            assert_eq!(module.melody_variant, expected);
        }

        // In Melody with HOLD: test pad switching and single-pad latch
        // Turn HOLD on (click DATA wheel)
        module.on_button(button_ev(button::DATA, true, false));
        module.on_button(button_ev(button::DATA, false, false));
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // Strike Pad 1
        observe_surface(surface(1, 0x99, 100));
        observe_surface(surface(1, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 1 << 1);

        // Strike Pad 5: voice steals! Pad 1 turns off, Pad 5 latches!
        observe_surface(surface(5, 0x99, 100));
        observe_surface(surface(5, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 1 << 5);

        // Strike Pad 5 again: toggles off!
        observe_surface(surface(5, 0x99, 100));
        observe_surface(surface(5, 0x89, 0));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0);

        // 3rd SHIFT+B1 -> advances to Mutator
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Mutator);
        assert!(module.enabled);

        // In Mutator: SHIFT+B2 cycles intensity (Subtle -> Wild -> Chaos -> Subtle)
        assert_eq!(module.mutator_intensity, MutationIntensity::Subtle);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.mutator_intensity, MutationIntensity::Wild);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.mutator_intensity, MutationIntensity::Chaos);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.mutator_intensity, MutationIntensity::Subtle);

        // In Mutator: SHIFT+B3 toggles freeze and the caption follows it
        assert!(!module.mutator_engine.is_frozen());
        assert_eq!(module.mutator_b3_caption(), "FRZ OFF");
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert!(module.mutator_engine.is_frozen());
        assert_eq!(module.mutator_b3_caption(), "FRZ ON");
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert!(!module.mutator_engine.is_frozen());
        assert_eq!(module.mutator_b3_caption(), "FRZ OFF");

        // 4th SHIFT+B1 -> advances to Acordator
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Acordator);
        assert!(module.enabled);

        // In Acordator: SHIFT+B2 cycles mood (Warm -> Sad -> Space -> Cinema -> Warm)
        assert_eq!(module.chord_mood, ChordMood::Warm);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.chord_mood, ChordMood::Sad);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.chord_mood, ChordMood::Space);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.chord_mood, ChordMood::Cinema);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.chord_mood, ChordMood::Warm);

        // In Acordator: SHIFT+B3 cycles style (Strum -> Pulse -> Wave -> Strum)
        assert_eq!(module.voicing_style, VoicingStyle::Strum);
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.voicing_style, VoicingStyle::Pulse);
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.voicing_style, VoicingStyle::Wave);
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.voicing_style, VoicingStyle::Strum);

        // 5th SHIFT+B1 -> advances to Orbitator
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Orbitator);
        assert!(module.enabled);

        // In Orbitator: SHIFT+B2 cycles atmosphere (Ambient -> Space -> Dark -> Rhythm -> Ambient)
        assert_eq!(module.orbit_atmosphere, OrbitAtmosphere::Ambient);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.orbit_atmosphere, OrbitAtmosphere::Space);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.orbit_atmosphere, OrbitAtmosphere::Dark);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.orbit_atmosphere, OrbitAtmosphere::Rhythm);
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.orbit_atmosphere, OrbitAtmosphere::Ambient);

        // In Orbitator: SHIFT+B3 cycles dynamics (Calm -> Flow -> Wild -> Calm)
        assert_eq!(module.orbit_dynamics, OrbitDynamics::Calm);
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.orbit_dynamics, OrbitDynamics::Flow);
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.orbit_dynamics, OrbitDynamics::Wild);
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.orbit_dynamics, OrbitDynamics::Calm);

        // 6th SHIFT+B1 -> advances to Autokrator
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Autokrator);
        assert!(module.enabled);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & MODE_MELODY, MODE_MELODY);

        // In Autokrator: SHIFT+B2 cycles pattern
        assert_eq!(module.v8_engine.b2_label(), AutoPattern::default().label());
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.v8_engine.b2_label(), AutoPattern::Euclid7_16_5_12.label());

        // In Autokrator: SHIFT+B3 cycles feel
        assert_eq!(module.v8_engine.b3_label(), AutoFeel::default().label());
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.v8_engine.b3_label(), AutoFeel::Rot1.label());

        // 7th SHIFT+B1 -> advances to Rotator
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Rotator);
        assert!(module.enabled);

        // In Rotator: SHIFT+B2 cycles orbit
        assert_eq!(module.v8_engine.b2_label(), RotorOrbit::default().label());
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.v8_engine.b2_label(), RotorOrbit::Stutter.label());

        // In Rotator: SHIFT+B3 cycles depth
        assert_eq!(module.v8_engine.b3_label(), RotorDepth::default().label());
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.v8_engine.b3_label(), RotorDepth::Medium.label());

        // 8th SHIFT+B1 -> advances to Trex
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Trex);
        assert!(module.enabled);

        // In Trex: SHIFT+B2 cycles chase
        assert_eq!(module.v8_engine.b2_label(), TrexChase::default().label());
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        assert_eq!(module.v8_engine.b2_label(), TrexChase::Hunt.label());

        // In Trex: SHIFT+B3 cycles danger
        assert_eq!(module.v8_engine.b3_label(), TrexDanger::default().label());
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.v8_engine.b3_label(), TrexDanger::Med.label());

        // 9th SHIFT+B1 -> Bombardino; B2/B3 select fixed density/melody.
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Bombardino);
        assert_eq!(module.v8_engine.b2_label(), "TAXI");
        assert_eq!(module.v8_engine.b3_label(), "GLIDE");
        module.on_button(button_ev(BUTTON_B2, true, true));
        module.on_button(button_ev(BUTTON_B2, false, true));
        module.on_button(button_ev(BUTTON_B3, true, true));
        module.on_button(button_ev(BUTTON_B3, false, true));
        assert_eq!(module.v8_engine.b2_label(), "CLIMB");
        assert_eq!(module.v8_engine.b3_label(), "BANK");

        // 10th SHIFT+B1 -> returns to Off
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Off);
        assert!(!module.enabled);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire), 0);

        lighting::reset_lighting();
    }

    #[test]
    fn melody_mode_navigating_away_and_returning_to_16_levels_resets_cleanly() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // 1. Enter 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // 2. Turn on Melody Mode (2x SHIFT+B1)
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Melody);
        assert!(module.enabled);

        // 3. User navigates away to another screen (e.g. SEQ button)
        module.on_button(button_ev(BUTTON_SEQ, true, false));
        assert_eq!(module.current_screen, Screen::Other);
        assert!(!module.is_16_levels_active());
        assert!(!module.enabled);
        assert_eq!(module.mode, EngineMode::Off);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire), 0);

        // 4. User navigates back to SAMPLE screen
        module.on_button(button_ev(BUTTON_SAMPLE, true, false));
        assert_eq!(module.current_screen, Screen::Sample);
        assert!(!module.is_16_levels_active());
        assert!(!module.enabled);
        assert_eq!(module.mode, EngineMode::Off);

        // 5. User re-enters 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());
        // Clean initial state: not enabled, mode is OFF!
        assert!(!module.enabled);
        assert_eq!(module.mode, EngineMode::Off);

        // 6. User presses SHIFT: mode must still be Off (no phantom gator!)
        SHIFT_ACTIVE.store(true, Ordering::Release);
        assert_eq!(module.mode, EngineMode::Off);
        assert!(!module.enabled);

        // 7. Pressing SHIFT+B1 cleanly turns on ARP mode first
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Arp);
        assert!(module.enabled);

        SHIFT_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
    }

    #[test]
    fn loop_button_is_consumed_in_16_levels_and_cancelled_by_stop_or_levels() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // 1. Outside 16 Levels: LOOP button (74) toggles loop audition state.
        assert_eq!(module.on_button(button_ev(74, true, false)), ButtonFlow::Forward);
        assert!(module.loop_audition_active);

        // 2. Pressing STOP (81) turns off loop audition state and schedules dashboard refresh.
        assert_eq!(module.on_button(button_ev(81, true, false)), ButtonFlow::Forward);
        assert!(!module.loop_audition_active);
        assert!(DASHBOARD_REFRESH_UNTIL_MS.load(Ordering::Acquire) >= clock::now_ms());

        // 3. Toggling LOOP on again, then entering 16 Levels (40): cancels loop audition.
        assert_eq!(module.on_button(button_ev(74, true, false)), ButtonFlow::Forward);
        assert!(module.loop_audition_active);
        assert_eq!(module.on_button(button_ev(button::LEVELS, true, false)), ButtonFlow::Forward);
        assert!(!module.loop_audition_active);
        assert!(module.is_16_levels_active());

        // 4. Inside 16 Levels: LOOP button (74) is consumed and does not activate audition!
        assert_eq!(module.on_button(button_ev(74, true, false)), ButtonFlow::Consume);
        assert!(!module.loop_audition_active);
    }

    #[test]
    fn hold_persists_across_engine_modes_and_resets_in_off() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // 1. Enter 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // Initially HOLD is off
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // Turn on ARP (SHIFT + B1)
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Arp);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // 2. Enable HOLD (click DATA wheel)
        module.on_button(button_ev(button::DATA, true, false));
        module.on_button(button_ev(button::DATA, false, false));
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // 3. Cycle through active modes: Melody -> Mutator -> Acordator -> Orbitator -> Autokrator -> Rotator -> Trex
        for expected_mode in [
            EngineMode::Melody,
            EngineMode::Mutator,
            EngineMode::Acordator,
            EngineMode::Orbitator,
            EngineMode::Autokrator,
            EngineMode::Rotator,
            EngineMode::Trex,
            EngineMode::Bombardino,
        ] {
            module.on_button(button_ev(BUTTON_B1, true, true));
            module.on_button(button_ev(BUTTON_B1, false, true));
            assert_eq!(module.mode, expected_mode);
            assert_ne!(
                PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED,
                0,
                "HOLD should persist when transitioning to {:?}",
                expected_mode
            );
        }

        // 4. Next SHIFT + B1 transitions Trex -> Off
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Off);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire), 0);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // 5. Next SHIFT + B1 transitions Off -> Arp: starts with default HOLD: OFF
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        assert_eq!(module.mode, EngineMode::Arp);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        lighting::reset_lighting();
    }

    #[test]
    fn live_sample_browsing_persists_hold_and_redirects_pads_until_double_stop() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // 1. Enter 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // 2. Turn on Mutator Mode (3x SHIFT+B1)
        for _ in 0..3 {
            module.on_button(button_ev(BUTTON_B1, true, true));
            module.on_button(button_ev(BUTTON_B1, false, true));
        }
        assert_eq!(module.mode, EngineMode::Mutator);
        assert!(module.enabled);

        // 3. Enable HOLD (click DATA wheel)
        module.on_button(button_ev(button::DATA, true, false));
        module.on_button(button_ev(button::DATA, false, false));
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // 4. Latch Pad 0 in 16 Levels
        observe_surface(surface(0, 0x99, 100));
        observe_surface(surface(0, 0x89, 0));
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & PAD_MASK, 0);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & 1, 1);

        // 5. User exits 16 Levels to main SAMPLE screen (press 16 LEVELS)
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(!module.is_16_levels_active());
        assert_eq!(module.current_screen, Screen::Sample);

        // Assert: ArpeggiGator continues running in background!
        assert!(BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));
        assert!(module.enabled);
        assert_eq!(module.mode, EngineMode::Mutator);
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & 1, 1);

        // 6. On SAMPLE screen, user hits physical Pad 5 (selects sample slot 5)
        observe_surface(surface(5, 0x99, 100));
        observe_surface(surface(5, 0x89, 0));
        assert_eq!(native_audio::active_sample_pad(), Some(5));
        assert_eq!(native_audio::active_sample_note(), 41); // 36 + 5
        // Assert: latched 16 Levels chord was NOT corrupted or overwritten
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & 1, 1);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & (1 << 5), 0);

        // 7. User hits physical Pad 9 (selects sample slot 9)
        observe_surface(surface(9, 0x99, 100));
        observe_surface(surface(9, 0x89, 0));
        assert_eq!(native_audio::active_sample_pad(), Some(9));
        assert_eq!(native_audio::active_sample_note(), 45); // 36 + 9

        // 8. Press STOP once: stops sequence only, background arpeggiator STILL PLAYS!
        assert_eq!(module.on_button(button_ev(81, true, false)), ButtonFlow::Forward);
        assert!(BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));
        assert!(module.enabled);
        assert_eq!(module.mode, EngineMode::Mutator);
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // 9. Press STOP second time (double STOP): completely halts voices and resets engine!
        assert_eq!(module.on_button(button_ev(81, true, false)), ButtonFlow::Forward);
        assert!(!BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));
        assert!(!module.enabled);
        assert_eq!(module.mode, EngineMode::Off);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire), 0);
        assert_eq!(native_audio::active_sample_pad(), None);

        lighting::reset_lighting();
    }

    #[test]
    fn live_sample_browsing_reentering_16_levels_resumes_seamlessly() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        // 1. Enter 16 Levels, turn on ARP, enable HOLD, latch Pad 0
        module.on_button(button_ev(button::LEVELS, true, false));
        module.on_button(button_ev(BUTTON_B1, true, true));
        module.on_button(button_ev(BUTTON_B1, false, true));
        module.on_button(button_ev(button::DATA, true, false));
        module.on_button(button_ev(button::DATA, false, false));
        observe_surface(surface(0, 0x99, 100));
        observe_surface(surface(0, 0x89, 0));
        assert_eq!(module.mode, EngineMode::Arp);

        // 2. Exit to Sample screen
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(!module.is_16_levels_active());
        assert!(BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));

        // 3. Browse to Pad 3
        observe_surface(surface(3, 0x99, 100));
        observe_surface(surface(3, 0x89, 0));
        assert_eq!(native_audio::active_sample_pad(), Some(3));

        // 4. Re-enter 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());
        assert!(!BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));
        assert!(module.enabled);
        assert_eq!(module.mode, EngineMode::Arp);

        // 5. Turn off HOLD via DATA wheel
        module.on_button(button_ev(button::DATA, true, false));
        module.on_button(button_ev(button::DATA, false, false));
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // 6. Now exit 16 Levels: with HOLD disabled, engine resets cleanly
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(!module.is_16_levels_active());
        assert!(!BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));
        assert!(!module.enabled);
        assert_eq!(module.mode, EngineMode::Off);

        lighting::reset_lighting();
    }

    #[test]
    fn mutator_mute_sample_pad_lighting_restoration() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        LAST_STOP_MS.store(0, Ordering::Release);
        BACKGROUND_PLAYBACK_ACTIVE.store(false, Ordering::Release);
        lighting::reset_lighting();
        let mut module = ArpeggiGator::default();
        module.on_start();

        let sample_color = u64::from(1.0_f32.to_bits()) << 32 | 0x0003_0f14;
        let unlit = u64::from(0.0_f32.to_bits()) << 32 | 0x00ff_ffff;
        let p1_lit = u64::from(1.0_f32.to_bits()) << 32 | 0x000a_000f;
        let p15_lit = u64::from(1.0_f32.to_bits()) << 32 | 0x0096_00ef;

        lighting::observe(0x2000, 0, sample_color);
        for pad in 1..16 {
            lighting::observe(0x2000, pad, unlit);
        }

        // 1. Enter 16 Levels
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.in_16_levels);
        lighting::observe(0x2000, 1, p1_lit);
        lighting::observe(0x2000, 15, p15_lit);
        assert!(module.is_16_levels_active());

        // Cycle to Mutator (3x SHIFT+B1: ARP -> MELODY -> MUTATOR)
        for _ in 0..3 {
            module.on_button(button_ev(BUTTON_B1, true, true));
            module.on_button(button_ev(BUTTON_B1, false, true));
        }
        assert_eq!(module.mode, EngineMode::Mutator);

        // Turn on HOLD
        module.on_button(button_ev(button::DATA, true, false));
        module.on_button(button_ev(button::DATA, false, false));
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);

        // Latch pad 1
        observe_surface(surface(1, 0x99, 100));
        observe_surface(surface(1, 0x89, 0));

        // 2. Exit 16 Levels to SAMPLE (live background playback)
        module.on_button(button_ev(button::LEVELS, true, false));
        lighting::observe(0x2000, 1, unlit);
        lighting::observe(0x2000, 15, unlit);
        assert!(!module.is_16_levels_active());
        assert!(BACKGROUND_PLAYBACK_ACTIVE.load(Ordering::Acquire));

        // Verify: background playback is active and overrides are cleared
        for pad in 0..16 {
            assert_eq!(lighting::override_light(pad), None);
        }

        // 3. Enter MUTE mode
        module.on_button(button_ev(BUTTON_MUTE, true, false));
        assert_eq!(module.current_screen, Screen::Other);
        assert!(!module.enabled);
        assert_eq!(module.mode, EngineMode::Off);

        // Verify: all pad overrides are cleared and pads are NOT blacked out!
        for pad in 0..16 {
            assert_eq!(lighting::override_light(pad), None);
        }

        // 4. Return to SAMPLE screen
        module.on_button(button_ev(BUTTON_SAMPLE, true, false));
        assert_eq!(module.current_screen, Screen::Sample);
        for pad in 0..16 {
            assert_eq!(lighting::override_light(pad), None);
        }

        lighting::reset_lighting();
    }

    #[test]
    fn chop_mode_sync_keeps_16_levels_without_clearing() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();
        module.in_16_levels = true;
        CLEAR_FRAMES.store(0, Ordering::Release);
        module.sync_navigation(true, true);
        assert!(module.in_16_levels, "chop mode must keep 16 Levels active");
        assert_eq!(CLEAR_FRAMES.load(Ordering::Acquire), 0, "entering chop mode must not arm clearing");
    }

    #[test]
    fn shift_release_does_not_arm_clear_frames() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();
        CLEAR_FRAMES.store(0, Ordering::Release);
        module.on_button(button_ev(button::SHIFT, true, false));
        module.on_button(button_ev(button::SHIFT, false, false));
        assert_eq!(CLEAR_FRAMES.load(Ordering::Acquire), 0, "SHIFT release must let firmware restore its captions");
    }
    // ---- 0.0.9.5: engine library under SHIFT+DATA -------------------------

    fn browser_module() -> ArpeggiGator {
        let mut module = ArpeggiGator::default();
        module.on_start();
        // Enter 16 Levels through the real button path so native lighting state
        // matches `is_16_levels_active()` (on_pitch alone does not lit the pad).
        module.on_button(button_ev(button::LEVELS, true, false));
        module.enabled = true;
        module.mode = EngineMode::Arp;
        PREVIEW_STATE.store(PREVIEW_ENABLED, Ordering::Release);
        SHIFT_ACTIVE.store(false, Ordering::Release);
        module
    }

    #[test]
    fn shift_data_opens_browser_without_changing_engine() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        assert_eq!(
            module.on_button(button_ev(button::DATA, true, true)),
            ButtonFlow::Consume
        );
        assert!(module.browser.open);
        assert_eq!(module.mode, EngineMode::Arp);
        assert_eq!(module.browser.selected(), EngineMode::Arp);
    }

    #[test]
    fn browsing_is_audition_safe() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        module.on_button(button_ev(button::DATA, true, true));
        assert_eq!(
            module.on_encoder(EncoderEvent { surface: 0, delta: 1 }),
            EncoderFlow::Consume
        );
        assert_eq!(module.browser.selected(), EngineMode::Melody);
        // Audio engine and preview state must be untouched while browsing.
        assert_eq!(module.mode, EngineMode::Arp);
        assert_eq!(PREVIEW_STATE.load(Ordering::Acquire), PREVIEW_ENABLED);
    }

    #[test]
    fn data_confirm_applies_selected_engine() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        module.on_button(button_ev(button::DATA, true, true));
        for _ in 0..7 {
            module.on_encoder(EncoderEvent { surface: 0, delta: 1 });
        }
        assert_eq!(module.browser.selected(), EngineMode::Trex);
        module.on_button(button_ev(button::DATA, true, false));
        assert!(!module.browser.open);
        assert_eq!(module.mode, EngineMode::Trex);
        assert!(module.enabled);
        assert_eq!(
            PREVIEW_STATE.load(Ordering::Acquire) & MODE_MELODY,
            MODE_MELODY
        );
    }

    #[test]
    fn b3_cancels_browser_without_changing_engine() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        module.on_button(button_ev(button::DATA, true, true));
        module.on_encoder(EncoderEvent { surface: 0, delta: 2 });
        assert_eq!(
            module.on_button(button_ev(BUTTON_B3, true, false)),
            ButtonFlow::Consume
        );
        assert!(!module.browser.open);
        assert_eq!(module.mode, EngineMode::Arp);
    }

    #[test]
    fn plain_data_still_toggles_hold() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        // HOLD toggle requires an armed preview (see PREVIEW_STATE.try_update).
        PREVIEW_STATE.store(PREVIEW_ENABLED, Ordering::Release);
        assert_eq!(
            module.on_button(button_ev(button::DATA, true, false)),
            ButtonFlow::Consume
        );
        assert_ne!(PREVIEW_STATE.load(Ordering::Acquire) & HOLD_ENABLED, 0);
        assert!(!module.browser.open);
    }

    #[test]
    fn v8_reentry_syncs_ui_params_with_audio_defaults() {
        // X01: re-entering the same engine must not leave a stale B2/B3 label
        // in UI while native_audio::set_mode() resets its atomics to 0.
        let mut module = ArpeggiGator::default();
        module.v8_engine.set_kind(crate::v8::V8EngineKind::Rotator);
        module.v8_engine.set_rotor_orbit(crate::v8::RotorOrbit::Orbit);
        module.v8_engine.set_rotor_depth(crate::v8::RotorDepth::Deep);
        assert_eq!(module.v8_engine.b2_label(), "ORBIT");

        let _ = apply_engine_mode_to(&mut module, EngineMode::Rotator);
        assert_eq!(module.v8_engine.b2_label(), crate::v8::RotorOrbit::default().label());
        assert_eq!(module.v8_engine.b3_label(), crate::v8::RotorDepth::default().label());
    }

    #[test]
    fn shift_b1_b2_cannot_switch_engine_while_browser_is_open() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        module.on_button(button_ev(button::DATA, true, true));
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, true)),
            ButtonFlow::Consume
        );
        assert_eq!(
            module.on_button(button_ev(BUTTON_B2, true, true)),
            ButtonFlow::Consume
        );
        assert!(module.browser.open);
        assert_eq!(module.mode, EngineMode::Arp);
    }

    #[test]
    fn reset_engine_state_dismisses_browser() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        module.on_button(button_ev(button::DATA, true, true));
        assert!(module.browser.open);
        module.reset_engine_state();
        assert!(!module.browser.open);
    }

    #[test]
    fn browser_cursor_wraps_across_all_ten_engines() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = browser_module();
        module.on_button(button_ev(button::DATA, true, true));
        module.on_encoder(EncoderEvent { surface: 0, delta: -1 });
        assert_eq!(module.browser.selected(), EngineMode::Off);
        module.on_encoder(EncoderEvent { surface: 0, delta: -1 });
        assert_eq!(module.browser.selected(), EngineMode::Bombardino);
        module.on_encoder(EncoderEvent { surface: 0, delta: 1 });
        assert_eq!(module.browser.selected(), EngineMode::Off);
        assert_eq!(engine_browser::MODES.len(), engine_browser::TOTAL_MODES_LEN);
    }

    #[test]
    fn shift_press_and_release_track_shift_active_and_gate_b1_b2_b3() {
        let _guard = INPUT_TEST_LOCK.lock().unwrap();
        let mut module = ArpeggiGator::default();
        module.on_start();
        module.on_button(button_ev(button::LEVELS, true, false));
        assert!(module.is_16_levels_active());

        // SHIFT press enables SHIFT_ACTIVE and B2 is consumed cleanly.
        assert_eq!(
            module.on_button(button_ev(button::SHIFT, true, false)),
            ButtonFlow::Forward
        );
        assert!(SHIFT_ACTIVE.load(Ordering::Acquire));
        assert_eq!(
            module.on_button(button_ev(BUTTON_B2, true, true)),
            ButtonFlow::Consume
        );
        assert_eq!(
            module.on_button(button_ev(BUTTON_B2, false, true)),
            ButtonFlow::Consume
        );

        // SHIFT release clears SHIFT_ACTIVE and subsequent B1 is forwarded.
        assert_eq!(
            module.on_button(button_ev(button::SHIFT, false, true)),
            ButtonFlow::Forward
        );
        assert!(!SHIFT_ACTIVE.load(Ordering::Acquire));
        assert_eq!(
            module.on_button(button_ev(BUTTON_B1, true, false)),
            ButtonFlow::Forward
        );

        module.on_button(button_ev(button::LEVELS, true, false));
        module.reset_engine_state();
        lighting::reset_lighting();
    }
}

#[cfg(test)]
mod anim_accumulator_tests {
    use super::{HOLD_ENABLED, PAD_MASK, PREVIEW_ENABLED, advance_anim_ms};

    #[test]
    fn anim_phase_starts_at_zero_after_false_to_true_edge() {
        // With the old raw wall-clock value, a start at 123_456 ms would put
        // every scene at `123_456 % period`, not at phase 0.
        let (anim, last) = advance_anim_ms(0, None, 123_456, false);
        assert_eq!((anim, last), (0, None));

        let (anim, last) = advance_anim_ms(anim, last, 123_456, true);
        assert_eq!(anim, 0, "a new run must start at phase 0, not now % period");
        assert_eq!(last, Some(123_456));

        // A partial delta must NOT crank the phase, and must keep the remainder.
        let (anim, last) = advance_anim_ms(anim, last, 123_456 + 90, true);
        assert_eq!(anim, 0, "sub-step deltas must not move the animation");
        assert_eq!(last, Some(123_456));

        // Once total elapsed time reaches 150 ms, phase advances and keeps the 90 ms remainder.
        let (anim, last) = advance_anim_ms(anim, last, 123_456 + 240, true);
        assert_eq!(anim, 150);
        assert_eq!(last, Some(123_606));

        // Clock moving backwards must not wrap the accumulator.
        let (anim, last) = advance_anim_ms(anim, last, 100, true);
        assert_eq!(anim, 150);
        assert_eq!(last, Some(100));

        // Stop resets so the next start is phase 0 again, even if the clock
        // has travelled far while idle.
        let (anim, last) = advance_anim_ms(anim, last, 5_000_000, false);
        assert_eq!((anim, last), (0, None));
        let (anim, last) = advance_anim_ms(anim, last, 5_000_000, true);
        assert_eq!((anim, last), (0, Some(5_000_000)));
    }
    #[test]
    fn sub_step_frames_accumulate_without_freezing_and_extra_30ms_repaint_stays_unchanged() {
        let (anim, last) = advance_anim_ms(0, None, 1_000, true);
        assert_eq!(anim, 0);
        let (anim, last) = advance_anim_ms(anim, last, 1_150, true);
        assert_eq!(anim, 150);
        let (anim, last) = advance_anim_ms(anim, last, 1_310, true);
        assert_eq!(anim, 300);
        let (anim, last) = advance_anim_ms(anim, last, 1_450, true);
        assert_eq!(anim, 450, "140 ms frame after 160 ms must accumulate to 450");
        let (anim, last) = advance_anim_ms(anim, last, 1_480, true);
        assert_eq!(anim, 450, "extra 30 ms repaint must not advance the phase");
        assert_eq!(last, Some(1_450));
        let mut anim33 = 0;
        let mut last33 = None;
        for i in 0..=10_u64 {
            (anim33, last33) = advance_anim_ms(anim33, last33, 10_000 + i * 33, true);
        }
        assert_eq!(anim33, 300);
    }

    #[test]
    fn variant_s_hold_without_pads_and_rapid_shift_taps_keep_phase_at_zero() {
        let preview_hold_only = PREVIEW_ENABLED | HOLD_ENABLED;
        let running = (preview_hold_only & PAD_MASK) != 0;
        let mut anim = 0;
        let mut last = None;
        for step in 0..24_u64 {
            (anim, last) = advance_anim_ms(anim, last, 50_000 + step * 50, running);
            assert_eq!(anim, 0);
        }
        let preview_with_pad = PREVIEW_ENABLED | HOLD_ENABLED | 1;
        assert!((preview_with_pad & PAD_MASK) != 0);
    }
}
