# ArpeggiGator - User Manual v0.1.2.1

**Version described:** `v0.1.2.1` (latest / default — universal dual-firmware `native-audio` release for **AKAI MPC Sample 1.4.0.8 and 1.3.0.12**)
**Cargo manifest version:** `0.0.7-4` (`Cargo.toml` / `Cargo.lock` unchanged); UI `VERSION_LABEL` = `v0.1.2.1`
**Release assets & SHA-256:**
- `arpeggigator-v0.1.2.1.zip` (`356,598` bytes, 8 entries): `8dc93dbb8f487ce78c47e887f5c94a6d733781a03bd53927da1bc063201e31cc`
- `arpeggigator-v0.1.2.1-lab.so` (`677,512` bytes, emulator / QA-DEV only): `772910c98267d16c10a94602107585fdda245e8d6cd677e31788f59c21fd69cc`

**[Project website](https://oscillune.github.io/ArpeggiGator/)** · **[Web version of this manual](https://oscillune.github.io/ArpeggiGator/user-manual.html)**

**New here?** [How to launch ArpeggiGator](#how-to-launch-arpeggigator) (three short GIFs).

**Archived manual:** [`USERS-MANUAL-0.1.1.3.md`](USERS-MANUAL-0.1.1.3.md) (previous **1.3.0.12-only** build; retained for historical reference).
**Active releases supported by documentation:** `v0.1.2.1` (latest / default, `1.4.0.8 + 1.3.0.12`), `v0.1.1.3` (previous, `1.3.0.12 only`), `v0.0.7.12` (stable, `1.3.0.12 only`).

---

> ### WARNING: Compatibility - read before you insert the card
>
> <strong style="color:#dc2626">NEW! Now works on BOTH AKAI MPC Sample firmware 1.4 (1.4.0.8) and 1.3 (1.3.0.12) in one universal package!</strong>
>
> **TESTED / PROVEN (`v0.1.2.1`):** Developed and verified (`205/205` unit tests via `cargo test --all-targets --locked`, `114+1` SDK tests, `20/20` `scripts/verify-v070.py` package checks) across BOTH virtual MPC Sample QA emulators on **firmware 1.4.0.8** (guard `2b1ce171e951c90bf08cf375d7db9065f1782745b07a436bb2d22fdaabba0af0`) and **firmware 1.3.0.12** (guard `44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f`) — `130x` automated QA runs, `30 fps` LCD animation, native audio and `5 min` stability — AND confirmed working on physical AKAI MPC Sample hardware. Ships as a single `native-audio` universal binary with runtime firmware detection, `autorun/pads-off.sh` (`a27f155b45a7c7cfeddf37f7e1c37afe0c9244f32b75d71b526e1a41bb3046f9`), recomputed `autorun/autorun.check` (`d203f4f619dc2ad2a1f6fed8a39fe9c5dcc15e1ea4703b838cd91cd307e546dc`), temporary `/run` placement and systemd `ExecStopPost=-/run/arpeggigator-pads-off.sh`.
>
> **TESTED (`v0.1.1.3` and `v0.0.7.12`):** **1.3.0.12 only** (`201/201` unit tests for `v0.1.1.3`; `116/116` unit tests for `v0.0.7.12`). On `v0.1.1.3`, physical confirmation was an INFERRED field report rather than a dual-firmware verification; upgrade to `v0.1.2.1`.
>
> **NOT TESTED:** **No other firmware version** besides `1.4.0.8` and `1.3.0.12`, **no other MPC model**, and **no other operating system or environment** has been tested. Compatibility outside the documented `1.4.0.8` / `1.3.0.12` + MPC Sample combination is **unknown and unverified**.
>
> **BEFORE YOU INSERT THE CARD:** make a complete backup of your **entire original SD card** and **all your projects** (keeping `MPC-Sample/` safe) to a computer. Verify the backup, then install. If the card already has `autorun/` or a root `autorun.sh`, back them up and remove them first — never merge.
>
> This is **BETA software**, unofficial and provided **"AS IS"**, entirely at your own risk (`GPL-3.0-only`).

---

## 0. SD-Card Installation & 1.4.0.8 Developer Mode Setup

### Safety contract (`PROVEN`)
- Both `autorun/autorun.sh` (firmware `1.3.0.12`) and root `autorun.sh` (firmware `1.4.0.8`) verify the stock `/usr/bin/MPC Sample` SHA-256 first (`44507c...` or `2b1ce1...`) and exit cleanly if unrecognized.
- Scripts copy `arpeggigator.so` and `pads-off.sh` only into volatile `/run`, write a temporary `/run/systemd/system/ac50.service.d/` drop-in with `ExecStopPost=-/run/arpeggigator-pads-off.sh`, and reload/restart `ac50` idempotently.
- **No writes occur** to `/etc`, `/data`, `/content`, `/factory`, `/usr` or `/opt`, and no persistent mount/remount is used. Power cycling without the card restores stock MPC Sample behaviour.

### Steps
1. **Back up your entire original SD card and projects** to your computer. Do **not** delete your `MPC-Sample/` folder.
2. Back up and remove any old `autorun/` folder or root `autorun.sh` from the SD card (do not merge multiple mods).
3. Download **`arpeggigator-v0.1.2.1.zip`** and verify its SHA-256 (`shasum -a 256 arpeggigator-v0.1.2.1.zip` -> `8dc93dbb8f487ce78c47e887f5c94a6d733781a03bd53927da1bc063201e31cc`).
   - Do **not** put `arpeggigator-v0.1.2.1-lab.so` onto the SD card; `.so` is for emulator / QA-DEV only.
4. **Extract ALL 8 entries from the ZIP directly to the ROOT of the SD card:**
   - `autorun/arpeggigator.so`
   - `autorun/autorun.sh`
   - `autorun/autorun.json`
   - `autorun/autorun.check`
   - `autorun/pads-off.sh`
   - `autorun.sh` (required at the SD card root for `1.4.0.8` Developer Mode!)
   - `HANDOFF-BEFORE-CARD-INSERT-0.1.2.1.md`
5. Safely eject the SD card, insert it into the MPC Sample, and power on.
6. **If running firmware `1.4.0.8`:**
   - Open **MIDI Config** (`SHIFT + PAD 8`).
   - Go to **Dev Enhancements (Beta)**.
   - Set **Developer Mode** to **ON** (`Custom Plug-In Support` may stay **Off**).
   - Perform a **full reboot** of the unit with the SD card inserted.
   - When prompted whether to run `autorun.sh`, press **Yes**.
7. **If running firmware `1.3.0.12`:**
   - `autorun/autorun.sh` executes automatically during boot with no extra Developer Mode toggle needed.
8. Open **Sample -> 16 Levels** and hold **SHIFT** to confirm `v0.1.2.1` on **B2** and `FW 1.3.0.12` or `FW 1.4.0.8` on **B3**.

### How to launch ArpeggiGator

1. **Open ArpeggiGator:** after installing, press **SAMPLE**, then **16 LEVELS**. **Hold SHIFT** to reveal the ArpeggiGator controls above the waveform.
2. **Orbitator via DATA:** while holding **SHIFT**, press the **DATA knob** to open Engine Library. Release SHIFT, turn DATA to **ORBITATOR (5/9)**, then press DATA to select.
3. **Bombardino via B1:** with the library closed, keep **SHIFT** held and tap **B1** (the left button above the screen) to cycle engines. Starting from **OFF**, tap B1 **nine times** to reach **BOMBARDINO**. Release SHIFT and play a pad.

The first GIF shows the **1.4.0.8** Developer Mode and autorun prompts. On **1.3.0.12**, the SD-card autorun loads at boot without Developer Mode. The two engine shortcuts are the same.

<p align="center">
<a href="assets/quick-start/01-developer-mode-autorun.gif"><img src="assets/quick-start/01-developer-mode-autorun.gif" alt="Developer Mode and autorun (firmware 1.4.0.8)" width="49%"></a>
<a href="assets/quick-start/02-orbitator-data.gif"><img src="assets/quick-start/02-orbitator-data.gif" alt="Orbitator using SHIFT and the DATA knob on the MPC Sample" width="49%"></a>
</p>

<p align="center">
<a href="assets/quick-start/03-bombardino-shift-b1.gif"><img src="assets/quick-start/03-bombardino-shift-b1.gif" alt="Bombardino using SHIFT and the left screen button, B1, on the MPC Sample" width="99%"></a>
</p>

*Recorded in the MPC Sample emulator. Full-panel artwork: Virtual MPC Sample by orrpunk-art ([MIT license](assets/quick-start/LICENSE-virtual-mpc-sample.txt)).*

---

## 1. What ArpeggiGator is

A dual-firmware mod for **Akai MPC Sample 1.4.0.8 and 1.3.0.12** firmware. It adds nine selectable music engines (plus **Off**) inside **Sample + 16 Levels** without changing the everyday native screen while **Off** and **SHIFT** is released.

> ArpeggiGator is not affiliated with, endorsed by or supported by AKAI Professional.

### 1.1 Interface tree

```
MPC Sample (firmware 1.4.0.8 / 1.3.0.12)
+-- SAMPLE screen
    +-- 16 LEVELS
        +-- [SHIFT held OR engine enabled] -> ArpeggiGator overlay
            +-- left: animation (a different gator for each mode)
            +-- top right: MODE + parameters + RATE + HOLD
            +-- bottom: B1 / B2 / B3 captions (only while SHIFT is held; Off shows v0.1.2.1 + FW 1.3.0.12 / FW 1.4.0.8)
```

---

## 2. Option tree - keyboard shortcuts

All of the following work **only in 16 Levels** (exceptions: STOP, PLAY and `SHIFT + PAD 8` MIDI Config on 1.4.x).

| Button | Without SHIFT | With SHIFT |
|---|---|---|
| **B1** (SCREEN 1) | - | **Change mode**: Off -> ARPEGGIATOR -> MELODY -> MUTATOR -> ACCORDATOR -> ORBITATOR -> AUTOKRATOR -> ROTATOR -> T-REX -> BOMBARDINO -> Off |
| **B2** (SCREEN 2) | - | **Parameter 1** - depends on the mode; in **Off** shows `v0.1.2.1` |
| **B3** (SCREEN 3) | - | **Parameter 2** - depends on the mode; in **Off** shows `FW 1.3.0.12` or `FW 1.4.0.8`; **CANCEL** while ENGINE LIBRARY is open |
| **DATA** (knob) | turn = **RATE**, press = **HOLD on/off** | press = **open the ENGINE LIBRARY**, turn = **browse**, press = **select** |
| **16 LEVELS** | enter/exit the view (only on Sample screen) | does not exit the view |
| **PAD 1...16** | notes for the active engine | firmware shortcut (`PAD 8` = MIDI Config on 1.4.x), not a note |
| **STOP** | single press = native behaviour; **double press within <=650 ms** = full reset | - |
| **PLAY** | native transport (read-only by the mod) | - |

### 2.1 ENGINE LIBRARY menu (SHIFT + DATA)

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

Browsing is audition-safe: engine and audio do not change until pressing **DATA**. Leaving 16 Levels or double-STOP dismisses the menu cleanly.

---

## 3. B2 / B3 parameter table

| Mode | B2 - parameter 1 | B3 - parameter 2 |
|---|---|---|
| **ARPEGGIATOR** | Pattern: `UP -> DOWN -> UP/DOWN -> DOWN/UP -> CONVERGE -> DIVERGE -> RANDOM -> PLAYED` | Additional octaves: `+0 -> +1 -> +2 -> +3` |
| **MELODY** | Phrase length: `2BAR -> 4BAR -> 8BAR -> 16BAR` (32/64/128/256 steps) | Preset phrase: `MEL1 ... MEL9` |
| **MUTATOR** | Mutation intensity: `SUBTLE -> WILD -> CHAOS` | Freeze: `FRZ OFF <-> FRZ ON` |
| **ACCORDATOR** | Chord mood: `WARM -> SAD -> SPACE -> CINEMA` | Style: `STRUM -> PULSE -> WAVE` |
| **ORBITATOR** | Atmosphere: `AMBIENT -> SPACE -> DARK -> RHYTHM` | Dynamics: `CALM -> FLOW -> WILD` (7/14/24 semitones) |
| **AUTOKRATOR** | Euclidean pattern: `E(5/3) -> E(7/5) -> E(3/2) -> E(9/4)` | Feel: `STRAIGHT -> ROT 1 -> ROT 2 -> SWING` |
| **ROTATOR** | Orbit: `PHASE -> STUTTER -> REPEAT -> ORBIT` | Depth: `SHALLOW -> MEDIUM -> DEEP -> CHAOS` |
| **T-REX** | Chase: `STALK -> HUNT -> CHASE -> FRENZY` | Danger: `LOW -> MED -> HIGH -> EXTREME` (audible immediately) |
| **BOMBARDINO** | Density: `TAXI -> CLIMB -> CRUISE -> AFTERBR` | Melody: `GLIDE -> BANK -> LOOP -> PULLUP` |
| **OFF** | B2 cell shows `v0.1.2.1` | B3 cell shows `FW 1.3.0.12` or `FW 1.4.0.8` |

---

## 4. Dual-Firmware QA Captures & Engine Reference

### Dual-firmware captures (`v0.1.2.1`)

- FW 1.3.0.12 SHIFT readout: `screens/qa13-v0.1.2.1-shift-fw13.png`
- FW 1.4.0.8 SHIFT readout: `screens/qa14-v0.1.2.1-shift-fw14.png`
- FW 1.3.0.12 / 1.4.0.8 post-stress Trim check: `screens/qa13-v0.1.2.1-post-stress-trim.png`, `screens/qa14-v0.1.2.1-post-stress-trim.png`

### Modes summary

1. **ARPEGGIATOR** (`screens/lcd_arp_0113.png`) — arpeggiates held pads in selected pattern with `+0...+3` octave spread; HOLD XORs pad latches.
2. **MELODY** (`screens/lcd_melody_0113.png`) — monophonic preset phrase generator (`2BAR...16BAR`, `MEL1...MEL9`) re-pitched per tapped pad.
3. **MUTATOR** (`screens/lcd_mutator_0113.png`) — evolves held phrase on each full pass; B3 Freeze (`FRZ ON/OFF`) locks the loop.
4. **ACCORDATOR** (`screens/lcd_accordator_0113.png`, panel `MODE: ACCORD`) — chord voicings by mood and articulation style (`STRUM/PULSE/WAVE`).
5. **ORBITATOR** (`screens/lcd_orbitator_0113.png`, panel `MODE: ORBIT`) — generative scale wandering; CALM/FLOW/WILD sets radius (7/14/24 semitones).
6. **AUTOKRATOR** (`screens/lcd_autokrator_0113.png`) — dual Euclidean polyrhythm layers with rotation and swing.
7. **ROTATOR** (`screens/lcd_rotator_0113.png`) — phase, stutter, repeat and orbit grooves preserving phrase step alignment.
8. **T-REX** (`screens/lcd_trex_0113.png`) — accelerating chase patterns with immediate B3 danger pitch offsets (`-12/0/+7/+19`).
9. **BOMBARDINO** (`screens/lcd_bombardino_0113.png`) — one-sample 16-step groove with density masks (`4/16`, `8/16`, `12/16`, `16/16`) and fixed pitch phrases.

---

## 5. Operation procedures

1. **Swap samples live:** enable MELODY + HOLD -> go to Sample tab -> tap another pad (subsequent notes switch sample seamlessly) -> return to 16 Levels.
2. **Return cleanly to Trim / other screens:** native 16 Levels / Sample / Trim pad LEDs restore cleanly (`lighting::restore_pad_rgbs()`).
3. **Double STOP reset:** press **STOP** twice within 650 ms to stop active playback, turn pads off, clear HOLD, switch engine to Off, and close ENGINE LIBRARY.

---

## 6. Download

| Version | Status | Artifact | Size | SHA-256 |
|:--|:--|:--|:--|:--|
| **v0.1.2.1** | latest / default (`1.4.0.8` + `1.3.0.12`) | [`arpeggigator-v0.1.2.1.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.2.1/arpeggigator-v0.1.2.1.zip) | 356,598 B | `8dc93dbb8f487ce78c47e887f5c94a6d733781a03bd53927da1bc063201e31cc` |
| **v0.1.2.1** | latest / default (`1.4.0.8` + `1.3.0.12`) | [`arpeggigator-v0.1.2.1-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.2.1/arpeggigator-v0.1.2.1-lab.so) | 677,512 B | `772910c98267d16c10a94602107585fdda245e8d6cd677e31788f59c21fd69cc` |
| v0.1.1.3 | previous (`1.3.0.12` only) | [`arpeggigator-v0.1.1.3.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.1.3/arpeggigator-v0.1.1.3.zip) | 352,275 B | `5571902cc63d192ab8ea655c14be49d995465b7c5ebdc42686f95b49643e747d` |
| v0.1.1.3 | previous (`1.3.0.12` only) | [`arpeggigator-v0.1.1.3-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.1.3/arpeggigator-v0.1.1.3-lab.so) | 676,448 B | `4c5ab3d1272d02e67ffca714aaeddb171075bda2e89b59696c84314a829af064` |
| v0.0.7.12 | stable (`1.3.0.12` only) | [`arpeggigator-v0.0.7.12.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.12/arpeggigator-v0.0.7.12.zip) | 321,572 B | `c066f1214d4acd80473af7229d9a9030491a7461ca0e00f02957dd8395d98e2a` |
| v0.0.7.12 | stable (`1.3.0.12` only) | [`arpeggigator-v0.0.7.12-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.12/arpeggigator-v0.0.7.12-lab.so) | 611,232 B | `054a1a7fdc8bda7e325a34d610bec3d703e6a54fed1695fda58a0d5ffe7f204c` |

## License & Contact

- License: GNU GPL-3.0 (`GPL-3.0-only`, see [LICENSE](../LICENSE)); vendored `vendor/mpc-sample-sdk/LICENSE` remains MIT.
- Contact: **ArpeggiGator@proton.me**
