//! Per-pad RGB overrides for the AC50 pad LEDs.
//!
//! The app sends every pad colour through one native sender. The SDK hooks its
//! entry and substitutes a colour for pads a mod owns; all other pads keep the
//! app's native colour. The sender is called again on every native lighting
//! refresh, so an override persists until it is cleared.
//!
//! Colours are `0xRRGGBB`; brightness is `0.0..=1.0`. The native protocol keeps
//! 7 bits per channel.

use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

/// No override is installed for this pad.
const NONE: u64 = u64::MAX;
/// The AC50 has sixteen pads.
pub const PADS: usize = 16;
/// Pads whose colour is replaced (`RGB | brightness_float << 32`).
static OVERRIDES: [AtomicU64; PADS] = [const { AtomicU64::new(NONE) }; PADS];
/// The last sender object seen by the native sender.
static SENDER: AtomicUsize = AtomicUsize::new(0);
/// The app's last native light for each pad, before any override.
static NATIVE: [AtomicU64; PADS] = [const { AtomicU64::new(0) }; PADS];
/// The last light the mod injected into the app's callback for each pad.
///
/// Kept after the override is cleared so a late readback of our own light is
/// never mistaken for a genuine native colour.
static INJECTED: [AtomicU64; PADS] = [const { AtomicU64::new(NONE) }; PADS];
/// The current native callback echoes our injected colour. The hook must write
/// the clean native light back into the app's live `PadLight` once, otherwise
/// the app keeps replaying the stale colour from its own pad buffer.
static STALE: [AtomicBool; PADS] = [const { AtomicBool::new(false) }; PADS];

/// Replace one pad's colour at full brightness.
///
/// Returns `false` for an invalid pad or a colour outside `0xRRGGBB`.
#[must_use]
pub fn set_pad_rgb(pad: u8, rgb: u32) -> bool {
    set_pad_light(pad, rgb, 1.0)
}

/// Replace one pad's colour and brightness.
///
/// `brightness` is clamped to `0.0..=1.0`; zero turns the pad off. Returns
/// `false` for an invalid pad or a colour outside `0xRRGGBB`.
#[must_use]
pub fn set_pad_light(pad: u8, rgb: u32, brightness: f32) -> bool {
    let index = usize::from(pad);
    if index >= PADS || rgb > 0x00ff_ffff || !brightness.is_finite() {
        return false;
    }
    let lit = (u64::from(brightness.clamp(0.0, 1.0).to_bits()) << 32) | u64::from(rgb);
    OVERRIDES[index].store(lit, Ordering::Release);
    INJECTED[index].store(lit, Ordering::Release);
    STALE[index].store(false, Ordering::Release);
    true
}

/// Stop replacing one pad's colour.
pub fn clear_pad_rgb(pad: u8) {
    let index = usize::from(pad);
    if index < PADS {
        OVERRIDES[index].store(NONE, Ordering::Release);
    }
}

/// Clear every pad override.
pub fn clear_pad_rgbs() {
    for slot in &OVERRIDES {
        slot.store(NONE, Ordering::Release);
    }
}

/// Send one pad's light immediately and keep the override for later refreshes.
///
/// Returns `false` for an invalid pad/colour or before the app has produced a
/// sender; the stored override still applies on the next native callback.
#[must_use]
pub fn send_pad_light(pad: u8, rgb: u32, brightness: f32) -> bool {
    if !set_pad_light(pad, rgb, brightness) {
        return false;
    }
    let Some(light) = override_light(pad) else {
        return false;
    };
    send(pad, light)
}

/// The light to send when releasing a pad: the cached app-native light, or an
/// explicit off if the cache still holds a readback of our own injected colour.
fn restore_light(index: usize) -> u64 {
    let native = NATIVE[index].load(Ordering::Acquire);
    let injected = INJECTED[index].load(Ordering::Acquire);
    if injected != NONE && native == injected {
        // The app echoed the light we injected (16 Levels green). Sending it
        // back would leave the pad green on Sample, so force brightness 0.
        (u64::from(0.0_f32.to_bits()) << 32) | (native & 0x00ff_ffff)
    } else {
        native
    }
}

/// Clear one pad's override and immediately restore the app's native light.
pub fn restore_pad_rgb(pad: u8) {
    clear_pad_rgb(pad);
    let index = usize::from(pad);
    if index < PADS {
        let _ = send(pad, restore_light(index));
    }
}

/// Clear every pad override and restore all native lights.
pub fn restore_pad_rgbs() {
    clear_pad_rgbs();
    for pad in 0..PADS {
        let Ok(pad) = u8::try_from(pad) else {
            continue;
        };
        let _ = send(pad, restore_light(pad as usize));
    }
}

/// Reset all overrides, native lights and sender (primarily for testing).
pub fn reset_lighting() {
    clear_pad_rgbs();
    SENDER.store(0, Ordering::Release);
    for slot in &NATIVE {
        slot.store(0, Ordering::Release);
    }
    for slot in &INJECTED {
        slot.store(NONE, Ordering::Release);
    }
    for slot in &STALE {
        slot.store(false, Ordering::Release);
    }
}

/// Call the original per-pad callback with one `PadLight`.
fn send(pad: u8, light: u64) -> bool {
    let sender = SENDER.load(Ordering::Acquire);
    if sender == 0 {
        return false;
    }
    crate::sites::send_light(sender, light, pad)
}

/// The native sender object, or zero before the app has sent a colour.
#[must_use]
pub fn sender() -> usize {
    SENDER.load(Ordering::Acquire)
}

/// Whether any native lighting callback has been received from the host app.
#[must_use]
pub fn has_native_lighting() -> bool {
    SENDER.load(Ordering::Acquire) != 0
}

/// Returns the app's native light for a pad (`RGB | brightness << 32`), before any override.
#[must_use]
pub fn native_pad_light(pad: u8) -> Option<u64> {
    let index = usize::from(pad);
    if index < PADS {
        Some(NATIVE[index].load(Ordering::Acquire))
    } else {
        None
    }
}

/// Whether the native pad lighting indicates that 16 Levels is currently active.
///
/// In 16 Levels mode (Tune or Velocity), the MPC Sample firmware lights pads 1..15 at full
/// brightness (1.0f) with a non-zero scale gradient. Outside 16 Levels (normal Sample screen,
/// dialogs, chop mode, etc.), pads 1..15 have brightness 0.0f.
#[must_use]
pub fn is_16_levels_lit() -> bool {
    let p1 = NATIVE[1].load(Ordering::Acquire);
    let p15 = NATIVE[15].load(Ordering::Acquire);
    let b1 = (p1 >> 32) as u32;
    let b15 = (p15 >> 32) as u32;
    let full = 1.0_f32.to_bits();
    b1 == full && b15 == full && (p1 as u32) != 0 && (p15 as u32) != 0
}

/// Record the sender and the native light observed by the native hook.
///
/// A light equal to one the mod injected is a readback of our own override, not
/// a genuine app colour. It is not written to `NATIVE`; instead the callback is
/// flagged so `override_light()` can scrub the app's pad buffer on the next
/// hook call, after `restore_*()` has removed the override.
pub fn observe(sender: usize, pad: u8, native: u64) {
    SENDER.store(sender, Ordering::Release);
    let index = usize::from(pad);
    if index < PADS {
        let injected = INJECTED[index].load(Ordering::Acquire);
        if injected != NONE && native == injected {
            // The app is replaying the light we injected, not a genuine native
            // colour. Keep NATIVE clean and arm a one-shot scrub so the hook
            // writes the real native light into the app's live pad buffer.
            STALE[index].store(true, Ordering::Release);
        } else {
            STALE[index].store(false, Ordering::Release);
            NATIVE[index].store(native, Ordering::Release);
        }
    }
}

/// The `PadLight` a pad should use, or `None` to keep the native one.
///
/// Called by the SDK's native lighting hook. After an override is restored, a
/// one-shot scrub returns the clean native light so the hook overwrites the
/// stale injected colour still held in the app's live `PadLight`.
#[must_use]
pub fn override_light(pad: u8) -> Option<u64> {
    let index = usize::from(pad);
    if index >= PADS {
        return None;
    }
    let value = OVERRIDES[index].load(Ordering::Acquire);
    if value != NONE {
        return Some(value);
    }
    // No override remains, but the app's live pad buffer may still hold our
    // injected colour. The hook writes this value back once so the app stops
    // replaying green on the Sample screen.
    if STALE[index].swap(false, Ordering::AcqRel) {
        return Some(NATIVE[index].load(Ordering::Acquire));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{PADS, clear_pad_rgb, clear_pad_rgbs, override_light, set_pad_light, set_pad_rgb};

    #[test]
    fn an_override_replaces_the_native_light_until_cleared() {
        clear_pad_rgbs();
        assert!(set_pad_light(3, 0x12_34_56, 0.25));
        let lit = override_light(3).expect("override");
        assert_eq!(lit as u32, 0x12_34_56);
        assert_eq!((lit >> 32) as u32, 0.25_f32.to_bits());
        assert_eq!(override_light(2), None);
        clear_pad_rgb(3);
        assert_eq!(override_light(3), None);
        clear_pad_rgbs();
    }

    #[test]
    fn native_lights_are_remembered_before_an_override() {
        clear_pad_rgbs();
        super::observe(0x2000, 4, 0x0011_2233);
        assert_eq!(super::sender(), 0x2000);
        assert_eq!(
            super::NATIVE[4].load(core::sync::atomic::Ordering::Acquire),
            0x0011_2233
        );
        clear_pad_rgbs();
    }

    #[test]
    fn rgb_is_full_brightness_and_zero_is_valid() {
        assert!(set_pad_rgb(1, 0x00_ff_00));
        let lit = override_light(1).expect("override");
        assert_eq!((lit >> 32) as u32, 1.0_f32.to_bits());
        assert!(set_pad_light(0, 0x00_00_ff, 0.0));
        let lit = override_light(0).expect("override");
        assert_eq!((lit >> 32) as u32, 0.0_f32.to_bits());
        clear_pad_rgbs();
    }

    #[test]
    fn invalid_pads_colours_and_brightness_are_refused() {
        assert!(!set_pad_rgb(PADS as u8, 0));
        assert!(!set_pad_rgb(0, 0x01_00_00_00));
        assert!(!set_pad_light(0, 0, f32::NAN));
        assert_eq!(override_light(PADS as u8), None);
    }

    #[test]
    fn injected_green_is_not_restored_as_native() {
        use super::{native_pad_light, observe, override_light, restore_pad_rgbs, set_pad_rgb};

        let pad = 7u8;
        let green = (u64::from(1.0_f32.to_bits()) << 32) | 0x00_ff_00;
        let sample_native = (u64::from(0.0_f32.to_bits()) << 32) | 0x00_11_22;

        // Genuine app light before the mod takes over this pad.
        observe(0x3000, pad, sample_native);
        assert_eq!(native_pad_light(pad), Some(sample_native));

        // Mod installs green and injects it through the app's callback.
        assert!(set_pad_rgb(pad, 0x00_ff_00));
        assert_eq!(override_light(pad), Some(green));

        // The app echoes our green back through the hook. It must not replace
        // the recorded native light.
        observe(0x3000, pad, green);
        assert_eq!(native_pad_light(pad), Some(sample_native));
        assert_ne!(native_pad_light(pad), Some(green));

        // Exiting 16 Levels: restoration is not green.
        restore_pad_rgbs();
        assert_ne!(native_pad_light(pad), Some(green));

        // The app still replays green from its own pad buffer. The hook must
        // write the clean native light back once, then be done.
        observe(0x3000, pad, green);
        let scrubbed = override_light(pad).expect("one-shot scrub");
        assert_ne!(scrubbed, green);
        assert_eq!(scrubbed & 0x00ff_ffff, sample_native & 0x00ff_ffff);
        assert_eq!(override_light(pad), None);
    }

    #[test]
    fn green_override_is_not_replayed_after_restore() {
        use super::{observe, override_light, restore_light, restore_pad_rgbs, set_pad_rgb};

        let pad = 10u8;
        // 0x00ff00 at full brightness is the panel's [0, 127, 0] green.
        let green = (u64::from(1.0_f32.to_bits()) << 32) | 0x00_ff_00;
        let sample_native = u64::from(0.0_f32.to_bits()) << 32 | 0x00_ff_ff;

        observe(0x6000, pad, sample_native);
        assert!(set_pad_rgb(pad, 0x00_ff_00));
        assert_eq!(override_light(pad), Some(green));

        // The hook wrote green into the app's live PadLight; the app replays it.
        observe(0x6000, pad, green);
        assert_eq!(override_light(pad), Some(green));

        // Exit 16 Levels: the direct restore must not send green either.
        restore_pad_rgbs();
        assert_ne!(restore_light(usize::from(pad)), green);

        // Next native callback still carries green from the app's buffer. The
        // one-shot scrub makes the hook write a non-green colour instead, so
        // the pad is no longer [0, 127, 0] on Sample.
        observe(0x6000, pad, green);
        let written = override_light(pad).expect("one-shot scrub");
        assert_ne!(written & 0x00ff_ffff, green & 0x00ff_ffff);
        assert_eq!(override_light(pad), None);
    }

    #[test]
    fn stale_green_cache_restores_as_off() {
        use super::{observe, restore_light, set_pad_rgb};

        let pad = 8u8;
        let green = (u64::from(1.0_f32.to_bits()) << 32) | 0x00_ff_00;

        // Race: the readback landed before the override was recorded, so the
        // native cache still holds our green. Restoration must force it off.
        observe(0x3000, pad, green);
        assert!(set_pad_rgb(pad, 0x00_ff_00));

        let restored = restore_light(usize::from(pad));
        assert_ne!(restored, green);
        assert_eq!((restored >> 32) as u32, 0.0_f32.to_bits());
    }

    #[test]
    fn sixteen_levels_detection_tracks_chromatic_pad_lighting() {
        use super::{has_native_lighting, is_16_levels_lit, native_pad_light, observe};

        clear_pad_rgbs();
        // Outside 16 Levels: pads 1..15 are unlit (brightness 0).
        let unlit = u64::from(0.0_f32.to_bits()) << 32 | 0x00ff_ffff;
        observe(0x1000, 1, unlit);
        observe(0x1000, 15, unlit);
        assert!(has_native_lighting());
        assert_eq!(native_pad_light(1), Some(unlit));
        assert!(!is_16_levels_lit());

        // In 16 Levels (Tune mode): pad 1 has chromatic purple, pad 15 has full gradient.
        let p1_lit = u64::from(1.0_f32.to_bits()) << 32 | 0x000a_000f;
        let p15_lit = u64::from(1.0_f32.to_bits()) << 32 | 0x0096_00ef;
        observe(0x1000, 1, p1_lit);
        observe(0x1000, 15, p15_lit);
        assert!(is_16_levels_lit());

        // Exiting 16 Levels resets pads 1..15 to 0 brightness.
        observe(0x1000, 1, unlit);
        observe(0x1000, 15, unlit);
        assert!(!is_16_levels_lit());
        clear_pad_rgbs();
    }
}
