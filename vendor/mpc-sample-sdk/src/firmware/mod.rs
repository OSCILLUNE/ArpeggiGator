//! Runtime image selection and per-firmware offset/layout tables.
//!
//! Dual-firmware hook offset tables for MPC Sample 1.3.0.12 and 1.4.0.8.
//! `05-SDK-ZEWNETRZNE/v1_4.rs` (ioma8/mpc-sample-sdk 4d486a4).
//! Layout deltas come from `05-SDK-ZEWNETRZNE/VALIDATION-1.4.0.8.md` and
//! `06-DOWODY-LEONIDAS/NATIVE-AUDIO-TRANSPORT-1.4-PROVEN.md`.

use core::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy)]
struct Entry {
    offset: usize,
    word: Option<u32>,
}

const PACIASP: u32 = 0xd503_233f;
const BTI_C: u32 = 0xd503_245f;

const fn hook(offset: usize, word: u32) -> Entry {
    Entry {
        offset,
        word: Some(word),
    }
}
const fn call(offset: usize, word: u32) -> Entry {
    Entry {
        offset,
        word: Some(word),
    }
}
const fn probe(offset: usize, word: u32) -> Entry {
    Entry {
        offset,
        word: Some(word),
    }
}
const fn data(offset: usize) -> Entry {
    Entry { offset, word: None }
}

mod v1_4;

/// Supported MPC Sample firmware builds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FirmwareBackend {
    /// MPC Sample 1.3.0.12 (`40e46ca7991`).
    Fw13,
    /// MPC Sample 1.4.0.8 (`d87ac8c12e9`).
    Fw14,
}

static ACTIVE_BACKEND: AtomicU8 = AtomicU8::new(0);

/// Record the authenticated firmware backend for this process.
pub(crate) fn set_active_backend(backend: Option<FirmwareBackend>) {
    let encoded = match backend {
        None => 0,
        Some(FirmwareBackend::Fw13) => 1,
        Some(FirmwareBackend::Fw14) => 2,
    };
    ACTIVE_BACKEND.store(encoded, Ordering::Release);
}

/// Return the authenticated firmware backend, or `None` before installation or
/// after an unsupported image was rejected.
#[must_use]
pub fn active_backend() -> Option<FirmwareBackend> {
    match ACTIVE_BACKEND.load(Ordering::Acquire) {
        1 => Some(FirmwareBackend::Fw13),
        2 => Some(FirmwareBackend::Fw14),
        _ => None,
    }
}

/// Complete SDK address and object-layout table for one firmware profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Offsets {
    pub hooks: [usize; 18],
    pub sample_page_vtable: usize,
    pub sample_page_paint_slot27: usize,
    pub set_colour: usize,
    pub fill_rect: usize,
    pub string_from_c: usize,
    pub font: usize,
    pub set_font: usize,
    pub draw_text: usize,
    pub font_drop: usize,
    pub string_drop: usize,
    pub chop_predicate: usize,
    pub chop_view: Option<usize>,
    pub chop_controller: Option<(usize, usize)>,
    pub free_pad: usize,
    pub free_pad_returns_struct: bool,
    pub pad_busy: usize,
    pub pad_states: usize,
    pub surface_pads: usize,
    pub surface_pads_end: usize,
    pub state_layers: usize,
    pub state_program: usize,
    pub page_binding: usize,
    pub screen_selection: usize,
    pub screen_binding: usize,
    pub slice_reset: usize,
    pub slice_insert: usize,
    pub slice_set_end: usize,
    pub select_slice: usize,
    pub set_chop_mode: usize,
    pub extract_handler: usize,
    pub build_sample: usize,
    pub release_shared: usize,
    pub reverb_factory: usize,
    pub vinyl_factory: usize,
    pub decimator_factory: usize,
}

pub(crate) const FW13_OFFSETS: Offsets = Offsets {
    hooks: [
        0x0154_5a50,
        0x0214_72f0,
        0x0140_dbc0,
        0x01e2_7360,
        0x023a_ff60,
        0x01e2_70d0,
        0x0159_f230,
        0x027e_4400,
        0x0159_f2f0,
        0x0114_9880,
        0x00f5_35c0,
        0x0143_ed40,
        0x0143_f0b0,
        0x01d8_aff0,
        0x0211_b090,
        0x0196_8020,
        0x01df_3330,
        0x0159_f910,
    ],
    sample_page_vtable: 0x06e2_12a0,
    sample_page_paint_slot27: 0x010e_2e10,
    set_colour: 0x0102_d5e0,
    fill_rect: 0x0102_e000,
    string_from_c: 0x00f5_35c0,
    font: 0x0108_2810,
    set_font: 0x0102_dca0,
    draw_text: 0x0108_17b0,
    font_drop: 0x0107_0d60,
    string_drop: 0x00f0_a290,
    chop_predicate: 0x0112_fd50,
    chop_view: Some(0x1ee0),
    chop_controller: None,
    free_pad: 0x0286_dd00,
    free_pad_returns_struct: false,
    pad_busy: 0x0280_47b0,
    pad_states: 0x2808,
    surface_pads: 0x2808,
    surface_pads_end: 0x2810,
    state_layers: 0x22e8,
    state_program: 0x2310,
    page_binding: 0x178,
    screen_selection: 0x180,
    screen_binding: 0x168,
    slice_reset: 0x0295_0aa0,
    slice_insert: 0x0295_0d20,
    slice_set_end: 0x0295_0bb0,
    select_slice: 0x0166_80a0,
    set_chop_mode: 0x015d_2840,
    extract_handler: 0x0165_80d0,
    build_sample: 0x01df_4ac0,
    release_shared: 0x0123_bca0,
    reverb_factory: 0x03c4_45b0,
    vinyl_factory: 0x03c4_3cf0,
    decimator_factory: 0x03c4_57a0,
};

pub(crate) const FW14_OFFSETS: Offsets = Offsets {
    hooks: [
        v1_4::HOOKS[0].offset,
        v1_4::HOOKS[1].offset,
        v1_4::HOOKS[2].offset,
        v1_4::HOOKS[3].offset,
        v1_4::HOOKS[4].offset,
        v1_4::HOOKS[5].offset,
        v1_4::HOOKS[6].offset,
        v1_4::HOOKS[7].offset,
        v1_4::HOOKS[8].offset,
        v1_4::HOOKS[9].offset,
        v1_4::HOOKS[10].offset,
        v1_4::HOOKS[11].offset,
        v1_4::HOOKS[12].offset,
        v1_4::HOOKS[13].offset,
        v1_4::HOOKS[14].offset,
        v1_4::HOOKS[15].offset,
        v1_4::HOOKS[16].offset,
        v1_4::HOOKS[17].offset,
    ],
    sample_page_vtable: v1_4::SAMPLE_PAGE_VTABLE.offset,
    sample_page_paint_slot27: v1_4::PAINT.offset,
    set_colour: v1_4::SET_COLOUR.offset,
    fill_rect: v1_4::FILL_RECT.offset,
    string_from_c: v1_4::STRING_FROM_C.offset,
    font: v1_4::FONT.offset,
    set_font: v1_4::SET_FONT.offset,
    draw_text: v1_4::DRAW_TEXT.offset,
    font_drop: v1_4::FONT_DROP.offset,
    string_drop: v1_4::STRING_DROP.offset,
    chop_predicate: v1_4::CHOP_PREDICATE.offset,
    chop_view: None,
    chop_controller: Some((0x158, 0x53)),
    free_pad: v1_4::EXTRACT_FREE_PAD.offset,
    free_pad_returns_struct: true,
    pad_busy: v1_4::PAD_BUSY.offset,
    pad_states: 0x28b0,
    surface_pads: 0x28b0,
    surface_pads_end: 0x28b8,
    state_layers: 0x23a8,
    state_program: 0x23d0,
    page_binding: 0x1b8,
    screen_selection: 0x1c0,
    screen_binding: 0x1a8,
    slice_reset: v1_4::SLICE_RESET.offset,
    slice_insert: v1_4::SLICE_INSERT.offset,
    slice_set_end: v1_4::SLICE_SET_END.offset,
    select_slice: v1_4::SELECT_SLICE.offset,
    set_chop_mode: v1_4::SET_CHOP_MODE.offset,
    extract_handler: v1_4::EXTRACT_HANDLER.offset,
    build_sample: v1_4::BUILD_SAMPLE.offset,
    release_shared: v1_4::RELEASE_SHARED.offset,
    reverb_factory: v1_4::REVERB_FACTORY.offset,
    vinyl_factory: v1_4::VINYL_FACTORY.offset,
    decimator_factory: v1_4::DECIMATOR_FACTORY.offset,
};

/// Return the offset table for `backend`.
#[must_use]
pub(crate) const fn offsets_for(backend: FirmwareBackend) -> &'static Offsets {
    match backend {
        FirmwareBackend::Fw13 => &FW13_OFFSETS,
        FirmwareBackend::Fw14 => &FW14_OFFSETS,
    }
}

/// Return the active profile's offsets, or `None` if no firmware is active.
#[must_use]
pub(crate) fn active_offsets() -> Option<&'static Offsets> {
    active_backend().map(offsets_for)
}

fn matches_words(
    base: usize,
    entries: impl Iterator<Item = (usize, u32)>,
    read: &impl Fn(usize) -> Option<u32>,
) -> bool {
    entries
        .into_iter()
        .all(|(offset, word)| base.checked_add(offset).and_then(read) == Some(word))
}

fn fw14_words() -> impl Iterator<Item = (usize, u32)> {
    v1_4::HOOKS
        .into_iter()
        .chain(v1_4::CALLS)
        .chain(v1_4::GUARDS)
        .chain(v1_4::ANCHORS)
        .filter_map(|entry| entry.word.map(|word| (entry.offset, word)))
}

/// A profile is selected only when exactly one complete fingerprint matches.
pub(crate) fn select_backend(
    base: usize,
    read: impl Fn(usize) -> Option<u32>,
) -> Option<FirmwareBackend> {
    if base == 0 {
        return None;
    }
    let fw13 = matches_words(base, crate::loader::FIRMWARE_SITES.into_iter(), &read);
    let fw14 = matches_words(base, fw14_words(), &read);
    match (fw13, fw14) {
        (true, false) => Some(FirmwareBackend::Fw13),
        (false, true) => Some(FirmwareBackend::Fw14),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const BASE: usize = 0x1000;

    fn image(words: impl Iterator<Item = (usize, u32)>) -> HashMap<usize, u32> {
        words.map(|(offset, word)| (BASE + offset, word)).collect()
    }

    #[test]
    fn selects_only_the_matching_complete_profile() {
        let fw13 = image(crate::loader::FIRMWARE_SITES.into_iter());
        let fw14 = image(fw14_words());
        assert_eq!(fw14.len(), 65);
        assert_eq!(
            select_backend(BASE, |address| fw13.get(&address).copied()),
            Some(FirmwareBackend::Fw13)
        );
        assert_eq!(
            select_backend(BASE, |address| fw14.get(&address).copied()),
            Some(FirmwareBackend::Fw14)
        );
        assert_eq!(select_backend(BASE, |_| None), None);
    }

    #[test]
    fn missing_or_changed_word_is_rejected() {
        for entries in [
            crate::loader::FIRMWARE_SITES.to_vec(),
            fw14_words().collect(),
        ] {
            let original = image(entries.iter().copied());
            for (offset, word) in &entries {
                let address = BASE + offset;
                let mut missing = original.clone();
                missing.remove(&address);
                assert_eq!(select_backend(BASE, |p| missing.get(&p).copied()), None);
                let mut changed = original.clone();
                changed.insert(address, word ^ 1);
                assert_eq!(select_backend(BASE, |p| changed.get(&p).copied()), None);
            }
        }
    }

    #[test]
    fn ambiguous_and_invalid_images_are_rejected() {
        let mut both = image(crate::loader::FIRMWARE_SITES.into_iter());
        both.extend(image(fw14_words()));
        assert_eq!(select_backend(BASE, |p| both.get(&p).copied()), None);
        assert_eq!(select_backend(0, |_| Some(PACIASP)), None);
        assert_eq!(select_backend(usize::MAX, |_| Some(PACIASP)), None);
    }

    #[test]
    fn fw14_hooks_align_with_the_eighteen_sdk_sites() {
        assert_eq!(FW14_OFFSETS.hooks[0], v1_4::SIXTEEN_CTOR.offset);
        assert_eq!(FW14_OFFSETS.hooks[3], v1_4::NOTE_ON.offset);
        assert_eq!(FW14_OFFSETS.hooks[7], v1_4::PITCH.offset);
        assert_eq!(FW14_OFFSETS.hooks[8], v1_4::BUTTONS.offset);
        assert_eq!(FW14_OFFSETS.hooks[14], v1_4::NOTE.offset);
        assert_eq!(FW14_OFFSETS.hooks[17], v1_4::LIGHTING.offset);
        assert_ne!(FW13_OFFSETS.hooks, FW14_OFFSETS.hooks);
    }
}
