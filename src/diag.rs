//! Low-volume diagnostics for the staged 0.0.6 test builds.
//!
//! Audio threads only bump atomics. The once-per-second summary is emitted from
//! `on_paint` (UI thread) to stderr (captured in the guest journal) and to a
//! size-capped rotating file under volatile /run. No allocation or file I/O
//! on RT paths. /run is a tmpfs on the MPC: nothing survives a reboot.

use core::sync::atomic::{AtomicI64, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

// tick() is called from both on_paint (UI) and the tempo monitor thread.
static FILE_LOCK: Mutex<()> = Mutex::new(());

const LOG_PATH: &str = "/run/arpeggigator-6-events.log";
const MAX_LOG_BYTES: u64 = 128 * 1024;

static STEPS: AtomicU64 = AtomicU64::new(0);
static LAST_PAD: AtomicU32 = AtomicU32::new(0xff);
static LAST_NOTE: AtomicU32 = AtomicU32::new(0);
static LAST_PITCH: AtomicI64 = AtomicI64::new(0);
static LAST_ACTIVITY_MS: AtomicI64 = AtomicI64::new(0);
static LAST_LOG_MS: AtomicI64 = AtomicI64::new(0);
static CTX_MODE: AtomicU8 = AtomicU8::new(0);
static CTX_ENABLED: AtomicU8 = AtomicU8::new(0);
static CTX_HOLD: AtomicU8 = AtomicU8::new(0);
static CTX_L16: AtomicU8 = AtomicU8::new(0);
static CTX_FRZ: AtomicU8 = AtomicU8::new(0);

// Clock telemetry from the render thread. Four plain atomics; no locks, no I/O.
static CLOCK_BPM_BITS: AtomicU32 = AtomicU32::new(0);
static CLOCK_RATE_IDX: AtomicU8 = AtomicU8::new(0);
static CLOCK_STEP: AtomicU64 = AtomicU64::new(0);
static CLOCK_GRID_ERR_US: AtomicI64 = AtomicI64::new(0);

/// Read-only animation access to the scheduler's NEXT step index.
pub fn clock_step() -> u64 {
    CLOCK_STEP.load(Ordering::Relaxed)
}

/// Existing telemetry measures time since the previous grid deadline.
pub fn clock_step_age_ms() -> u64 {
    (CLOCK_GRID_ERR_US.load(Ordering::Relaxed).max(0) as u64) / 1000
}

/// Publish one clock sample from `State::tick()` on the audio thread.
///
/// `bpm: None` (encoded as zero bits, an impossible musical tempo) renders as
/// `null` in the heartbeat; `step`/`grid_err_us` are zero when not playing.
pub fn set_clock(bpm: Option<f32>, rate_idx: u8, step: u64, grid_err_us: i64) {
    CLOCK_BPM_BITS.store(bpm.map_or(0, f32::to_bits), Ordering::Relaxed);
    CLOCK_RATE_IDX.store(rate_idx, Ordering::Relaxed);
    CLOCK_STEP.store(step, Ordering::Relaxed);
    CLOCK_GRID_ERR_US.store(grid_err_us, Ordering::Relaxed);
}

/// Published from `on_paint` (UI thread) so the heartbeat can show whether
/// mode switching and HOLD were actually registered by the mod.
pub fn set_context(mode: u8, enabled: bool, hold: bool, l16: bool, freeze: bool) {
    CTX_MODE.store(mode, Ordering::Relaxed);
    CTX_ENABLED.store(u8::from(enabled), Ordering::Relaxed);
    CTX_HOLD.store(u8::from(hold), Ordering::Relaxed);
    CTX_L16.store(u8::from(l16), Ordering::Relaxed);
    CTX_FRZ.store(u8::from(freeze), Ordering::Relaxed);
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as i64)
}

/// Called from the audio render path. Cheap atomics only.
pub fn note_on(pad: u8, note: u8, pitch: i8) {
    let now_ms = now_ms();
    STEPS.fetch_add(1, Ordering::Relaxed);
    LAST_PAD.store(u32::from(pad), Ordering::Relaxed);
    LAST_NOTE.store(u32::from(note), Ordering::Relaxed);
    LAST_PITCH.store(i64::from(pitch), Ordering::Relaxed);
    LAST_ACTIVITY_MS.store(now_ms, Ordering::Relaxed);
}

/// Called from `on_paint`. Emits at most one line per second.
pub fn tick() {
    let now_ms = now_ms();
    let last = LAST_LOG_MS.load(Ordering::Relaxed);
    if last == 0 {
        // First heartbeat: anchor idle time to startup instead of the Unix epoch.
        LAST_ACTIVITY_MS.store(now_ms, Ordering::Relaxed);
    }
    if now_ms.saturating_sub(last) < 1_000 {
        return;
    }
    if LAST_LOG_MS
        .compare_exchange(last, now_ms, Ordering::Relaxed, Ordering::Relaxed)
        .is_err()
    {
        return;
    }
    let idle = now_ms.saturating_sub(LAST_ACTIVITY_MS.load(Ordering::Relaxed));
    let bpm_bits = CLOCK_BPM_BITS.load(Ordering::Relaxed);
    let bpm = if bpm_bits == 0 {
        "null".to_owned()
    } else {
        format!("{:.3}", f32::from_bits(bpm_bits))
    };
    let rate_idx = usize::from(CLOCK_RATE_IDX.load(Ordering::Relaxed));
    let rate = crate::StepRate::ALL
        .get(rate_idx)
        .map_or("?", |step_rate| step_rate.label());
    let (btn_waits, btn_timeouts) = mpc_sample_sdk::loader::input_wait_stats();
    // Existing fields keep their order; clock telemetry is appended so older
    // log parsers can keep reading the original prefix unchanged.
    let line = format!(
        "[AG6] t={now_ms} steps={} last_pad={} note={} pitch={} idle_ms={idle} mode={} en={} hold={} l16={} frz={} bpm={} rate={} step={} grid_err_us={} btn_waits={} btn_to={}\n",
        STEPS.load(Ordering::Relaxed),
        LAST_PAD.load(Ordering::Relaxed),
        LAST_NOTE.load(Ordering::Relaxed),
        LAST_PITCH.load(Ordering::Relaxed),
        CTX_MODE.load(Ordering::Relaxed),
        CTX_ENABLED.load(Ordering::Relaxed),
        CTX_HOLD.load(Ordering::Relaxed),
        CTX_L16.load(Ordering::Relaxed),
        CTX_FRZ.load(Ordering::Relaxed),
        bpm,
        rate,
        CLOCK_STEP.load(Ordering::Relaxed),
        CLOCK_GRID_ERR_US.load(Ordering::Relaxed),
        btn_waits,
        btn_timeouts,
    );
    eprintln!("{}", line.trim_end());
    append_rotated(&line);
}

fn append_rotated(line: &str) {
    let _guard = FILE_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let result = (|| {
        if let Ok(meta) = std::fs::metadata(LOG_PATH) {
            if meta.len() >= MAX_LOG_BYTES {
                let _ = std::fs::remove_file(format!("{LOG_PATH}.3"));
                let _ = std::fs::rename(format!("{LOG_PATH}.2"), format!("{LOG_PATH}.3"));
                let _ = std::fs::rename(format!("{LOG_PATH}.1"), format!("{LOG_PATH}.2"));
                let _ = std::fs::rename(LOG_PATH, format!("{LOG_PATH}.1"));
            }
        }
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(LOG_PATH)?;
        file.write_all(line.as_bytes())
    })();
    let _ = result;
}
