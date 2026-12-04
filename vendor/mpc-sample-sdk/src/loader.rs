//! The mod lifecycle: find the app, verify that it is the tested firmware,
//! install the SDK's hooks, and hand control to the mod.
//!
//! A mod does not call any of this itself; it emits the [`crate::export_mod!`]
//! entry point once and implements [`crate::Mod`].

use core::cell::Cell;
use core::fmt;

use crate::event::{AudioHooks, Mod, NoteInterceptor, SurfaceEvent};
use crate::image::{self, Firmware};
use crate::sites;

/// Two words of every site the SDK patches, so a different firmware is refused
/// instead of hooked at the wrong offsets.
pub(crate) const FIRMWARE_SITES: [(usize, u32); 38] = [
    (0x0159_f910, 0xd503_233f),
    (0x00f5_35c0, 0xd503_233f),
    (0x0114_9880, 0xd503_233f),
    (0x013b_b930, 0xd503_233f),
    (0x0140_dbc0, 0xd503_233f),
    (0x0143_ed40, 0xd503_233f),
    (0x0143_f0b0, 0xd503_233f),
    (0x014a_7580, 0xd503_233f),
    (0x0154_5a50, 0xd503_233f),
    (0x0159_f230, 0x3940_2003),
    (0x0159_f2f0, 0xd503_245f),
    (0x015e_70c0, 0xd503_233f),
    (0x016b_6060, 0xd503_245f),
    (0x0192_d040, 0xd503_233f),
    (0x0195_cf40, 0xd503_233f),
    (0x0195_d1c0, 0xd503_233f),
    (0x0196_0af0, 0xd503_233f),
    (0x0196_0d50, 0xd503_233f),
    (0x0196_8020, 0xd503_233f),
    (0x01d8_aff0, 0xd503_233f),
    (0x01df_3330, 0xd503_233f),
    (0x01e2_70d0, 0xd503_233f),
    (0x01e2_7360, 0xd503_233f),
    (0x020a_3b10, 0xd503_233f),
    (0x020a_7140, 0xd503_233f),
    (0x020a_9fa0, 0xd503_233f),
    (0x020a_a9e0, 0xd503_233f),
    (0x0211_b090, 0xd503_233f),
    (0x0214_72f0, 0xd503_233f),
    (0x023a_ff60, 0xd503_233f),
    (0x027e_4400, 0xd503_233f),
    (0x0280_4e90, 0xd503_233f),
    (0x0280_dca0, 0xd503_233f),
    (0x0281_00c0, 0xd503_233f),
    (0x0281_2f10, 0xd503_245f),
    (0x0281_4ec0, 0xd503_233f),
    (0x0282_2260, 0xd503_233f),
    (0x0294_1ff0, 0xd503_245f),
];

/// Why a mod could not be installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallError {
    /// The stock app is not loaded.
    NotFound,
    /// The loaded image is not the firmware this SDK was built against.
    WrongFirmware,
    /// The firmware is recognized but its backend is not implemented yet.
    BackendUnavailable,
    /// Not one hook site could be installed.
    NoHooks,
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("the MPC Sample is not loaded"),
            Self::WrongFirmware => f.write_str("unsupported firmware image"),
            Self::BackendUnavailable => f.write_str("recognized firmware backend is not available"),
            Self::NoHooks => f.write_str("no hook site could be installed"),
        }
    }
}

impl std::error::Error for InstallError {}

/// The installed mod, if any.  Written once from the constructor, read from the
/// app's threads. The mutex enforces exclusive access without waiting.
static MODULE: std::sync::OnceLock<std::sync::Mutex<&'static mut dyn Mod>> =
    std::sync::OnceLock::new();

/// The audio-side hooks, copied out of the mod at install.
///
/// Audio callbacks call these function pointers directly instead of taking the
/// module mutex, so a slow UI callback (Extract, a file write, a paint) can
/// never drop an audio block.
static AUDIO: std::sync::OnceLock<AudioHooks> = std::sync::OnceLock::new();
static SURFACE_OBSERVER: std::sync::OnceLock<fn(SurfaceEvent)> = std::sync::OnceLock::new();
static NOTE_INTERCEPTOR: std::sync::OnceLock<NoteInterceptor> = std::sync::OnceLock::new();

/// Return the installed real-time note interceptor, if any.
pub(crate) fn note_interceptor() -> Option<NoteInterceptor> {
    NOTE_INTERCEPTOR.get().copied()
}

/// Observe surface events without taking the module mutex.
pub(crate) fn observe_surface(event: SurfaceEvent) {
    if let Some(observer) = SURFACE_OBSERVER.get() {
        observer(event);
    }
}

thread_local! {
    /// Whether this thread is already inside a mod callback.
    ///
    /// A nested callback (paint -> string constructor, audio -> native input)
    /// must not wait for itself and must not observe a second `&mut`.
    static IN_CALLBACK: Cell<bool> = const { Cell::new(false) };
}

/// Resets the per-thread reentry marker even if the callback unwinds.
struct Reentry;

impl Reentry {
    fn enter() -> Option<Self> {
        if IN_CALLBACK.with(Cell::get) {
            return None;
        }
        IN_CALLBACK.with(|flag| flag.set(true));
        Some(Self)
    }
}

impl Drop for Reentry {
    fn drop(&mut self) {
        IN_CALLBACK.with(|flag| flag.set(false));
    }
}

use core::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static INPUT_WAIT_RECOVERED: AtomicU64 = AtomicU64::new(0);
static INPUT_WAIT_TIMEOUTS: AtomicU64 = AtomicU64::new(0);
const INPUT_WAIT_LIMIT: Duration = Duration::from_millis(25);

/// Cumulative cross-thread contention stats for [`with_mod_input`]:
/// `(resolved_after_waiting, timed_out)`.
#[must_use]
pub fn input_wait_stats() -> (u64, u64) {
    (
        INPUT_WAIT_RECOVERED.load(Ordering::Relaxed),
        INPUT_WAIT_TIMEOUTS.load(Ordering::Relaxed),
    )
}

/// Run `f` with exclusive access to the installed mod from the UI side.
///
/// UI paint/label callbacks never wait: if another callback owns the slot,
/// they return `None` immediately so painting never stalls.  A nested callback
/// on the same thread also observes `None`, which prevents reentrant `&mut`
/// aliasing.
pub fn with_mod<R>(f: impl FnOnce(&mut dyn Mod) -> R) -> Option<R> {
    dispatch(MODULE.get()?, f)
}

/// Run `f` with exclusive access from a discrete hardware input callback
/// (buttons, encoder, pad events).
///
/// Same-thread reentry is refused immediately via [`Reentry`].  Cross-thread
/// contention with `on_paint` briefly waits (up to 25 ms) instead of dropping
/// SHIFT or B1/B2/B3 transitions when another thread is painting a frame.
pub fn with_mod_input<R>(f: impl FnOnce(&mut dyn Mod) -> R) -> Option<R> {
    dispatch_wait(MODULE.get()?, INPUT_WAIT_LIMIT, f)
}

/// The audio hooks, or the empty set before install.
#[must_use]
pub fn audio_hooks() -> AudioHooks {
    AUDIO.get().copied().unwrap_or_default()
}

/// Run `f` if no other UI callback owns the module.
fn dispatch<R>(
    slot: &std::sync::Mutex<&'static mut dyn Mod>,
    f: impl FnOnce(&mut dyn Mod) -> R,
) -> Option<R> {
    let _reentry = Reentry::enter()?;
    let mut module = match slot.try_lock() {
        Ok(module) => module,
        Err(std::sync::TryLockError::WouldBlock) => return None,
        Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
    };
    Some(f(&mut **module))
}

/// Run `f`, briefly yielding if another thread currently holds the module mutex.
fn dispatch_wait<R>(
    slot: &std::sync::Mutex<&'static mut dyn Mod>,
    limit: Duration,
    f: impl FnOnce(&mut dyn Mod) -> R,
) -> Option<R> {
    let _reentry = Reentry::enter()?;
    let mut module = match slot.try_lock() {
        Ok(module) => module,
        Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            let deadline = Instant::now() + limit;
            let mut spins = 0u32;
            loop {
                if spins < 16 {
                    std::thread::yield_now();
                } else {
                    std::thread::sleep(Duration::from_micros(50));
                }
                spins = spins.saturating_add(1);
                match slot.try_lock() {
                    Ok(module) => {
                        INPUT_WAIT_RECOVERED.fetch_add(1, Ordering::Relaxed);
                        break module;
                    }
                    Err(std::sync::TryLockError::Poisoned(error)) => {
                        INPUT_WAIT_RECOVERED.fetch_add(1, Ordering::Relaxed);
                        break error.into_inner();
                    }
                    Err(std::sync::TryLockError::WouldBlock) => {
                        if Instant::now() >= deadline {
                            INPUT_WAIT_TIMEOUTS.fetch_add(1, Ordering::Relaxed);
                            return None;
                        }
                    }
                }
            }
        }
    };
    Some(f(&mut **module))
}

/// Whether every site word matches the tested firmware.
#[must_use]
pub fn firmware_ok(base: usize) -> bool {
    for (offset, expected) in FIRMWARE_SITES {
        let Some(word) = image::read_u32(base + offset) else {
            return false;
        };
        if word != expected {
            return false;
        }
    }
    true
}

/// The stock app's load address, or zero when it is not loaded.
#[must_use]
pub fn find_main() -> usize {
    Firmware::find().map_or(0, Firmware::base)
}

/// Install `module`: find and verify the firmware, install the hooks, and call
/// [`Mod::on_start`].
///
/// # Errors
///
/// Returns [`InstallError`] when the app is missing, the image is not the tested
/// firmware, or no hook site could be installed.
///
/// # Safety
///
/// Must run once, from the loader's `.init_array`, before the app's threads
/// start.  The module must stay alive for the life of the process.
pub unsafe fn install(module: &'static mut dyn Mod) -> Result<(), InstallError> {
    let Some(firmware) = Firmware::find() else {
        return Err(InstallError::NotFound);
    };
    // Both fingerprints are checked before any hooks or module callbacks.
    // Exactly one complete profile must match; unknown or ambiguous images fail
    // closed without touching memory or starting the mod.
    let Some(backend) = crate::firmware::select_backend(firmware.base(), image::read_u32) else {
        return Err(InstallError::WrongFirmware);
    };
    crate::firmware::set_active_backend(Some(backend));
    // SAFETY: the unique matching firmware image was verified above.
    unsafe { image::set_base(firmware.base()) };

    // Keep the ALSA taps linked; they are resolved by name by the app.
    crate::audio::keep_exports();
    // SAFETY: verified image, one installation before application threads.
    if !unsafe { sites::install_for(backend, firmware.base()) } {
        return Err(InstallError::NoHooks);
    }
    if let Some(interceptor) = module.note_interceptor() {
        let _ = NOTE_INTERCEPTOR.set(interceptor);
    }
    if let Some(observer) = module.surface_observer() {
        let _ = SURFACE_OBSERVER.set(observer);
    }
    let hooks = module.audio();
    let _ = AUDIO.set(hooks);
    module.on_start();
    let _ = MODULE.set(std::sync::Mutex::new(module));
    Ok(())
}

/// Emit the `.init_array` entry point for a mod type.
///
/// The type must implement [`crate::Mod`] and [`Default`].
#[macro_export]
macro_rules! export_mod {
    ($ty:ty) => {
        #[used]
        #[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
        static MPC_SDK_ENTRY: extern "C" fn() = {
            extern "C" fn start() {
                static mut MODULE: ::core::option::Option<$ty> = None;
                // SAFETY: the loader runs this once, before the app's threads.
                let module: &'static mut $ty = unsafe {
                    let slot = &mut *::core::ptr::addr_of_mut!(MODULE);
                    slot.get_or_insert_with(<$ty>::default)
                };
                // SAFETY: as above; the module lives for the process.
                let _ = unsafe { $crate::install(module) };
            }
            start
        };
    };
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, mpsc};

    use super::{dispatch, firmware_ok};
    use crate::event::Mod;

    #[derive(Default)]
    struct Probe;

    impl Mod for Probe {}

    fn leaked() -> &'static mut dyn Mod {
        Box::leak(Box::new(Probe))
    }

    #[test]
    fn a_zero_image_is_not_the_firmware() {
        assert!(!firmware_ok(0));
    }

    #[test]
    fn reentrant_dispatch_is_refused_instead_of_aliasing() {
        let slot: Mutex<&'static mut dyn Mod> = Mutex::new(leaked());
        let outer = dispatch(&slot, |_| {
            assert!(dispatch(&slot, |_| ()).is_none(), "reentry must see None");
            7_u8
        });
        assert_eq!(outer, Some(7));
        assert_eq!(dispatch(&slot, |_| 8_u8), Some(8));
    }

    #[test]
    fn a_ui_callback_does_not_wait_for_another_ui_callback() {
        let slot = Arc::new(Mutex::new(leaked()));
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let holder = {
            let slot = Arc::clone(&slot);
            std::thread::spawn(move || {
                dispatch(&slot, |_| {
                    started_tx.send(()).expect("started");
                    release_rx.recv().expect("release");
                })
            })
        };
        started_rx.recv().expect("UI callback running");
        // Waiting here would deadlock a native operation called from the first
        // callback; the second UI callback must be forwarded instead.
        assert!(dispatch(&slot, |_| ()).is_none());
        release_tx.send(()).expect("release holder");
        holder.join().expect("holder");
    }

    #[test]
    fn input_callback_waits_for_concurrent_paint_instead_of_dropping() {
        use std::time::{Duration, Instant};

        let slot = Arc::new(Mutex::new(leaked()));
        let (started_tx, started_rx) = mpsc::channel();
        let holder = {
            let slot = Arc::clone(&slot);
            std::thread::spawn(move || {
                dispatch(&slot, |_| {
                    started_tx.send(()).expect("started");
                    std::thread::sleep(Duration::from_millis(3));
                })
            })
        };
        started_rx.recv().expect("paint holding module mutex");
        let before = super::input_wait_stats().0;
        let t0 = Instant::now();
        let res = super::dispatch_wait(&slot, Duration::from_millis(100), |_| 42_u8);
        assert_eq!(res, Some(42), "button input must not be dropped during paint");
        assert!(t0.elapsed() >= Duration::from_millis(2));
        assert!(super::input_wait_stats().0 > before);
        holder.join().expect("holder");
    }

    #[test]
    fn input_callback_refuses_same_thread_reentry() {
        use std::time::Duration;

        let slot: Mutex<&'static mut dyn Mod> = Mutex::new(leaked());
        let outer = super::dispatch_wait(&slot, Duration::from_millis(10), |_| {
            assert!(
                super::dispatch_wait(&slot, Duration::from_millis(10), |_| ()).is_none(),
                "reentrant input callback on same thread must be refused immediately"
            );
            9_u8
        });
        assert_eq!(outer, Some(9));
    }
}
