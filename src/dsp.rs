//! Minimal, allocation-free DSP numeric guards backported from the 0.0.8 baseline.
//!
//! Only the safety helpers needed by the 0.0.7 audio path are included here:
//! no de-clicker, voice allocator, smoothing engine or new engine modes.

#![allow(dead_code)]

/// Target true-peak headroom of the 0.0.8 DSP baseline, in dBTP.
/// Kept as a documented constant for the later PCM stage; this version dispatches
/// note events rather than samples, so it does not scale the live velocity path.
pub const HEADROOM_DBTP: f32 = -1.0;

/// Linear amplitude gain equivalent to [`HEADROOM_DBTP`] (10^(-1/20)).
pub const HEADROOM_GAIN: f32 = 0.89125094;

/// Sanitize an `f32`: NaN and ±Infinity become `default`, finite values are clamped.
#[inline(always)]
pub fn sanitize_f32(v: f32, min: f32, max: f32, default: f32) -> f32 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        default
    }
}

/// Safe conversion from a pad id (0..16) to an array index.
#[inline(always)]
pub fn saturate_pad_id(pad_id: u8) -> Option<usize> {
    if pad_id < 16 {
        Some(usize::from(pad_id))
    } else {
        None
    }
}

/// Safe floating-point division: `x / 0`, `0 / 0` and non-finite operands
/// (including a non-finite result) yield `default` instead of leaking NaN/Inf.
#[inline(always)]
pub fn safe_div(a: f32, b: f32, default: f32) -> f32 {
    if b == 0.0 || !b.is_finite() {
        return default;
    }
    let result = a / b;
    if result.is_finite() {
        result
    } else {
        default
    }
}

/// Clamp a finite audio sample to [-1.0, 1.0]; NaN/±Infinity become silence.
#[inline(always)]
pub fn clamp_audio(sample: f32) -> f32 {
    sanitize_f32(sample, -1.0, 1.0, 0.0)
}

/// Normalize a raw 16-bit velocity to [0.0, 1.0] without an unsafe division.
#[inline(always)]
pub fn normalize_velocity(velocity: u16) -> f32 {
    clamp_audio(safe_div(f32::from(velocity), f32::from(u16::MAX), 0.0))
}

/// Convert a normalized velocity to raw 16-bit, rejecting NaN/Inf and non-positive
/// input. Out-of-range finite values are clamped so the float→int cast cannot overflow.
#[inline(always)]
pub fn velocity_to_u16(velocity: f32) -> Option<u16> {
    if !velocity.is_finite() || velocity <= 0.0 {
        return None;
    }
    let scaled = (sanitize_f32(velocity, 0.0, 1.0, 0.0) * f32::from(u16::MAX)).round();
    Some(scaled.clamp(0.0, f32::from(u16::MAX)) as u16)
}

/// Add a pitch transpose after widening to `i32`, so `i8` cannot overflow.
/// The firmware 16 Levels pitch range is [-24, +24].
#[inline(always)]
pub fn transpose_pitch(base: i8, transpose: i8) -> i8 {
    (i32::from(base) + i32::from(transpose)).clamp(-24, 24) as i8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_f32_rejects_nan_and_infinity() {
        assert_eq!(sanitize_f32(f32::NAN, 0.0, 1.0, 0.25), 0.25);
        assert_eq!(sanitize_f32(f32::INFINITY, 0.0, 1.0, 0.25), 0.25);
        assert_eq!(sanitize_f32(f32::NEG_INFINITY, 0.0, 1.0, 0.25), 0.25);
        assert_eq!(sanitize_f32(0.5, 0.0, 1.0, 0.25), 0.5);
        assert_eq!(sanitize_f32(2.0, 0.0, 1.0, 0.25), 1.0);
    }

    #[test]
    fn safe_div_handles_zero_bad_operands_and_normal_math() {
        assert_eq!(safe_div(1.0, 0.0, 0.5), 0.5);
        assert_eq!(safe_div(0.0, 0.0, 0.5), 0.5);
        assert_eq!(safe_div(1.0, f32::NAN, 0.5), 0.5);
        assert_eq!(safe_div(f32::INFINITY, 2.0, 0.5), 0.5);
        assert_eq!(safe_div(1.0, f32::INFINITY, 0.5), 0.5);
        assert_eq!(safe_div(1.0, 4.0, 0.5), 0.25);
    }

    #[test]
    fn clamp_audio_bounds_samples_and_silences_nonfinite() {
        assert_eq!(clamp_audio(2.0), 1.0);
        assert_eq!(clamp_audio(-2.0), -1.0);
        assert_eq!(clamp_audio(0.25), 0.25);
        assert_eq!(clamp_audio(f32::NAN), 0.0);
        assert_eq!(clamp_audio(f32::INFINITY), 0.0);
        assert_eq!(clamp_audio(f32::NEG_INFINITY), 0.0);
    }

    #[test]
    fn saturate_pad_id_accepts_only_real_pads() {
        assert_eq!(saturate_pad_id(0), Some(0));
        assert_eq!(saturate_pad_id(15), Some(15));
        assert_eq!(saturate_pad_id(16), None);
        assert_eq!(saturate_pad_id(u8::MAX), None);
    }

    #[test]
    fn velocity_conversions_stay_in_range() {
        assert_eq!(normalize_velocity(0), 0.0);
        assert_eq!(normalize_velocity(u16::MAX), 1.0);
        assert_eq!(normalize_velocity(32768), 0.50000763);

        assert_eq!(velocity_to_u16(0.0), None);
        assert_eq!(velocity_to_u16(f32::NAN), None);
        assert_eq!(velocity_to_u16(f32::INFINITY), None);
        assert_eq!(velocity_to_u16(-0.5), None);
        assert_eq!(velocity_to_u16(2.0), Some(u16::MAX));
        assert_eq!(velocity_to_u16(0.25), Some(16384));
    }

    #[test]
    fn transpose_pitch_never_overflows_i8_and_stays_in_firmware_range() {
        assert_eq!(transpose_pitch(0, 7), 7);
        assert_eq!(transpose_pitch(24, 24), 24);
        assert_eq!(transpose_pitch(-24, -24), -24);
        assert_eq!(transpose_pitch(i8::MAX, i8::MAX), 24);
        assert_eq!(transpose_pitch(i8::MIN, i8::MIN), -24);
    }

    #[test]
    fn headroom_constant_matches_the_baseline() {
        assert_eq!(HEADROOM_DBTP, -1.0);
        assert!((0.0..1.0).contains(&HEADROOM_GAIN));
    }
}
