//! Experimental, read-only firmware transport snapshot for the emulator.
//!
//! Offsets for 1.3.0.12 and 1.4.0.8 were verified against the extracted ELF
//! binaries (see `06-DOWODY-LEONIDAS/NATIVE-AUDIO-TRANSPORT-1.4-PROVEN.md`);
//! they are not a published MPC API.

use mpc_sample_sdk::{FirmwareBackend, active_firmware, image};

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TransportProfile {
    pub engine_vtable: usize,
    pub engine_extra: usize,
    pub engine_extra_offset: usize,
    pub engine_transport: usize,
    pub timeline_slots: [usize; 3],
    pub transport_pulse: usize,
    pub transport_playing: usize,
    pub transport_sequence: usize,
    pub sequence_loop_start: usize,
    pub sequence_loop_end: usize,
    pub sequence_looping: usize,
}

pub(crate) const FW13_TRANSPORT: TransportProfile = TransportProfile {
    engine_vtable: 0x6e7_f2d0,
    engine_extra: 0x418,
    engine_extra_offset: 0x668,
    engine_transport: 0x790,
    timeline_slots: [0x144_5640, 0x214_5b10, 0x214_5b20],
    transport_pulse: 0x130,
    transport_playing: 0x1f0,
    transport_sequence: 0x258,
    sequence_loop_start: 0x58,
    sequence_loop_end: 0xb0,
    sequence_looping: 0x108,
};

pub(crate) const FW14_TRANSPORT: TransportProfile = TransportProfile {
    engine_vtable: 0x773_ad10,
    engine_extra: 0x420,
    engine_extra_offset: 0x678,
    engine_transport: 0x7b8,
    timeline_slots: [0x15d_e9f0, 0x261_1520, 0x261_1530],
    transport_pulse: 0x130,
    transport_playing: 0x1f0,
    transport_sequence: 0x258,
    sequence_loop_start: 0x58,
    sequence_loop_end: 0xb0,
    sequence_looping: 0x108,
};

#[must_use]
pub(crate) const fn profile_for(backend: FirmwareBackend) -> TransportProfile {
    match backend {
        FirmwareBackend::Fw13 => FW13_TRANSPORT,
        FirmwareBackend::Fw14 => FW14_TRANSPORT,
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub playing: bool,
    pub pulse: u64,
    pub loop_start: u64,
    pub loop_end: u64,
    pub looping: bool,
}

#[allow(dead_code)]
pub(crate) fn snapshot_for_with<FRPtr, FR64, FR32>(
    engine: usize,
    base: usize,
    backend: FirmwareBackend,
    mut read_ptr: FRPtr,
    mut read_u64: FR64,
    mut read_u32: FR32,
) -> Option<Snapshot>
where
    FRPtr: FnMut(usize) -> Option<usize>,
    FR64: FnMut(usize) -> Option<u64>,
    FR32: FnMut(usize) -> Option<u32>,
{
    if engine == 0 || base == 0 {
        return None;
    }
    let profile = profile_for(backend);
    if read_ptr(engine)? != base.checked_add(profile.engine_vtable)? {
        return None;
    }
    let transport = read_ptr(engine.checked_add(profile.engine_transport)?)?;
    let vtable = read_ptr(transport)?;
    if read_ptr(vtable.checked_add(0x18)?)? != base.checked_add(profile.timeline_slots[0])?
        || read_ptr(vtable.checked_add(0x28)?)? != base.checked_add(profile.timeline_slots[1])?
        || read_ptr(vtable.checked_add(0x30)?)? != base.checked_add(profile.timeline_slots[2])?
    {
        return None;
    }
    let sequence = read_ptr(transport.checked_add(profile.transport_sequence)?)?;
    let extra = read_ptr(engine.checked_add(profile.engine_extra)?).is_some();
    let raw = read_u64(transport.checked_add(profile.transport_pulse)?)?;
    let pulse = if extra {
        raw.checked_add(read_u64(engine.checked_add(profile.engine_extra_offset)?)?)?
    } else {
        raw
    };
    let loop_start = read_u64(sequence.checked_add(profile.sequence_loop_start)?)?;
    let loop_end = read_u64(sequence.checked_add(profile.sequence_loop_end)?)?;
    let playing = read_u32(transport.checked_add(profile.transport_playing)?)? as u8 != 0;
    let looping = read_u32(sequence.checked_add(profile.sequence_looping)?)? as u8 != 0;
    (loop_end > loop_start && pulse < (1_u64 << 48)).then_some(Snapshot {
        playing,
        pulse,
        loop_start,
        loop_end,
        looping,
    })
}

/// Read scalar fields only from the engine obtained in the active render call
/// for the explicitly verified backend. Every dependent read uses the SDK's
/// checked process-memory reader.
#[allow(dead_code)]
pub(crate) fn snapshot_for(
    engine: usize,
    base: usize,
    backend: FirmwareBackend,
) -> Option<Snapshot> {
    snapshot_for_with(
        engine,
        base,
        backend,
        image::read_pointer,
        image::read_u64,
        image::read_u32,
    )
}

/// Read scalar fields using the active authenticated firmware backend.
#[allow(dead_code)]
pub(crate) fn snapshot(engine: usize, base: usize) -> Option<Snapshot> {
    let backend = active_firmware()?;
    snapshot_for(engine, base, backend)
}

#[allow(dead_code)]
#[derive(Default)]
pub(crate) struct UnwrapClock {
    previous: Option<(Snapshot, u64, u64)>,
}

impl UnwrapClock {
    /// Returns an unwrapped pulse and whether this observation begins a new
    /// timeline after a seek, a start, or a change to the loop definition.
    #[allow(dead_code)]
    pub(crate) fn observe(&mut self, snapshot: Snapshot, now_ms: u64, bpm: f32) -> (u64, bool) {
        let mut reset = true;
        let mut total = snapshot.pulse;
        if let Some((previous, previous_total, previous_ms)) = self.previous {
            let elapsed = now_ms.saturating_sub(previous_ms);
            let max_delta =
                ((f64::from(bpm) * 960.0 * elapsed as f64 / 60_000.0) as u64).saturating_add(120);
            let same_loop = previous.looping == snapshot.looping
                && previous.loop_start == snapshot.loop_start
                && previous.loop_end == snapshot.loop_end;
            let delta = if snapshot.pulse >= previous.pulse {
                Some(snapshot.pulse - previous.pulse)
            } else if snapshot.looping
                && previous.pulse <= snapshot.loop_end
                && snapshot.pulse >= snapshot.loop_start
            {
                Some(snapshot.loop_end - previous.pulse + snapshot.pulse - snapshot.loop_start)
            } else {
                None
            };
            if previous.playing
                && snapshot.playing
                && same_loop
                && let Some(delta) = delta.filter(|delta| *delta <= max_delta)
            {
                total = previous_total.saturating_add(delta);
                reset = false;
            }
        }
        self.previous = Some((snapshot, total, now_ms));
        (total, reset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_wrap_is_unwrapped_and_a_seek_starts_a_new_timeline() {
        let mut clock = UnwrapClock::default();
        let mut s = Snapshot {
            playing: true,
            pulse: 7600,
            loop_start: 0,
            loop_end: 7680,
            looping: true,
        };
        assert_eq!(clock.observe(s, 1000, 120.0), (7600, true));
        s.pulse = 20;
        assert_eq!(clock.observe(s, 1050, 120.0), (7700, false));
        s.pulse = 3000;
        assert_eq!(clock.observe(s, 1100, 120.0), (3000, true));
        s.playing = false;
        assert_eq!(clock.observe(s, 1150, 120.0), (3000, true));
    }

    #[test]
    fn loop_endpoint_can_be_observed_before_position_wraps() {
        let mut clock = UnwrapClock::default();
        let mut s = Snapshot {
            playing: true,
            pulse: 7680,
            loop_start: 0,
            loop_end: 7680,
            looping: true,
        };
        assert_eq!(clock.observe(s, 1000, 128.0), (7680, true));
        s.pulse = 6;
        assert_eq!(clock.observe(s, 1003, 128.0), (7686, false));
    }

    fn write_usize(buf: &mut [u8], offset: usize, value: usize) {
        buf[offset..offset + core::mem::size_of::<usize>()].copy_from_slice(&value.to_le_bytes());
    }

    fn write_u64(buf: &mut [u8], offset: usize, value: u64) {
        buf[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    fn write_u32(buf: &mut [u8], offset: usize, value: u32) {
        buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    #[test]
    fn snapshot_reads_both_13_and_14_layouts_and_rejects_mismatched_profiles() {
        for (backend, alt_backend) in [
            (FirmwareBackend::Fw13, FirmwareBackend::Fw14),
            (FirmwareBackend::Fw14, FirmwareBackend::Fw13),
        ] {
            let profile = profile_for(backend);
            let base = 0x1000_0000usize;
            let mut engine_buf = vec![0u8; 0x900];
            let mut transport_buf = vec![0u8; 0x300];
            let mut vtable_buf = vec![0u8; 0x60];
            let mut sequence_buf = vec![0u8; 0x200];

            write_usize(&mut vtable_buf, 0x18, base + profile.timeline_slots[0]);
            write_usize(&mut vtable_buf, 0x28, base + profile.timeline_slots[1]);
            write_usize(&mut vtable_buf, 0x30, base + profile.timeline_slots[2]);

            write_u64(&mut sequence_buf, profile.sequence_loop_start, 960);
            write_u64(&mut sequence_buf, profile.sequence_loop_end, 15360);
            write_u32(&mut sequence_buf, profile.sequence_looping, 1);

            write_usize(
                &mut transport_buf,
                0,
                vtable_buf.as_ptr() as usize,
            );
            write_usize(
                &mut transport_buf,
                profile.transport_sequence,
                sequence_buf.as_ptr() as usize,
            );
            write_u64(&mut transport_buf, profile.transport_pulse, 1920);
            write_u32(&mut transport_buf, profile.transport_playing, 1);

            write_usize(&mut engine_buf, 0, base + profile.engine_vtable);
            write_usize(
                &mut engine_buf,
                profile.engine_transport,
                transport_buf.as_ptr() as usize,
            );
            write_usize(&mut engine_buf, profile.engine_extra, 0xdead_beef);
            write_u64(&mut engine_buf, profile.engine_extra_offset, 240);

            let engine_ptr = engine_buf.as_ptr() as usize;
            let read_raw = |addr: usize, len: usize| -> Option<&[u8]> {
                for slice in [
                    engine_buf.as_slice(),
                    transport_buf.as_slice(),
                    vtable_buf.as_slice(),
                    sequence_buf.as_slice(),
                ] {
                    let start = slice.as_ptr() as usize;
                    let end = start + slice.len();
                    if addr >= start && addr + len <= end {
                        let off = addr - start;
                        return Some(&slice[off..off + len]);
                    }
                }
                None
            };
            let rptr = |addr: usize| -> Option<usize> {
                let bytes = read_raw(addr, 8)?;
                let val = u64::from_le_bytes(bytes.try_into().ok()?);
                (val != 0).then_some(val as usize)
            };
            let ru64 = |addr: usize| -> Option<u64> {
                let bytes = read_raw(addr, 8)?;
                Some(u64::from_le_bytes(bytes.try_into().ok()?))
            };
            let ru32 = |addr: usize| -> Option<u32> {
                let bytes = read_raw(addr, 4)?;
                Some(u32::from_le_bytes(bytes.try_into().ok()?))
            };

            assert_eq!(
                snapshot_for_with(engine_ptr, base, backend, rptr, ru64, ru32),
                Some(Snapshot {
                    playing: true,
                    pulse: 2160,
                    loop_start: 960,
                    loop_end: 15360,
                    looping: true,
                })
            );
            // Cross-backend profile must fail closed.
            assert_eq!(
                snapshot_for_with(engine_ptr, base, alt_backend, rptr, ru64, ru32),
                None
            );

            // Clearing extra pointer drops extra_offset from pulse calculation.
            write_usize(&mut engine_buf, profile.engine_extra, 0);
            let read_raw2 = |addr: usize, len: usize| -> Option<&[u8]> {
                for slice in [
                    engine_buf.as_slice(),
                    transport_buf.as_slice(),
                    vtable_buf.as_slice(),
                    sequence_buf.as_slice(),
                ] {
                    let start = slice.as_ptr() as usize;
                    let end = start + slice.len();
                    if addr >= start && addr + len <= end {
                        let off = addr - start;
                        return Some(&slice[off..off + len]);
                    }
                }
                None
            };
            let rptr2 = |addr: usize| -> Option<usize> {
                let bytes = read_raw2(addr, 8)?;
                let val = u64::from_le_bytes(bytes.try_into().ok()?);
                (val != 0).then_some(val as usize)
            };
            let ru64_2 = |addr: usize| -> Option<u64> {
                let bytes = read_raw2(addr, 8)?;
                Some(u64::from_le_bytes(bytes.try_into().ok()?))
            };
            let ru32_2 = |addr: usize| -> Option<u32> {
                let bytes = read_raw2(addr, 4)?;
                Some(u32::from_le_bytes(bytes.try_into().ok()?))
            };
            assert_eq!(
                snapshot_for_with(engine_ptr, base, backend, rptr2, ru64_2, ru32_2),
                Some(Snapshot {
                    playing: true,
                    pulse: 1920,
                    loop_start: 960,
                    loop_end: 15360,
                    looping: true,
                })
            );
        }
    }
}
