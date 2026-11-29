# ArpeggiGator - User Manual / GUI 0.1.1.3

**Version described:** `0.1.1.3` (DEV/card build; the full module list and the SHIFT+DATA engine library)
**UI baseline of the overlay:** tag `v0.0.6.0`, commit `b912eed1028c9b9c54a166b36433cd349e782be0`
**Current source:** branch `feature/0.1.1.3`, files `src/lib.rs`, `src/engine_browser.rs`, `src/splash.rs`, `src/playback.rs`, `src/v8/`
**DEV/card hash:** `4c5ab3d1272d02e67ffca714aaeddb171075bda2e89b59696c84314a829af064`
**Sources:** the 0.0.7.4 manual (kept as `USERS-MANUAL-0.0.7.4.md`, ARCHIVED), `docs/ROBOCZE-008/03-ZLECENIA/PIGULKA-0.1.1.3-20261129.md`, `STAGING/FAKTY-OD-0074.md`, KOMUNIKATY 340-392 and 404 (in particular KOM 325, 357, 358, 360, 362, 389, 391, 392, 404), and the source files listed above.
**Purpose:** a user manual. AI test procedures remain in internal QA documentation only and are not part of this public version.
**Scope note:** section 4 (Modes) was carried over from the 0.0.7.4 manual in ASCII and has now been updated with all nine modules and fresh DEV LCD-only captures; the older 1200x650 screenshots remain on disk as archived files only. All unusual glyphs in this manual were replaced by ASCII equivalents.

---

> ### WARNING: Compatibility - read before you insert the card
>
> **TESTED / PROVEN:** the 0.0.7.x line was developed and tested in the virtual MPC Sample emulator (QA/DEV) and confirmed on physical AKAI MPC Sample hardware with **firmware 1.3.0.12** (guard `44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f`). Physical confirmation exists for **0.0.7.4** (DEV/QA emulators and physical hardware, `CHANGELOG.md`) and for **0.0.7.12**, accepted for use with the card after physical testing (`KOM 299`). The 0.0.7.x package ships a `native-audio` build targeted at firmware 1.3.0.12 with hook-signature verification. Emulator audio (`MPC_MOD_FEATURES=emulator-audio`) was used only in experimental phases; the release build uses native audio and is firmware-guarded.
>
> **INFERRED (0.1.1.3):** the author reported that this build "works decently" on the physical MPC (`KOM 396`). A single consolidated physical ACK for 0.1.1.3 is not recorded in the files (`KOM 391:67`), so this is an INFERRED field report, not a formal PROVEN hardware sign-off.
>
> **NOT TESTED:** **No other firmware version**, **no other MPC model**, and **no other operating system or environment** has been tested. A dedicated, consolidated physical acceptance test of 0.1.1.3 is not documented; compatibility outside the documented firmware 1.3.0.12 / MPC Sample combination is **unknown and unverified**.
>
> **BEFORE YOU INSERT THE CARD:** make a complete backup of your **entire original SD card** and **all your projects** to a computer. Verify the backup, then install. If the card already has an `autorun/` folder, back it up and remove it first - do not merge.
>
> This is **BETA software**, unofficial and provided **"AS IS"**, entirely at your own risk.

## 1. What ArpeggiGator is

A mod for **Akai MPC Sample 1.3.0.12** firmware. It adds nine selectable music engines (plus **Off**) on the device screen in **Sample + 16 Levels** mode. It does not change the native screen during everyday use - Sample and 16 Levels look normal until you hold SHIFT or enable an engine.

> ArpeggiGator is not affiliated with, endorsed by or supported by AKAI Professional.

### 1.1 Interface tree - the classic overlay

A heavily simplified model (kept from the 0.0.7.4 manual, glyphs converted to ASCII):

```
MPC Sample (firmware)
+-- SAMPLE screen
    +-- 16 LEVELS
        +-- [SHIFT held OR engine enabled] -> ArpeggiGator overlay
            +-- left: animation (a different "gator" for each mode)
            +-- top right: MODE + parameters + RATE + HOLD
            +-- bottom: B1 / B2 / B3 captions (only while SHIFT is held)
```

---

## 2. Option tree - keyboard shortcuts

All of the following work **only in 16 Levels** (exceptions: STOP and PLAY).

| Button | Without SHIFT | With SHIFT |
|---|---|---|
| **B1** (SCREEN 1) | - | **Change mode**: Off -> ARP -> MELODY -> MUTATOR -> ACCORDATOR -> ORBITATOR -> AUTOKRATOR -> ROTATOR -> T-REX -> BOMBARDINO -> Off |
| **B2** (SCREEN 2) | - | **Parameter 1** - depends on the mode (see the table below). In **Off** the B2 cell shows the version `v0.1.1.3` |
| **B3** (SCREEN 3) | - | **Parameter 2** - depends on the mode; **CANCEL** while the ENGINE LIBRARY menu is open (see 2.1) |
| **DATA** (knob) | turn = **RATE**, press = **HOLD on/off** | press = **open the ENGINE LIBRARY**, turn = **browse**, press = **select** |
| **16 LEVELS** | enter/exit the view (only on the Sample screen) | does not exit the view |
| **PAD 1...16** | feeds notes into the engine | firmware shortcut, not a note |
| **STOP** | single press = native behaviour; **double press within <=650 ms** = full ArpeggiGator reset | - |
| **PLAY** | the mod only reads the firmware transport state; it has no PLAY handler of its own | - |
| **B3 / CANCEL (ENGINE LIBRARY open)** | - | B3 (SCREEN 3) closes the ENGINE LIBRARY menu without changing the engine or parameter. ESC is not defined; B3 is the documented CANCEL control. |

**Key rule for input:** send SHIFT and B\* as **separate** events (press/release), never in a single packet - otherwise the firmware may lose the SHIFT state and the step becomes invalid. Take the screenshot **while holding**, not after release.

### 2.1 Interface tree - the SHIFT+DATA engine library

Hold SHIFT in 16 Levels and press DATA to open the ENGINE LIBRARY. Browsing is **audition-safe**: the running engine and the audio do not change until DATA confirms the choice. The cursor is shown as `<cursor>/9`, i.e. `0/9...9/9`.

```
16 LEVELS (Sample screen)
+-- SHIFT + DATA (press knob) -> ENGINE LIBRARY menu
    +-- left stage: title "ENGINE LIBRARY", index "<cursor>/9"
    |   +-- 0/9  OFF               - Back to classic 16 levels
    |   +-- 1/9  ARPEGGIATOR       - Classic gator arpeggiator
    |   +-- 2/9  MELODY            - A phrase from one pad
    |   +-- 3/9  MUTATOR           - Evolving variations
    |   +-- 4/9  ACCORDATOR        - Jean-Michel Gator chords
    |   +-- 5/9  ORBITATOR         - Granular accelerator
    |   +-- 6/9  AUTOKRATOR        - Euclidean E(k,n) imperium
    |   +-- 7/9  ROTATOR           - Cosmic phase & stutter orbit
    |   +-- 8/9  T-REX MODE        - Predator chase accelerando
    |   +-- 9/9  BOMBARDINO        - Bombardino Aligatorro Bengero
    +-- turn DATA = BROWSE (cursor moves; no engine or audio change)
    +-- press DATA = SELECT (apply the highlighted module, close the menu)
    +-- press B3 = CANCEL (close the menu, no switch)
    +-- footer: "TURN DATA: BROWSE" / "DATA: SELECT   B3: CANCEL"
    +-- right panel stays visible: MODE + parameters + RATE + HOLD + "SHIFT + DATA: MENU"
```

The menu covers only the left animation stage; the right information panel, including the RATE/HOLD lower card, is not covered. While the menu is open, SHIFT+B1 and SHIFT+B2 are swallowed so they cannot change the running engine underneath. Leaving 16 Levels or a double-STOP/reset dismisses the menu.

---

## 3. B2 / B3 parameter table for each mode

| Mode | B2 - parameter 1 | B3 - parameter 2 |
|---|---|---|
| **ARP** | Pattern: `UP -> DOWN -> UP/DOWN -> DOWN/UP -> CONVERGE -> DIVERGE -> RANDOM -> PLAYED` | Additional octaves: `+0 -> +1 -> +2 -> +3` (copies of the lowest pad) |
| **MELODY** | Phrase length: `2BAR -> 4BAR -> 8BAR -> 16BAR` (32/64/128/256 steps) | Preset phrase: `MEL1 ... MEL9` |
| **MUTATOR** | Mutation intensity: `SUBTLE -> WILD -> CHAOS` | **Freeze**: `FRZ OFF <-> FRZ ON` |
| **ACCORDATOR** | Chord mood: `WARM -> SAD -> SPACE -> CINEMA` | Style: `STRUM -> PULSE -> WAVE` |
| **ORBITATOR** | Atmosphere: `AMBIENT -> SPACE -> DARK -> RHYTHM` | Dynamics: `CALM -> FLOW -> WILD` (wandering radius of 7/14/24 semitones) |
| **AUTOKRATOR** | Euclidean pattern: `E(5/3) -> E(7/5) -> E(3/2) -> E(9/4)` | Feel: `STRAIGHT -> ROT 1 -> ROT 2 -> SWING` |
| **ROTATOR** | Orbit: `PHASE -> STUTTER -> REPEAT -> ORBIT` | Depth: `SHALLOW -> MEDIUM -> DEEP -> CHAOS` |
| **T-REX** | Chase: `STALK -> HUNT -> CHASE -> FRENZY` | Danger: `LOW -> MED -> HIGH -> EXTREME` (audible immediately) |
| **BOMBARDINO** | Density / phrase: `TAXI -> CLIMB -> CRUISE -> AFTERBR` | Melody: `GLIDE -> BANK -> LOOP -> PULLUP` |
| **OFF** | B2 cell shows `v0.1.1.3` (the version, CASE 4) | empty |

The right panel uses the full mode names: `MODE: ARPEGGIATOR`, `MODE: MELODY`, `MODE: MUTATOR`, `MODE: ACCORDATOR`, `MODE: ORBITATOR`, `MODE: AUTOKRATOR`, `MODE: ROTATOR`, `MODE: T-REX`, `MODE: BOMBARDINO`, `MODE: OFF`, plus the parameter line and `RATE`. In v0.0.6.0 MUTATOR, `FRZ` appeared **twice** (in the B3 caption and in the panel) - a known, test-confirmed quirk; the 0.0.7.2 label change simplifies it to `SUBTLE FRZ:OFF`.

BOMBARDINO plays fixed MELODY 2 phrases with no mutation. With HOLD it freezes the animation. Its four density steps use the step masks 4/16 (TAXI), 8/16 (CLIMB), 12/16 (CRUISE) and 16/16 (AFTERBR); TAXI plays on steps 0/4/8/12.

---

## 4. Modes - description and LCD screenshots

All nine images in this section are fresh **DEV captures** of build `0.1.1.3` (KOM 405): LCD-only crops, 160x136 pixels each, taken from the DEV panel as 320x240 full frames and cut with `sips -c 136 160 --cropOffset 50 16 FULL.png --out OUT.png` (LCD area x=16, y=50, w=160, h=136, per `src/splash.rs:634,420`). The heartbeat confirmed `mode=1` ... `mode=9` for modules 1..9. Every crop has a matching 320x240 full frame `screens/full_<slug>_0113.png`; commands, hashes, dimensions and the request log are in `OUT-CAPTURE-DEV.md`. The older 10 screenshots (1200x650) and the earlier LCD crops stay on disk as archived files and are NOT used as current LCD views here.

### 4.1 ARP - Arpeggiates held pads in the selected pattern and octave spread, ignoring empty hands.

Source: `wt-v0113/src/arp.rs:241-263`. `MODE: ARP`, pattern and `+N`. The arpeggiator replays the pads held in its buffer in the order selected by B2: `UP -> DOWN -> UP/DOWN -> DOWN/UP -> CONVERGE -> DIVERGE -> RANDOM -> PLAYED`. B3 adds `+0 -> +1 -> +2 -> +3` copies of the lowest pad. With HOLD on, tapping a pad toggles that pad bit (XOR) instead of replacing the whole buffer. The green gator animates over the pad-pattern background.

![ARP LCD 0.1.1.3, DEV capture](screens/lcd_arp_0113.png)

LCD capture: 160x136, cropped from `screens/full_arp_0113.png` (320x240, DEV, mode=1; proof in `OUT-CAPTURE-DEV.md`).

### 4.2 MELODY - Plays a fixed phrase from one root pad with bar-length/variant step offsets and rests.

Source: `wt-v0113/src/melody.rs:905-920`. `MODE: MELODY`, `2BAR...16BAR`, `MEL1...MEL9`. A single pad becomes a ready-made melodic phrase of 32, 64, 128 or 256 steps, with one of nine presets selecting the phrase. The voice is monophonic: a newly tapped pad steals the voice and re-pitches the phrase.

![MELODY LCD 0.1.1.3, DEV capture](screens/lcd_melody_0113.png)

LCD capture: 160x136, cropped from `screens/full_melody_0113.png` (320x240, DEV, mode=2; proof in `OUT-CAPTURE-DEV.md`).

### 4.3 MUTATOR - Mutates a held-pad phrase by intensity and optional freeze, changing the notes over time.

Source: `wt-v0113/src/mutator.rs:235,355`. `MODE: MUTATOR`, intensity `SUBTLE/WILD/CHAOS` and `FRZ ON/OFF`. The note buffer is mutated once per complete pass of the phrase, so the loop evolves in discrete steps. B3 **Freeze** locks the current variant: later loops play identically until freeze is switched off. The freeze state is shown in the B3 caption and in the mod panel.

![MUTATOR LCD 0.1.1.3, DEV capture](screens/lcd_mutator_0113.png)

LCD capture: 160x136, cropped from `screens/full_mutator_0113.png` (320x240, DEV, mode=3; proof in `OUT-CAPTURE-DEV.md`).

### 4.4 ACCORDATOR - Generates chord voicings from fixed interval tables with mood and voicing-style controls.

Source: `wt-v0113/src/acordator.rs:44,167`. `MODE: ACCORD`, mood `WARM/SAD/SPACE/CINEMA` and style `STRUM/PULSE/WAVE`. Chord intervals are chosen by the mood; the style controls how each chord is articulated. Switching mood or style changes harmony and phrasing without restarting the engine.

![ACCORDATOR LCD 0.1.1.3, DEV capture](screens/lcd_accordator_0113.png)

LCD capture: 160x136, cropped from `screens/full_accordator_0113.png` (320x240, DEV, mode=4; proof in `OUT-CAPTURE-DEV.md`).

### 4.5 ORBITATOR - Granular accelerator: builds scale-based pitch clouds with atmosphere/dynamics shaping.

Source: `wt-v0113/src/orbitator.rs:44,204`. `MODE: ORBIT`, atmosphere `AMBIENT/SPACE/DARK/RHYTHM` and dynamics `CALM/FLOW/WILD`. Notes wander across the scale while the atmosphere shapes the sound; the dynamics set the wandering radius to 7, 14 or 24 semitones.

Note (PROVEN cross-check): "Granular accelerator" is the ENGINE LIBRARY UI label (`wt-v0113/src/engine_browser.rs:39`, asserted at `:286-288`; fafi's label at `docs/ROBOCZE-008/04-HANDOFF/ROJ-0096/E06.md:15` and `E15.md:27`), not a separate granular engine: `grep -i granular wt-v0113/src` finds no granular DSP engine.

![ORBITATOR LCD 0.1.1.3, DEV capture](screens/lcd_orbitator_0113.png)

LCD capture: 160x136, cropped from `screens/full_orbitator_0113.png` (320x240, DEV, mode=5; proof in `OUT-CAPTURE-DEV.md`).

### 4.6 AUTOKRATOR - Layers two Euclidean voices with rotation and swing for patterned polyrhythm.

Source: `wt-v0113/src/v8/autokrator.rs:49-59,112,242`. `MODE: AUTOKRATOR`. Two Euclidean layers run together: voice A plays `(5,16)/(3,8)`, `(7,16)/(5,12)`, `(3,8)/(2,5)` or `(9,16)/(4,7)` steps and voice B is transposed +12 semitones. B2 PATTERN cycles `E(5/3) -> E(7/5) -> E(3/2) -> E(9/4)`; B3 FEEL cycles `STRAIGHT -> ROT 1 -> ROT 2 -> SWING`. Entering the mode resets both parameters to index 0; B2/B3 changes reach both audio engines and add no extra note.

![AUTOKRATOR LCD 0.1.1.3, DEV capture](screens/lcd_autokrator_0113.png)

LCD capture: 160x136, cropped from `screens/full_autokrator_0113.png` (320x240, DEV, mode=6; proof in `OUT-CAPTURE-DEV.md`).

### 4.7 ROTATOR - Runs phase, stutter, repeat or orbit grooves with depth-controlled pitch bounce.

Source: `wt-v0113/src/v8/rotator.rs:235,338-344`. `MODE: ROTATOR`. B2 ORBIT cycles `PHASE -> STUTTER -> REPEAT -> ORBIT` and changes the orbit motion, speed and direction; B3 DEPTH cycles `SHALLOW -> MEDIUM -> DEEP -> CHAOS` and changes only the depth. Both controls keep the phrase position, so no step is dropped and the phrase never restarts. The old `depth_cue` is withdrawn.

![ROTATOR LCD 0.1.1.3, DEV capture](screens/lcd_rotator_0113.png)

LCD capture: 160x136, cropped from `screens/full_rotator_0113.png` (320x240, DEV, mode=7; proof in `OUT-CAPTURE-DEV.md`).

### 4.8 T-REX - Accelerating stomp/chomp sequencer whose danger level adds pitch offsets and panic ratchets.

Source: `wt-v0113/src/v8/trex.rs:140,310,336-352`. `MODE: T-REX`. B2 CHASE cycles `STALK -> HUNT -> CHASE -> FRENZY` with base intervals of 12/8/4/2 steps and acceleration 0/1/2/3, so the predator closes in. B3 DANGER cycles `LOW -> MED -> HIGH -> EXTREME` with pitch offsets -12/0/+7/+19 semitones; the change is audible on the next note without restarting the phrase or adding notes (CASE 3). The rotator `depth_cue` does not apply here.

![T-REX LCD 0.1.1.3, DEV capture](screens/lcd_trex_0113.png)

LCD capture: 160x136, cropped from `screens/full_trex_0113.png` (320x240, DEV, mode=8; proof in `OUT-CAPTURE-DEV.md`).

### 4.9 BOMBARDINO - One-sample 16-step groove with density masks and four fixed pitch phrases; B3 now audible in TAXI.

Source: `wt-v0113/src/v8/bombardino.rs:19,46,96-110`; `docs/KOMUNIKATY/390:12-14`. `MODE: BOMBARDINO`, module 9. One sample drives a large alligator mouth at 45 degrees, four-phase propellers every 60 ms, a 40 ms vortex of seven rectangles, smoke and bomb cartoons; HOLD freezes the animation. B2 DENSITY cycles `TAXI -> CLIMB -> CRUISE -> AFTERBR` with 16-step masks 4/16 (steps 0/4/8/12), 8/16, 12/16 and 16/16; B3 MELODY cycles `GLIDE -> BANK -> LOOP -> PULLUP` with semitone offsets `[0]*16`, `[3,0,3,0]x4`, `[5,2,5,2]x4` and `[7,5,7,5]x4`. Defaults are TAXI and GLIDE; the module plays fixed MELODY 2 phrases with no mutation.

![BOMBARDINO LCD 0.1.1.3, DEV capture](screens/lcd_bombardino_0113.png)

LCD capture: 160x136, cropped from `screens/full_bombardino_0113.png` (320x240, DEV, mode=9; proof in `OUT-CAPTURE-DEV.md`).

---

## 5. Operation - step-by-step procedures

### 5.1 Enabling the mod
1. Go to the **Sample** screen.
2. Press **16 LEVELS**.
3. Hold **SHIFT** - the softkey captions and the overlay appear. In **Off** the B2 caption shows `v0.1.1.3`; the right panel shows the hint `SHIFT + DATA: MENU`.
4. **SHIFT + B1** -> choose a mode. **SHIFT + B2/B3** -> parameters. **SHIFT + DATA** -> the ENGINE LIBRARY (see 2.1).

### 5.2 Choosing a module with the ENGINE LIBRARY
1. In 16 Levels, hold SHIFT and press **DATA** - the ENGINE LIBRARY opens on the current module.
2. Turn **DATA** to move the cursor `0/9...9/9`. The engine and audio stay unchanged while browsing.
3. Press **DATA** to select (apply and close) or **B3** to cancel. B3 (SCREEN 3) closes the ENGINE LIBRARY menu without changing the engine or parameter. ESC is not defined; B3 is the documented CANCEL control.

### 5.3 HOLD and notes
- Press **DATA** (HOLD: ON).
- In melodic/generative modes, tap a pad - it becomes a latch (green). A new pad takes over the voice.
- In ARP, HOLD XORs the bits: tapping the same pad turns it off.
- Pressing DATA again clears the latches and turns HOLD off.

### 5.4 Freeze (MUTATOR only)
Set MUTATOR mode, hold SHIFT and press B3 (`FRZ ON`). The sequence stops mutating. Press SHIFT+B3 again -> `FRZ OFF`.

### 5.5 Swapping samples during playback
1. Set MELODY, enable HOLD and the sequence.
2. Leave 16 Levels for the **Sample** screen. Music **does not stop** (`BACKGROUND_PLAYBACK_ACTIVE`).
3. Tap pads on the sample screen - you change **one sample for the whole sequence** (for all notes).
4. Return to 16 Levels - the sequence keeps playing with the new sample.

A voice already sounding is not retuned; the change applies to subsequent notes.

Note: the mechanics are unchanged (PROVEN from the source) - `wt-v0113/src/lib.rs:372-376` keeps the engine active while a voice holds or the transport plays, and `wt-v0113/src/native_audio.rs:292-304,301,751-755` redirects a Sample-screen pad strike to the active sample/note for subsequent notes only. Returning to 16 Levels does not interrupt the sequence (PROVEN). No dedicated physical swap test of this exact 0.1.1.3 build is recorded; the only physical feedback is the author's general "works decently" report (KOM 396), classified as INFERRED in the compatibility note above. The old "test-confirmed" header was carried over from 0.0.7.4.

### 5.6 STOP
- Single STOP = native behaviour.
- **Double STOP within 650 ms** = full reset: Off, clear the engines, HOLD, the active sample and the LED indicators; the ENGINE LIBRARY is also dismissed.

---

## 6. Download

Three versions are listed here: **0.1.1.3** (latest / default), **0.0.7.12** (stable) and **0.0.7.4** (legacy). Each version has exactly two artifacts: the SD-card ZIP (unzip and copy `autorun/` to the card) and a separate emulator / QA-DEV `.so`, which is not an SD-card package. Releases and tags `v0.1.1.3` and `v0.0.7.12` are **planned** and do not exist at staging time; no HTTP 200 or availability is claimed for them. The `v0.0.7.4` links are documented as published, but their HTTP status was not re-verified in this review. At the time of writing no public download URL is asserted for 0.1.1.3; verify any package before inserting the card.

| Version | Role | Artifact | SHA-256 |
|:--|:--|:--|:--|
| 0.1.1.3 | latest / default | `arpeggigator-v0.1.1.3.zip` | `17e24806703a44ebf01475ade039b46fcc6bdc16f25d91a99555e54069b85bfb` |
| 0.1.1.3 | latest / default | `arpeggigator-v0.1.1.3-lab.so` | `4c5ab3d1272d02e67ffca714aaeddb171075bda2e89b59696c84314a829af064` |
| 0.0.7.12 | stable | `arpeggigator-v0.0.7.12.zip` | `f43bd10631b4e926138eb3d19819fdaa83b1f97cdf480af027ee83e4b6a56e9f` |
| 0.0.7.12 | stable | `arpeggigator-v0.0.7.12-lab.so` | `054a1a7fdc8bda7e325a34d610bec3d703e6a54fed1695fda58a0d5ffe7f204c` |
| 0.0.7.4 | legacy | `arpeggigator-v0.0.7.4.zip` | `dea08ff69b0db23a0f79e053d40f8acede78801139e5f102cd41464ab7119c97` |
| 0.0.7.4 | legacy | `arpeggigator-v0.0.7.4-lab.so` | `60b1cbed5a74def68873fb6ef898946e66619a9ad8198aaf9d9da458375f50ad` |

Verification (`KOM 397`): 0.1.1.3 = `201 passed / 0 failed` and 0.0.7.12 = `116 passed / 0 failed`, both with `--no-default-features --lib` and with `--features native-audio --lib`. The DEV/card hash `4c5ab3d1272d02e67ffca714aaeddb171075bda2e89b59696c84314a829af064` is identical to the 0.1.1.3 `.so` (`KOM 392`). The 0.0.7.4 legacy artifacts and their hashes are also listed in the archived manual `USERS-MANUAL-0.0.7.4.md`; they are unchanged.

---

UI description was carried over from v0.0.6.0 (labels updated in 0.0.7.2). Section 4 (Modes) now uses nine fresh LCD-only 160x136 captures cropped from 320x240 DEV frames of build 0.1.1.3, one per module; see `OUT-CAPTURE-DEV.md` for commands, heartbeat values, hashes and dimensions.

## Contact

Questions, bug reports or feedback: **ArpeggiGator@proton.me**
