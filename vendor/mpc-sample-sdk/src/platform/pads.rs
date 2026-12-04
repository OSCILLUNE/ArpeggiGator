//! Pad occupancy as the app's own pad finder sees it.
//!
//! Extract needs a free pad, and the mod has to know how many there are before
//! and after it runs an extraction: the difference is the only reliable signal
//! that the app actually assigned the sample.

use crate::firmware;
use crate::image;

/// The app never has more pads than this.
const MAX_PADS: usize = 128;
const LAYER_SAMPLE: usize = 0x4a8;
/// `InstrumentLayer::active`, confirmed in the firmware's native serializer.
const LAYER_ACTIVE: usize = 0xb18;

/// The app's count of free pads.
///
/// # Safety
///
/// `program` must be the live program object on its owning UI thread.
#[must_use]
pub unsafe fn free_count(program: usize) -> i32 {
    let Some(offsets) = firmware::active_offsets() else {
        return -1;
    };
    if offsets.free_pad_returns_struct {
        // SAFETY: `base + offsets.free_pad` returns `{u32 index; u8 found}` in x0 on 1.4.0.8.
        let function: unsafe extern "C" fn(usize) -> u64 =
            unsafe { core::mem::transmute(image::base() + offsets.free_pad) };
        // SAFETY: caller guarantees the live program on its owning UI thread.
        let packed = unsafe { function(program) };
        let found = ((packed >> 32) & 0xff) != 0;
        if found {
            i32::try_from(packed as u32).unwrap_or(-1)
        } else {
            -1
        }
    } else {
        // SAFETY: `base + offsets.free_pad` is the entry the app itself calls with its
        // program object, and the caller guarantees the object.
        unsafe { image::int_of_pointer(image::base() + offsets.free_pad, program) }
    }
}

/// Whether a known program has at least `required` free pads.
///
/// An unknown program (`None` or zero) cannot be proven to have room, so the
/// answer is `false`; the caller reports the same "need N empty pads" message.
///
/// # Safety
///
/// A supplied program must be the live program object on its owning UI thread.
#[must_use]
pub unsafe fn has_room(program: Option<usize>, required: usize) -> bool {
    program
        .filter(|program| *program != 0)
        // SAFETY: the caller guarantees the live program object.
        .is_some_and(|program| unsafe { free_estimate(program) } >= required)
}

/// How many pads the app's pad states say are free.
///
/// The same two checks the native finder uses: a null pad state, or a pad state
/// the app reports as not busy.
///
/// # Safety
///
/// `program` must be the live program object on its owning UI thread.
#[must_use]
pub unsafe fn free_estimate(program: usize) -> usize {
    let Some(offsets) = firmware::active_offsets() else {
        return 0;
    };
    let Some(first) = image::read_pointer(program + offsets.pad_states) else {
        return 0;
    };
    let Some(last) = image::read_pointer(program + offsets.pad_states + 8) else {
        return 0;
    };
    if first == 0 || last < first {
        return 0;
    }
    let count = ((last - first) / 8).min(MAX_PADS);
    let mut free = 0;
    for index in 0..count {
        let Some(state) = image::read_pointer(first + index * 8) else {
            break;
        };
        if state == 0 {
            free += 1;
            continue;
        }
        // SAFETY: the caller supplied the live program, and `state` is read out
        // of its own pad table; `base + offsets.pad_busy` is the app's own predicate.
        let busy = unsafe { image::int_of_pointer(image::base() + offsets.pad_busy, state) };
        if busy == 0 {
            free += 1;
        }
    }
    free
}

/// The layer object at a pad, read through the surface's own tables.
fn layer_for_pad(surface: usize, pad: i32) -> Option<usize> {
    if surface == 0 {
        return None;
    }
    let offsets = firmware::active_offsets()?;
    let array = image::read_pointer(surface.checked_add(offsets.surface_pads)?)?;
    let end = image::read_pointer(surface.checked_add(offsets.surface_pads_end)?)?;
    if array == 0 || end < array {
        return None;
    }
    let index = usize::try_from(pad).ok()?;
    if index >= MAX_PADS || (end - array) / 8 <= index {
        return None;
    }
    let state = image::read_pointer(array.checked_add(index.checked_mul(8)?)?)?;
    if state == 0 {
        return None;
    }
    image::read_pointer(state.checked_add(offsets.state_layers)?)
}

/// The pad whose state is `state`, read through the surface's own tables.
///
/// The page's selected instrument state is the same object as one entry in the
/// surface's pad table, so this resolves the selected pad without relying on a
/// recent pad press.
#[must_use]
pub fn pad_for_state(surface: usize, state: usize) -> Option<i32> {
    if surface == 0 || state == 0 {
        return None;
    }
    let offsets = firmware::active_offsets()?;
    let array = image::read_pointer(surface.checked_add(offsets.surface_pads)?)?;
    let end = image::read_pointer(surface.checked_add(offsets.surface_pads_end)?)?;
    if array == 0 || end < array {
        return None;
    }
    let count = ((end - array) / 8).min(MAX_PADS);
    for index in 0..count {
        if image::read_pointer(array.checked_add(index.checked_mul(8)?)?) == Some(state) {
            return i32::try_from(index).ok();
        }
    }
    None
}

/// The first pad whose sample is `sample`.
///
/// This is the fallback when the selected state is not in the surface table
/// (for example a temporary page state); the sample identity is unique enough
/// for the trim target.
#[must_use]
pub fn pad_for_sample(surface: usize, sample: usize) -> Option<i32> {
    if surface == 0 || sample == 0 {
        return None;
    }
    let offsets = firmware::active_offsets()?;
    let array = image::read_pointer(surface.checked_add(offsets.surface_pads)?)?;
    let end = image::read_pointer(surface.checked_add(offsets.surface_pads_end)?)?;
    if array == 0 || end < array {
        return None;
    }
    let count = ((end - array) / 8).min(MAX_PADS);
    for index in 0..count {
        let pad = i32::try_from(index).ok()?;
        if sample_for_pad(surface, pad) == Some(sample) {
            return Some(pad);
        }
    }
    None
}

/// The sample a pad holds, read through the surface's own tables.
#[must_use]
pub fn sample_for_pad(surface: usize, pad: i32) -> Option<usize> {
    let layer = layer_for_pad(surface, pad)?;
    image::read_pointer(layer.checked_add(LAYER_SAMPLE)?).filter(|sample| *sample != 0)
}

/// Enable or disable a populated pad's sample layer.
///
/// Returns `false` if the pad table, layer, or memory write is unavailable. The
/// update is visible to pad playback immediately and is saved with the project.
///
/// # Safety
///
/// `surface` must be the live control surface on its owning UI thread, and the
/// caller must have exclusive access to the layer while it is written.
#[must_use]
pub unsafe fn set_layer_active(surface: usize, pad: i32, active: bool) -> bool {
    let Some(layer) = layer_for_pad(surface, pad) else {
        return false;
    };
    let Some(sample_address) = layer.checked_add(LAYER_SAMPLE) else {
        return false;
    };
    if image::read_pointer(sample_address).is_none_or(|sample| sample == 0) {
        return false;
    }
    let Some(address) = layer.checked_add(LAYER_ACTIVE) else {
        return false;
    };
    let expected = [u8::from(active)];
    // SAFETY: the caller guarantees the live layer and exclusive access.
    if !unsafe { image::write(address, &expected) } {
        return false;
    }
    let mut actual = [0];
    image::read(address, &mut actual) && actual == expected
}

#[cfg(test)]
mod tests {
    use super::{MAX_PADS, has_room};
    use crate::firmware::FW13_OFFSETS;

    #[test]
    fn an_unknown_program_has_no_proven_room() {
        // SAFETY: no program is handed to native code in either case.
        unsafe {
            assert!(!has_room(None, 1));
            assert!(!has_room(Some(0), 1));
        }
    }

    #[test]
    fn the_offsets_are_the_documented_ones() {
        assert_eq!(FW13_OFFSETS.free_pad, 0x286_dd00);
        assert_eq!(FW13_OFFSETS.pad_busy, 0x280_47b0);
        assert_eq!(FW13_OFFSETS.pad_states, 0x2808);
        assert_eq!(MAX_PADS, 128);
    }
}
