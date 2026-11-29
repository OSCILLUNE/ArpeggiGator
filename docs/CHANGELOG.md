# Changelog

## 0.1.1.3 - latest / default (staging; release and tag planned)

- New ninth engine, BOMBARDINO, added to `EngineMode`; selectable with SHIFT+DATA as `0/9...9/9`.
- Approved CASE changes: CASE 1 panel layout (HOLD y=133, HOLD OFF y=147, SHIFT+DATA MENU y=163 with font 10); CASE 2 comet (wide head, four phases, HELP! only on an active pad); CASE 3 T-REX B3 (`TrexDanger` LOW/MED/HIGH/EXTREME, immediately audible, rotator cue withdrawn); CASE 4 B2 version label `v0.1.1.3`.
- BOMBARDINO animation and audio: large jaw, 45-degree front view, four-phase propellers, 40 ms vortex, smoke, cords-free bombs, HOLD freezes animation; B2 `TAXI/CLIMB/CRUISE/AFTERBR`, B3 `GLIDE/BANK/LOOP/PULLUP`, offsets `0..7`.
- Right-frame palette updated: `METAL_DARK 0xff465463`, orange frame/title `0xffffc04d`, `PULSE 0xff8bd044`, `SUB 0xff87ceeb`, `PROP_BLADE 0xff253040`, green `SKIN` frame, yellow `RATE 0xfff8ca69`, grey B1 background with orange text and frame.
- Verification (KOM 397): `201 passed / 0 failed` with `--no-default-features --lib` and with `--features native-audio --lib`.
- Artifact SHA-256: `arpeggigator-v0.1.1.3.zip` = `17e24806703a44ebf01475ade039b46fcc6bdc16f25d91a99555e54069b85bfb`; `arpeggigator-v0.1.1.3-lab.so` = `4c5ab3d1272d02e67ffca714aaeddb171075bda2e89b59696c84314a829af064`. Both ZIP listings contain exactly six entries under `autorun/`.
- Delivery: the ZIP is the ready-to-use SD-card package (unzip, copy `autorun/` to the card); the `.so` is supplied separately for emulator / QA-DEV. Release and tag `v0.1.1.3` are **planned** and do not exist at staging time; no HTTP availability is claimed.

## 0.0.7.12 - stable (staging; release and tag planned)

- Verified build of the 0.0.7.x line, keeping the native-audio SD-card package and the firmware 1.3.0.12 guard.
- Verification (KOM 397): `116 passed / 0 failed` with `--no-default-features --lib` and with `--features native-audio --lib`.
- Artifact SHA-256: `arpeggigator-v0.0.7.12.zip` = `f43bd10631b4e926138eb3d19819fdaa83b1f97cdf480af027ee83e4b6a56e9f`; `arpeggigator-v0.0.7.12-lab.so` = `054a1a7fdc8bda7e325a34d610bec3d703e6a54fed1695fda58a0d5ffe7f204c`. Both ZIP listings contain exactly six entries under `autorun/`.
- Delivery: the ZIP is the ready-to-use SD-card package (unzip, copy `autorun/` to the card); the `.so` is supplied separately for emulator / QA-DEV. Release and tag `v0.0.7.12` are **planned** and do not exist at staging time; no HTTP availability is claimed.

## 0.0.7.4 - legacy

- Fix: restore native pad LEDs when leaving 16 Levels / Sample for MUTE. The previous code forced all 16 pads to black via `extinguish_pads()`; the mod now calls `lighting::restore_pad_rgbs()`, which re-sends the MPC's remembered native colours. Pads of active tracks no longer go dark in the MUTE view.
- Added unit test `mutator_mute_sample_pad_lighting_restoration`; the full suite passes 88/88.
- Verified on the DEV/QA emulators and on physical AKAI MPC Sample hardware (firmware 1.3.0.12).

## 0.0.7.3

- Fix: dashboard refresh and stale-frame cleanup after STOP (code 81) in 16 Levels - prevents the LCD from freezing on the last frame and removes leftover overlay artefacts.
- Verified on the DEV/QA emulators and confirmed stable on physical AKAI MPC Sample hardware (30-60 min test session).

## 0.0.7.2

- Cosmetic caption fixes: `ACORDATOR` to `ACCORDATOR`, `MODE: ACORD` to `MODE: ACCORD`, and removal of the duplicated freeze suffix in the MUTATOR panel (`SUBTLE FRZ OFF FRZ: OFF` to `SUBTLE FRZ:OFF`).
- Captions moved into testable constants/functions; unit tests added.
- All public surfaces updated (README, manual, GitHub Pages) to the new names. No changes to audio, `Playback`, drop-ins or the firmware guard.

## 0.0.7.1

- Ported the verified 0.0.6.5 fix into the shipping line. `Playback::press()` now rejects presses while `EngineMode::Off` before latching the physical bit, and `clear()` resets `physical` on a mode jump through Off.
- Eliminates the intermittent "first PAD 4 press after SHIFT+B1 into Mutator/Acordator with HOLD: animation runs, no notes" bug. QA A/B with identical method: baseline `0/20` trials produced notes, fixed build `19/19` valid trials produced notes (`steps_delta` 9-29).
- Two regression tests added; the suite is now 84/84 (was 82/82). Both new tests were confirmed to FAIL on the unfixed code and PASS with the fix.

## 0.0.7.0

- Rebuilt from the clean `v0.0.6.0` source tree (`b912eed1028c9b9c54a166b36433cd349e782be0`); no fix is taken from a virtual machine, guest OS or a running `ac50` service. The repository source is the single source of truth.
- Version set to `0.0.7-0` in `Cargo.toml` and `Cargo.lock`.
- Renamed the misleading `emulator-audio` feature to `native-audio`. It is the main note engine, not an emulator detector: with it disabled the module is a UI-only overlay. The standard `scripts/build.sh` now sets `MPC_MOD_FEATURES=native-audio`, so the SD package contains the real arpeggiator. Firmware hooks remain gated by the exact 1.3.0.12 signature checks and the autorun firmware guard.
- Moved rotating diagnostics from `/tmp` to volatile `/run` (`/run/arpeggigator-6-events.log*`) so the mod leaves no file outside tmpfs.
- Added a stop flag for the read-only BPM monitor and a best-effort teardown in `Drop` (stop worker, panic the note state, extinguish pads). Committed firmware hooks cannot be unmapped by the SDK and are gone after the MPC restarts.
- Physical-safety contract: autorun copies the module to volatile `/run` and installs only `/run` systemd drop-ins with `ExecStopPost` pad cleanup. No change is made under `/etc`, `/data`, `/content` or `/factory`. The console returns to its pre-insertion state after a restart; pulling the card without a restart leaves the running mod loaded until power cycle.
- `scripts/verify-v070.py` performs 20 explicit PASS/FAIL integrity and safety checks; its report is `docs/VP-0.0.7.0-VERIFY-OUTPUT.md`.
- Full provenance table (source file -> package entry -> SHA-256) and line-by-line hardware-safety analysis are recorded in `docs/VP-0.0.7.0-*.md`.

## 0.0.6.0 UI fixes (0.0.1)

- Request a repaint when SHIFT+B1/B2/B3 or DATA/HOLD changes engine state, so the new screen and softkey captions appear while SHIFT is still held.
- Keep the overlay painted over the firmware playhead with a throttled (~30 Hz) repaint issued from the UI paint callback; HOLD state is now visible immediately.
- Serialize the rotating diagnostics file with a mutex because the heartbeat is emitted from both the UI and the tempo thread.

## 0.0.6.0

- Based on v0.0.4.9. No boot splash on the paint path (the old `draw_boot_splash` definition remains unused); no full-screen clear and no splash wake-up from audio.
- Removed the background `mod-repaint` pump after a proven SIGSEGV in that non-UI thread.
- Re-enabled generated notes in the emulator build by using `MPC_MOD_FEATURES=emulator-audio` (without it the audio hook is compiled out).
- MUTATOR: SHIFT+B3 toggles freeze; the caption reports `FRZ ON` / `FRZ OFF`, and the freeze state reaches both audio playback paths. The state is also visible as `FRZ:ON/OFF` in the overlay and `frz=` in the heartbeat.
- Added rotating diagnostics: atomics on the audio path, one line per second on journal plus `/tmp/arpeggigator-6-events.log` (4 files x 128 KiB). Heartbeat includes `mode/en/hold/l16/frz` and a startup-anchored `idle_ms`.
- The single-STOP-in-HOLD change was tested and reverted as a regression; STOP keeps v0.0.4.9 semantics.
- Staging-only feature gates `stage-arp-only` / `stage-melody-only` remain declared but are NOT enabled in the final build.
- Deferred: `map_surface_pad`, `PANIC_COUNT`, and the unload-time voice cleanup (see the live handoff).

## 0.0.4.9

- Turn off all pads when resetting the engine, on double STOP and when the module drops.
- Add a systemd post-stop pad cleanup to the autorun package; shutdown and restart were verified in the emulator. Physical hardware is not yet verified.

## 0.0.2.2

- Fix ArpeggiGator SHIFT menu visibility and state tracking across view transitions (Sample, SEQ, Pad FX, Sample Select, Mute, shortcuts).
- Forward SHIFT+B1..B3 buttons when outside 16 Levels to restore native sample functions (Loop Lock, Normalize).
- Maintain active 16 Levels during SHIFT+16 Levels TYPE shortcut and native SAMPLE presses.
- Restore native pad LEDs when leaving 16 Levels and restore ArpeggiGator state on re-entry.

## 0.0.2.1

- Add up to three octave-transposed notes to emulator audio patterns; all eight patterns include them in their ordering.
- Prevent SHIFT+pad shortcuts from changing the HOLD selection and retry transient project-tempo read failures.
- Verify all patterns with two additional notes before and after an emulator reboot; generated Note On and Note Off counts matched.
- Audio remains experimental and is disabled in the standard hardware package. Transport alignment, recording behaviour, pitch limits and screen-dependent pad lighting remain under investigation.

## 0.0.2.0

- Add an opt-in emulator audio build with native pad playback, pattern and rate selection, and HOLD.
- Record generated notes with SEQ RECORD and play them alongside live arpeggios.
- Allow the emulator audio build to persist on the existing autorun card.
- Audio is experimental and disabled in the standard hardware package. An unavailable sequence tempo prevents playback; transport phase and additional notes remain unfinished.

## 0.0.1.6

- Add an optional real-time MIDI interceptor to the vendored SDK; ordinary MIDI retains its existing path.
- Verify isolated note interception while the emulator UI lock is occupied.
- Generated audio remains experimental and is not enabled in the normal build.

## 0.0.1.5

- Preserve an isolated emulator-only private MIDI audio proof of concept.
- Document repeated note-on/off, voice-release, source isolation and 16 Levels pitch observations.
- Generated audio is not yet connected to the production arpeggiator.

## 0.0.1.4

- Add a host-tested playback state machine for held pads, note pairing, BPM and rate changes.
- Record emulator-only MIDI/audio and voice-release investigation results.
- Audio output is not yet connected; the new state machine emits commands only.

## 0.0.1.3

- Select the arpeggiator step rate with the DATA encoder, with a visible rate label.
- Support 1/4 through 1/64 including quarter, eighth, sixteenth and thirty-second triplets.
- Calculate scheduler step deadlines from BPM; audio playback remains unconnected.

## 0.0.1.2

- Add DATA-controlled HOLD for the visual preview, with green active pads and individual pad toggles.
- Improve the control labels and replace the animated note with two red beamed notes.
- Show a two-second vaporwave ArpeggiGator splash when the app starts.
- Generated note playback remains disabled; HOLD currently controls the visual preview.

## 0.0.1.1

- Redesign the animated gator with red headphones and moving water.
- Synchronize the running emulator's matching autorun card after builds, with a warning when synchronization fails.
- Generated note playback remains disabled.

## 0.0.1.0

- Start the existing gator animation while physical pads are held and return to the idle pose after the last pad is released.
- Track pad state independently of skipped SDK callbacks; keep generated note playback disabled.

## 0.0.1

- Keep the native Sample and 16 Levels views visible by default.
- Add SHIFT+B1 ARP toggle, SHIFT+B2 pattern selection and SHIFT+B3 additional-note label (+0 to +3, default +0).
- Draw the compact gator over the native page only while ARP is enabled.
- Load the firmware-guarded build from SD autorun at every boot while the card is inserted.
- Keep generated note playback disabled; this version is a GUI prototype.

## License note (staging annotation)

- ArpeggiGator itself is licensed under **GPL-3.0**, expressed as `GPL-3.0-only`; the full text is in `LICENSE` and is unchanged by this staging.
- The vendored upstream file `vendor/mpc-sample-sdk/LICENSE` is an **MIT** license belonging to the upstream SDK (Copyright (c) 2026 Jakub Kolcar). It is mentioned here for clarity and is **left unchanged**: this staging does not copy, edit or relicense that file.
