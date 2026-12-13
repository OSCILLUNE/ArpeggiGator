<div align="center">

<a href="https://oscillune.github.io/"><img src="docs/assets/oscillune-home.svg" alt="OSCILLUNE · Studio home" width="172" height="32"></a>

<a href="https://oscillune.github.io/ArpeggiGator/"><img src="assets/project-site.svg" alt="Open the ArpeggiGator project website" width="270" height="48"></a>

<a href="https://oscillune.github.io/ArpeggiGator/"><img src="assets/readme-user-banner.webp" alt="ArpeggiGator — original gator artwork in purple and gold" width="500"></a>

# ArpeggiGator 🐊

**Nine musical engines for the AKAI MPC Sample — all hidden inside 16 Levels.**

`ARPEGGIATOR` · `MELODY` · `MUTATOR` · `ACCORDATOR` · `ORBITATOR` · `AUTOKRATOR` · `ROTATOR` · `T-REX` · `BOMBARDINO`

<strong style="color:#dc2626">NEW! Now works on BOTH AKAI MPC Sample firmware 1.4 (1.4.0.8) and 1.3 (1.3.0.12) in one universal package!</strong>

**Latest / default: [v0.1.2.1](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.2.1)** — universal dual-firmware release (`1.4.0.8` + `1.3.0.12`), one `.zip` and one `.so`, `SHIFT+B3` firmware readout, `1.4` Developer Mode root `autorun.sh` + `1.3` `autorun/`, `pads-off` + `ExecStopPost` cleanup; `205/205` unit tests (`cargo test --all-targets --locked`), `114+1` SDK tests, `20/20` verifier checks, verified on QA emulators (`1.3` + `1.4`) and confirmed on physical MPC Sample hardware.

**Previous: [v0.1.1.3](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.1.3)** — nine-engine release with BOMBARDINO (**firmware 1.3.0.12 only**; `201/201` unit tests passed in both feature modes).

**Stable: [v0.0.7.12](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.12)** — verified 0.0.7.x build (**firmware 1.3.0.12 only**; `116/116` unit tests passed in both feature modes).

**[Project website](https://oscillune.github.io/ArpeggiGator/)** · **[User Manual (v0.1.2.1)](https://oscillune.github.io/ArpeggiGator/user-manual.html)** · **[Archived manual (v0.1.1.3)](https://github.com/OSCILLUNE/ArpeggiGator/blob/main/docs/USERS-MANUAL-0.1.1.3.md)**

❤️ SPONSOR: <a href="https://github.com/sponsors/OSCILLUNE"><img src="assets/github-red.svg" alt="GITHUB" width="62" height="16"></a> / <a href="https://ko-fi.com/arpeggigator"><img src="assets/kofi-red.svg" alt="KOFI" width="39" height="16"></a> ☕

**<span style="color:#2563eb">DOWNLOAD</span>** — see the [Download](#download) section: **v0.1.2.1** (latest / default), **v0.1.1.3** (previous, 1.3.0.12 only) and **v0.0.7.12** (stable, 1.3.0.12 only), each with an SD-card `.zip` and a separate emulator `.so`.

❤️ SPONSOR: <a href="https://github.com/sponsors/OSCILLUNE"><img src="assets/github-red.svg" alt="GITHUB" width="62" height="16"></a> / <a href="https://ko-fi.com/arpeggigator"><img src="assets/kofi-red.svg" alt="KOFI" width="39" height="16"></a> ☕

<!-- YT-WIDGET:START -->
**Latest videos — [OSCILLUNE on YouTube](https://www.youtube.com/@oscillune)**

<table><tr>
<td align="center"><a href="https://www.youtube.com/watch?v=QSxI6hL1ys0"><img src="https://i.ytimg.com/vi/QSxI6hL1ys0/hqdefault.jpg" alt="SampleTERM Mod Big Update: Admin Shell with SampleCHECK for AKAI MPC Sample" width="180"><br><sub>SampleTERM Mod Big Update: Admin Shell with SampleCHEC</sub></a></td>
<td align="center"><a href="https://www.youtube.com/watch?v=kOV4Y7mTm58"><img src="https://i.ytimg.com/vi/kOV4Y7mTm58/hqdefault.jpg" alt="I Let AI Use SampleTERM Mod on My AKAI MPC Sample to Show Its New Features!" width="180"><br><sub>I Let AI Use SampleTERM Mod on My AKAI MPC Sample to S</sub></a></td>
<td align="center"><a href="https://www.youtube.com/watch?v=0-H_8gRsyic"><img src="https://i.ytimg.com/vi/0-H_8gRsyic/hqdefault.jpg" alt="I Turned My MPC Sample Into a Linux Terminal using SampleTERM Firmware Mod!" width="180"><br><sub>I Turned My MPC Sample Into a Linux Terminal using Sam</sub></a></td>
</tr></table>
<!-- YT-WIDGET:END -->

## Also by OSCILLUNE: SampleTERM

<a href="https://github.com/OSCILLUNE/SampleTERM#readme"><img src="https://oscillune.github.io/SampleTERM/assets/sampleterm-banner.webp?v=wordmark" width="360" alt="SampleTERM by OSCILLUNE"></a>

A Linux terminal for the AKAI MPC Sample. Run Bash and type with the pads. SampleTERM requires firmware **1.4.0.8** with official Developer Mode.

[SampleTERM README ↗](https://github.com/OSCILLUNE/SampleTERM#readme) · [Project site and download ↗](https://oscillune.github.io/SampleTERM/)

</div>

[Installation](#installation) · [How to launch](#how-to-launch-arpeggigator) · [Interface](#interface-tree) · [Shortcuts](#shortcuts) · [Parameters](#parameters) · [Modes](#modes) · [Procedures](#procedures) · [Download](#download)

---

## ⚠️ BETA SOFTWARE — USE AT YOUR OWN RISK

> **ArpeggiGator is BETA software.** It is unofficial, experimental and provided **“AS IS”**, without warranties of any kind. You install and use it **entirely at your own risk**.
>
> Bugs or incompatibilities may cause crashes, unexpected behaviour, loss of work, damaged or corrupted project files, SD-card data loss, or other software or device problems. **Back up your entire original SD card (including any existing `autorun/` folder and root `autorun.sh`) and all your projects before installation.**
>
> **To the maximum extent permitted by applicable law, OSCILLUNE and the project's authors and contributors accept no liability for any loss, damage, data loss, device malfunction or other consequences arising from installing or using ArpeggiGator.** Nothing in this notice excludes rights or liabilities that cannot legally be excluded.

**This mod does not replace or flash the stock MPC Sample firmware.** It adds optional functionality within **16 Levels** while preserving the normal MPC workflow. However, that does not eliminate all risks of running experimental software.

---

## What it is

ArpeggiGator is an unofficial, performance-focused mod for **Akai MPC Sample** firmware **1.4.0.8** and **1.3.0.12**. Starting with **v0.1.2.1**, one universal dual-firmware build adds nine optional musical engines **inside the existing 16 Levels mode**. Play evolving arpeggios, melodies, chords or orbital patterns using your own samples, with hands-on controls for rate, patterns and HOLD.

**Your MPC stays your MPC.** At boot, the autorun script verifies the target firmware guard hash (`1.3.0.12` or `1.4.0.8`), copies `arpeggigator.so` and `pads-off.sh` into volatile `/run`, installs temporary `/run` systemd drop-ins including `ExecStopPost=-/run/arpeggigator-pads-off.sh`, and leaves `/etc`, `/data`, `/content`, `/factory`, `/usr`, `/opt` and flash firmware untouched. Removing the SD card and rebooting returns the unit to stock behaviour.

- **Nine engines:** classic patterns, melodic phrases, evolving mutations, expressive chords and generative ambient movement.
- **Universal dual-firmware support (`v0.1.2.1`):** one `.zip` and one `.so` target both `1.4.0.8` and `1.3.0.12` with `native-audio`, `WouldBlock` non-blocking input (`with_mod_input`, event `value != 0` filter, 25 ms pacing, `btn_to=0`, diagnostic ticks kept outside `on_paint`), and Trim / 16 Levels LED restoration.
- **Hands-on controls:** three soft keys (`B1`/`B2`/`B3`), the DATA encoder and your pads.
- **Original visuals:** a pixel gator and a different scene for every mode.

## Interface tree

```
MPC Sample (firmware)
└── SAMPLE screen
    └── 16 LEVELS
        └── [SHIFT held OR engine enabled] → ArpeggiGator overlay
            ├── left: animation (a different gator for each mode)
            ├── top right: MODE + parameters + RATE + HOLD
            └── bottom: B1 / B2 / B3 captions (only while SHIFT is held; Off shows v0.1.2.1 and FW version)
```

**SHIFT + DATA / ENGINE LIBRARY** (a second, independent menu tree):

```
16 LEVELS (Sample screen)
└── SHIFT + DATA (press knob) → ENGINE LIBRARY menu
    ├── left stage: title "ENGINE LIBRARY", index "<cursor>/9"
    │   ├── 0/9  OFF               — Back to classic 16 levels
    │   ├── 1/9  ARPEGGIATOR       — Classic gator arpeggiator
    │   ├── 2/9  MELODY            — A phrase from one pad
    │   ├── 3/9  MUTATOR           — Evolving variations
    │   ├── 4/9  ACCORDATOR        — Jean-Michel Gator chords
    │   ├── 5/9  ORBITATOR         — Granular accelerator
    │   ├── 6/9  AUTOKRATOR        — Euclidean E(k,n) imperium
    │   ├── 7/9  ROTATOR           — Cosmic phase and stutter orbit
    │   ├── 8/9  T-REX MODE        — Predator chase accelerando
    │   └── 9/9  BOMBARDINO        — Bombardino Aligatorro Bengero
    ├── turn DATA = BROWSE (cursor moves; no engine or audio change)
    ├── press DATA = SELECT (apply the highlighted module, close the menu)
    ├── press B3 = CANCEL (close the menu, no switch)
    ├── footer: "TURN DATA: BROWSE" / "DATA: SELECT   B3: CANCEL"
    └── right panel stays visible: MODE + parameters + RATE + HOLD + "SHIFT + DATA: MENU"
```

Browsing is audition-safe: the engine and audio change only when DATA confirms the choice. SHIFT + B1 and SHIFT + B2 are swallowed while the menu is open; leaving 16 Levels or a double STOP dismisses it.

## Shortcuts

All shortcuts work **only in 16 Levels** (exceptions: STOP and PLAY).

| Button | Without SHIFT | With SHIFT |
|:--|:--|:--|
| **B1** (SCREEN 1) | — | **Change mode**: Off → ARPEGGIATOR → MELODY → MUTATOR → ACCORDATOR → ORBITATOR → AUTOKRATOR → ROTATOR → T-REX → BOMBARDINO → Off |
| **B2** (SCREEN 2) | — | **Parameter 1** — depends on the mode; in **Off** the B2 cell shows `v0.1.2.1` |
| **B3** (SCREEN 3) | — | **Parameter 2** — depends on the mode; in **Off** (`v0.1.2.1`) the B3 cell shows the detected firmware (`FW 1.3.0.12` or `FW 1.4.0.8`); **CANCEL** when ENGINE LIBRARY is open |
| **DATA** (knob) | turn = **RATE**, press = **HOLD on/off** | press = **open the ENGINE LIBRARY**, turn = **browse**, press = **select** |
| **16 LEVELS** | enter/exit the view | does not exit the view |
| **PAD 1…16** | feeds notes into the engine | firmware shortcut (`PAD 8` opens **MIDI Config** on 1.4.x), not a note |
| **STOP** | single press = native behaviour; **double press within ≤650 ms** = full reset | — |
| **PLAY** | the mod only reads the firmware transport | — |

The three **B** buttons are the soft keys immediately above the MPC display.

## Parameters

| Mode | B2 — parameter 1 | B3 — parameter 2 |
|:--|:--|:--|
| **ARPEGGIATOR** | Pattern: UP, DOWN, UP/DOWN, DOWN/UP, CONVERGE, DIVERGE, RANDOM, PLAYED | Additional octaves: `+0` → `+1` → `+2` → `+3` |
| **MELODY** | Phrase length: `2BAR` → `4BAR` → `8BAR` → `16BAR` | Preset phrase: `MEL1` … `MEL9` |
| **MUTATOR** | Mutation intensity: SUBTLE → WILD → CHAOS | Freeze: `FRZ OFF` ⇄ `FRZ ON` |
| **ACCORDATOR** | Chord mood: WARM → SAD → SPACE → CINEMA | Style: STRUM → PULSE → WAVE |
| **ORBITATOR** | Atmosphere: AMBIENT → SPACE → DARK → RHYTHM | Dynamics: CALM → FLOW → WILD |
| **AUTOKRATOR** | Euclidean pattern: `E(5/3)` → `E(7/5)` → `E(3/2)` → `E(9/4)` | Feel: `STRAIGHT` → `ROT 1` → `ROT 2` → `SWING` |
| **ROTATOR** | Orbit: `PHASE` → `STUTTER` → `REPEAT` → `ORBIT` | Depth: `SHALLOW` → `MEDIUM` → `DEEP` → `CHAOS` |
| **T-REX** | Chase: `STALK` → `HUNT` → `CHASE` → `FRENZY` | Danger: `LOW` → `MED` → `HIGH` → `EXTREME` (audible immediately) |
| **BOMBARDINO** | Density: `TAXI` → `CLIMB` → `CRUISE` → `AFTERBR` | Melody: `GLIDE` → `BANK` → `LOOP` → `PULLUP` |

## Modes

| Mode | What it does | B2 | B3 |
|:--|:--|:--|:--|
| **MENU** | SHIFT + DATA opens the ENGINE LIBRARY menu; browse the nine modules with DATA, select with DATA or cancel with B3. The engine and audio stay unchanged while browsing. | Browse: `0/9 … 9/9` | Cancel: B3 |
| **ARPEGGIATOR** | Accumulates held pads and plays them back in the selected pattern. HOLD toggles individual pad bits (XOR). | Pattern: UP, DOWN, UP/DOWN, DOWN/UP, CONVERGE, DIVERGE, RANDOM, PLAYED | Additional octaves: `+0` → `+1` → `+2` → `+3` |
| **MELODY** | Plays ready-made melodic phrases from a single root pad; a new pad takes over the voice. | Phrase length: `2BAR` → `4BAR` → `8BAR` → `16BAR` | Preset phrase: `MEL1` … `MEL9` |
| **MUTATOR** | Evolves the buffer every phrase pass; Freeze keeps the next loops identical. | Mutation intensity: SUBTLE → WILD → CHAOS | Freeze: `FRZ OFF` ⇄ `FRZ ON` |
| **ACCORDATOR** | Turns one pad into flowing chord voicings; mood sets the intervals, style sets the articulation. | Chord mood: WARM → SAD → SPACE → CINEMA | Style: STRUM → PULSE → WAVE |
| **ORBITATOR** | Generative notes drifting across a scale; dynamics set the wandering radius. | Atmosphere: AMBIENT → SPACE → DARK → RHYTHM | Dynamics: CALM → FLOW → WILD |
| **AUTOKRATOR** | Layers two Euclidean voices with rotation and swing for patterned polyrhythm. | Euclidean pattern: `E(5/3)` → `E(7/5)` → `E(3/2)` → `E(9/4)` | Feel: `STRAIGHT` → `ROT 1` → `ROT 2` → `SWING` |
| **ROTATOR** | Runs phase, stutter, repeat or orbit grooves with depth-controlled pitch bounce. | Orbit: `PHASE` → `STUTTER` → `REPEAT` → `ORBIT` | Depth: `SHALLOW` → `MEDIUM` → `DEEP` → `CHAOS` |
| **T-REX** | Accelerating stomp/chomp sequencer whose danger level adds pitch offsets and panic ratchets. | Chase: `STALK` → `HUNT` → `CHASE` → `FRENZY` | Danger: `LOW` → `MED` → `HIGH` → `EXTREME` (audible immediately) |
| **BOMBARDINO** | One-sample 16-step groove with density masks and four fixed pitch phrases. | Density: `TAXI` → `CLIMB` → `CRUISE` → `AFTERBR` | Melody: `GLIDE` → `BANK` → `LOOP` → `PULLUP` |

**Tip:** start with **ORBITATOR → AMBIENT → CALM** for evolving soundscapes, or **ACCORDATOR → WARM → WAVE** for lush harmonic movement.

### Screens

#### v0.1.2.1 Dual-Firmware QA Captures (FW 1.3.0.12 & FW 1.4.0.8)

<div align="center">

<table align="center">
<tr>
<td align="center" width="50%"><strong>v0.1.2.1 — Firmware 1.3.0.12 (SHIFT readout)</strong></td>
<td align="center" width="50%"><strong>v0.1.2.1 — Firmware 1.4.0.8 (SHIFT readout)</strong></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screens/qa13-v0.1.2.1-shift-fw13.png" width="100%" alt="v0.1.2.1 firmware 1.3.0.12 SHIFT readout"></td>
<td align="center" width="50%"><img src="docs/screens/qa14-v0.1.2.1-shift-fw14.png" width="100%" alt="v0.1.2.1 firmware 1.4.0.8 SHIFT readout"></td>
</tr>
</table>

</div>

#### Nine Engines Overview (320x240 captures)

<div align="center">

<table align="center">
<tr>
<td align="center" width="50%"><strong>MENU</strong></td>
<td align="center" width="50%"><strong>ARPEGGIATOR</strong></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screens/full_menu_0113_shift.png" width="100%" alt="MENU screen"></td>
<td align="center" width="50%"><img src="docs/screens/full_arp_0113_shift.png" width="100%" alt="ARPEGGIATOR screen"></td>
</tr>
<tr>
<td align="center" width="50%"><strong>MELODY</strong></td>
<td align="center" width="50%"><strong>MUTATOR</strong></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screens/full_melody_0113_shift.png" width="100%" alt="MELODY screen"></td>
<td align="center" width="50%"><img src="docs/screens/full_mutator_0113_shift.png" width="100%" alt="MUTATOR screen"></td>
</tr>
<tr>
<td align="center" width="50%"><strong>ACCORDATOR</strong></td>
<td align="center" width="50%"><strong>ORBITATOR</strong></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screens/full_accordator_0113_shift.png" width="100%" alt="ACCORDATOR screen"></td>
<td align="center" width="50%"><img src="docs/screens/full_orbitator_0113_shift.png" width="100%" alt="ORBITATOR screen"></td>
</tr>
<tr>
<td align="center" width="50%"><strong>AUTOKRATOR</strong></td>
<td align="center" width="50%"><strong>ROTATOR</strong></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screens/full_autokrator_0113_shift.png" width="100%" alt="AUTOKRATOR screen"></td>
<td align="center" width="50%"><img src="docs/screens/full_rotator_0113_shift.png" width="100%" alt="ROTATOR screen"></td>
</tr>
<tr>
<td align="center" width="50%"><strong>T-REX</strong></td>
<td align="center" width="50%"><strong>BOMBARDINO</strong></td>
</tr>
<tr>
<td align="center" width="50%"><img src="docs/screens/full_trex_0113_shift.png" width="100%" alt="T-REX screen"></td>
<td align="center" width="50%"><img src="docs/screens/full_bombardino_0113_shift.png" width="100%" alt="BOMBARDINO screen"></td>
</tr>
</table>

</div>

## Procedures

1. **Enable the mod:** go to **Sample**, open **16 LEVELS** and hold **SHIFT** — the softkey captions and the overlay appear. In **Off** (`v0.1.2.1`), **B2** shows `v0.1.2.1`, **B3** shows `FW 1.3.0.12` or `FW 1.4.0.8`, and the right panel shows `SHIFT + DATA: MENU`. Use **SHIFT + B1** to pick a mode and **SHIFT + B2/B3** for its parameters.
2. **Choose a module with the ENGINE LIBRARY:** in 16 Levels hold **SHIFT** and press **DATA** — the menu opens on the current module (cursor `0/9…9/9`). Turn **DATA** to browse; the engine and audio stay unchanged. Press **DATA** to select and close, or press **B3** to cancel — B3 closes the menu without changing the engine or parameter. Leaving 16 Levels or a double STOP also dismisses the menu.
3. **HOLD and notes:** press **DATA** to toggle HOLD. In melodic/generative modes a tapped pad becomes a latch (green) and a new pad takes over the voice. In ARPEGGIATOR, HOLD XORs pad bits. Press DATA again to clear the latches and turn HOLD off.
4. **Freeze (MUTATOR):** hold SHIFT and tap **B3** to toggle `FRZ ON/OFF`; subsequent loops play identically.
5. **Swap samples while playing:** set MELODY + HOLD with the sequence running, go back to the **Sample** tab — the music does **not** stop — tap pads to change one sample for the whole sequence, then return to 16 Levels. A voice already sounding is not retuned; the change applies to subsequent notes.
6. **STOP:** a double press within about 650 ms clears engines, HOLD, the active sample and the LEDs, and dismisses the ENGINE LIBRARY.

## Installation

> **Compatibility:** **v0.1.2.1** is a **universal dual-firmware** build designed for AKAI MPC Sample firmware **1.4.0.8** and **1.3.0.12**. Verified in both QA emulators (`130x` automated runs, `30 fps`, audio, `5 min` stability, `205/205` unit tests, `114+1` SDK tests, `20/20` verifier checks) and confirmed working on physical hardware. Still **BETA software** — back up everything before installing.

1. **Back up your entire SD card and all your projects** to your computer before making any changes. Preserve your `MPC-Sample/` content folder.
2. **MOVE / COPY / BACK UP any existing `autorun/` folder and root `autorun.sh`.** If the SD card already has an `autorun/` folder or a root `autorun.sh`, move or copy them to your computer, verify the backup, and remove the old autorun files from the SD card. **NEVER merge new autorun files into an existing `autorun/` folder.**
3. **Download `arpeggigator-v0.1.2.1.zip`** from the [Download](#download) table below (or choose `v0.1.1.3` / `v0.0.7.12` for 1.3.0.12-only setups). Verify its SHA-256 (`shasum -a 256 arpeggigator-v0.1.2.1.zip`). Only the `.zip` is the SD-card package — **do NOT place `-lab.so` onto the SD card** (`.so` is for emulator / QA-DEV only).
4. **Extract ALL entries from the ZIP directly to the ROOT of the SD card.** For `v0.1.2.1`, do **not** copy only `autorun/`: firmware `1.4.0.8` requires the root `autorun.sh` alongside `autorun/` (`autorun/arpeggigator.so`, `autorun/autorun.sh`, `autorun/autorun.json`, `autorun/autorun.check`, `autorun/pads-off.sh`, plus `HANDOFF-BEFORE-CARD-INSERT-0.1.2.1.md`). Never place an unextracted `.zip` on the card as the installation.
5. **Safely eject the SD card**, power off the MPC Sample, insert the card and power it on.
6. **Firmware setup:**
   - **On firmware `1.4.0.8` (Developer Mode):** open **MIDI Config** (`SHIFT + PAD 8`) → **Dev Enhancements (Beta)** → set **Developer Mode = ON** (`Custom Plug-In Support` may stay **Off**) → perform a **full reboot** of the MPC Sample with the card inserted → when prompted whether to run `autorun.sh`, choose **Yes**. The script is idempotent and installs runtime hooks + `ExecStopPost=-/run/arpeggigator-pads-off.sh` strictly under `/run`.
   - **On firmware `1.3.0.12`:** boots automatically from `autorun/` on the SD card while the card is inserted (no Developer Mode toggle required).
7. **Open Sample → 16 Levels**, hold **SHIFT**, confirm `v0.1.2.1` on **B2** and `FW 1.3.0.12` or `FW 1.4.0.8` on **B3**, and play.

**Already using another mod?** ArpeggiGator's `autorun/` folder and root `autorun.sh` replace previous autorun files on that card; do **not** merge mods. Running multiple autorun mods together is not supported or verified.

**Uninstall / restore:** power off the MPC, remove the ArpeggiGator card or restore your backed-up `autorun/` folder (leaving `MPC-Sample/` intact), and reboot.

## How to launch ArpeggiGator

1. **Open ArpeggiGator:** after installing, press **SAMPLE**, then **16 LEVELS**. **Hold SHIFT** to reveal the ArpeggiGator controls above the waveform.
2. **Orbitator via DATA:** while holding **SHIFT**, press the **DATA knob** to open Engine Library. Release SHIFT, turn DATA to **ORBITATOR (5/9)**, then press DATA to select.
3. **Bombardino via B1:** with the library closed, keep **SHIFT** held and tap **B1** (the left button above the screen) to cycle engines. Starting from **OFF**, tap B1 **nine times** to reach **BOMBARDINO**. Release SHIFT and play a pad.

The first GIF shows the **1.4.0.8** Developer Mode and autorun prompts. On **1.3.0.12**, the SD-card autorun loads at boot without Developer Mode. The two engine shortcuts are the same.

<p align="center">
<a href="docs/assets/quick-start/01-developer-mode-autorun.gif"><img src="docs/assets/quick-start/01-developer-mode-autorun.gif" alt="Developer Mode and autorun (firmware 1.4.0.8)" width="49%"></a>
<a href="docs/assets/quick-start/02-orbitator-data.gif"><img src="docs/assets/quick-start/02-orbitator-data.gif" alt="Orbitator using SHIFT and the DATA knob on the MPC Sample" width="49%"></a>
</p>

<p align="center">
<a href="docs/assets/quick-start/03-bombardino-shift-b1.gif"><img src="docs/assets/quick-start/03-bombardino-shift-b1.gif" alt="Bombardino using SHIFT and the left screen button, B1, on the MPC Sample" width="99%"></a>
</p>

*Recorded in the MPC Sample emulator. Full-panel artwork: Virtual MPC Sample by orrpunk-art ([MIT license](docs/assets/quick-start/LICENSE-virtual-mpc-sample.txt)).*

> ### ⚠️ Compatibility — read before you insert the card
>
> <strong style="color:#dc2626">NEW! Now works on BOTH AKAI MPC Sample firmware 1.4 (1.4.0.8) and 1.3 (1.3.0.12) in one universal package!</strong>
>
> **TESTED (`v0.1.2.1`):** Developed and verified (`205/205` unit tests via `cargo test --all-targets --locked`, `114+1` SDK tests, `20/20` `scripts/verify-v070.py` package integrity/safety checks) in BOTH QA emulator environments (**1.4.0.8** guard `2b1ce171e951c90bf08cf375d7db9065f1782745b07a436bb2d22fdaabba0af0` and **1.3.0.12** guard `44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f` — `130x` stress runs, `30 fps` LCD animation, native audio, `5 min` stability) AND confirmed working on physical AKAI MPC Sample hardware. Ships as a single `native-audio` universal build with runtime firmware detection, `autorun/pads-off.sh` and `ExecStopPost=-/run/arpeggigator-pads-off.sh`.
>
> **TESTED (`v0.1.1.3` and `v0.0.7.12`):** **1.3.0.12 only** (`201/201` unit tests for `v0.1.1.3`; `116/116` unit tests for `v0.0.7.12`; `v0.1.1.3` hardware status was field-reported as INFERRED and carries an emulator-only LCD animation repaint issue note — upgrade to `v0.1.2.1`).
>
> **NOT TESTED:** **No other firmware version** besides `1.4.0.8` and `1.3.0.12`, **no other MPC model**, and **no other operating system or environment** has been tested. Compatibility outside the tested AKAI MPC Sample `1.4.0.8` / `1.3.0.12` + emulator environments is unknown and unverified.
>
> **BEFORE YOU INSERT THE CARD:** make a complete backup of your **entire original SD card** and **all your projects** to a computer. Verify the backup, then install. If the card already has `autorun/` or `autorun.sh`, back it up and remove it first — do not merge.
>
> This is **BETA software**, unofficial and provided **“AS IS”**, entirely at your own risk.

## Download

Three versions are listed — **v0.1.2.1** (latest / default), **v0.1.1.3** (previous, 1.3.0.12 only) and **v0.0.7.12** (stable, 1.3.0.12 only). Each version has exactly two artifacts: the SD-card `.zip` (extract **all** ZIP contents to SD root for `v0.1.2.1`) and the emulator `.so`, supplied separately for QA/DEV.

<strong style="color:#dc2626">NEW! Now works on BOTH AKAI MPC Sample firmware 1.4 (1.4.0.8) and 1.3 (1.3.0.12) in one universal package!</strong>

| Version | Artifact | Size | Purpose | SHA-256 |
|:--|:--|:--|:--|:--|
| **v0.1.2.1** (latest / default) | [`arpeggigator-v0.1.2.1.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.2.1/arpeggigator-v0.1.2.1.zip) | 356,598 B | Ready-to-use universal SD-card package (8 entries) for physical MPC Sample **1.4.0.8** and **1.3.0.12**. Extract all files to SD root. | <code>8dc93dbb8f487ce7</code><br><code>8c47e887f5c94a6d</code><br><code>733781a03bd53927</code><br><code>da1bc063201e31cc</code> |
| **v0.1.2.1** (latest / default) | [`arpeggigator-v0.1.2.1-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.2.1/arpeggigator-v0.1.2.1-lab.so) | 677,512 B | Emulator / QA-DEV (`1.4.0.8` + `1.3.0.12`) via `python3 lab.py preload …`. **This is not an SD-card package.** | <code>772910c98267d16c</code><br><code>10a94602107585fd</code><br><code>da245e8d6cd677e3</code><br><code>1788f59c21fd69cc</code> |
| v0.1.1.3 (previous) | [`arpeggigator-v0.1.1.3.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.1.3/arpeggigator-v0.1.1.3.zip) | 352,275 B | SD-card package for physical MPC Sample **1.3.0.12 only**. | <code>5571902cc63d192a</code><br><code>b8ea655c14be49d9</code><br><code>95465b7c5ebdc426</code><br><code>86f95b49643e747d</code> |
| v0.1.1.3 (previous) | [`arpeggigator-v0.1.1.3-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.1.3/arpeggigator-v0.1.1.3-lab.so) | 676,448 B | Emulator / QA-DEV (**1.3.0.12 only**). **This is not an SD-card package.** | <code>4c5ab3d1272d02e6</code><br><code>7ffca714aaeddb17</code><br><code>1075bda2e89b5969</code><br><code>6c84314a829af064</code> |
| v0.0.7.12 (stable) | [`arpeggigator-v0.0.7.12.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.12/arpeggigator-v0.0.7.12.zip) | 321,572 B | SD-card package for physical MPC Sample **1.3.0.12 only**. | <code>c066f1214d4acd80</code><br><code>473af7229d9a9030</code><br><code>491a7461ca0e00f0</code><br><code>2957dd8395d98e2a</code> |
| v0.0.7.12 (stable) | [`arpeggigator-v0.0.7.12-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.12/arpeggigator-v0.0.7.12-lab.so) | 611,232 B | Emulator / QA-DEV (**1.3.0.12 only**). **This is not an SD-card package.** | <code>054a1a7fdc8bda7e</code><br><code>325a34d610bec3d7</code><br><code>03e6a54fed1695fd</code><br><code>a58a0d5ffe7f204c</code> |

[Copy-ready SHA-256 checksums (SHA256SUMS)](docs/SHA256SUMS). Verify the chosen package before inserting the card (`shasum -a 256` on macOS, `sha256sum` on Linux):

```
shasum -a 256 arpeggigator-v0.1.2.1.zip
```

## Version history

| Version | Status | Summary | Tag |
|:--|:--|:--|:--|
| **v0.1.2.1** | **latest / default** | Universal dual-firmware release (`1.4.0.8` + `1.3.0.12`), one `.zip` + one `.so`, `SHIFT+B3` firmware readout, `1.4` root `autorun.sh`, `pads-off` + `ExecStopPost`; `205/205` unit tests (`cargo test --all-targets --locked`), `114+1` SDK tests, `20/20` verifier checks, QA `1.3` + `1.4` + physical MPC verified. | [v0.1.2.1](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.2.1) |
| v0.1.1.3 | previous | BOMBARDINO engine and approved UI/panel changes (**1.3.0.12 only**); `201/201` unit tests in both feature modes. | [v0.1.1.3](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.1.3) |
| v0.0.7.12 | stable | Verified 0.0.7.x build (**1.3.0.12 only**); `116/116` unit tests in both feature modes. | [v0.0.7.12](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.12) |

Full release notes: [CHANGELOG.md](CHANGELOG.md). Note: `Cargo.toml` / `Cargo.lock` keep package version `0.0.7-4` while the shipped firmware release / UI label (`VERSION_LABEL`) is `v0.1.2.1`.

## License annotation

ArpeggiGator is licensed **GPL-3.0** (`GPL-3.0-only`); see [LICENSE](LICENSE). The vendored upstream `vendor/mpc-sample-sdk/LICENSE` is an **MIT** license from the upstream SDK; it is left unchanged and is mentioned here only to make the distinction explicit.

- **Verified environment:** firmware-targeted aarch64 MPC Sample emulator (`1.4.0.8` and `1.3.0.12`) and physical AKAI MPC Sample hardware.
- **Independent project:** not affiliated with, endorsed by or supported by AKAI Professional.

## Development notes

Interested in the implementation? See the [changelog](CHANGELOG.md) and the [User Manual](https://oscillune.github.io/ArpeggiGator/user-manual.html).

## Contact

Questions, bug reports or feedback: **ArpeggiGator@proton.me**

Built by **[OSCILLUNE](https://github.com/OSCILLUNE)** · [Changelog](CHANGELOG.md) · [License](LICENSE)

License: GNU GPL-3.0 — see [LICENSE](LICENSE).
