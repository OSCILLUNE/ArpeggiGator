<div align="center">

<img src="assets/readme-user-banner.webp" alt="ArpeggiGator — original gator artwork in purple and gold" width="500">

# ArpeggiGator 🐊

**Nine musical engines for the AKAI MPC Sample — all hidden inside 16 Levels.**

`ARPEGGIATOR` · `MELODY` · `MUTATOR` · `ACCORDATOR` · `ORBITATOR` · `AUTOKRATOR` · `ROTATOR` · `T-REX` · `BOMBARDINO`

**Latest / default: [v0.1.1.3](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.1.3)** — BOMBARDINO engine and approved changes; 201/201 unit tests passed in both feature modes.

**Stable: [v0.0.7.12](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.12)** — verified 0.0.7.x build; 116/116 unit tests passed in both feature modes.

**Legacy (published): [v0.0.7.4](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.4)** — native pad LED restoration on top of the STOP repaint fix. Its artifacts and hashes are unchanged.

**[User manual](https://github.com/OSCILLUNE/ArpeggiGator/blob/main/docs/USERS-MANUAL-0.1.1.3.md)**

❤️ SPONSOR: <a href="https://github.com/sponsors/OSCILLUNE"><img src="assets/github-red.svg" alt="GITHUB" width="62" height="16"></a> / <a href="https://ko-fi.com/arpeggigator"><img src="assets/kofi-red.svg" alt="KOFI" width="39" height="16"></a> ☕

**<span style="color:#2563eb">DOWNLOAD</span>** — see the [Download](#download) section: 0.1.1.3 (latest / default), 0.0.7.12 (stable) and 0.0.7.4 (legacy), each with an SD-card ZIP and a separate emulator `.so`.

❤️ SPONSOR: <a href="https://github.com/sponsors/OSCILLUNE"><img src="assets/github-red.svg" alt="GITHUB" width="62" height="16"></a> / <a href="https://ko-fi.com/arpeggigator"><img src="assets/kofi-red.svg" alt="KOFI" width="39" height="16"></a> ☕

<!-- YT-WIDGET:START -->
**Latest videos — [OSCILLUNE on YouTube](https://www.youtube.com/@oscillune)**

<table><tr>
<td align="center"><a href="https://www.youtube.com/watch?v=XHQnDvsmy7w"><img src="https://i.ytimg.com/vi/XHQnDvsmy7w/hqdefault.jpg" alt="ArpeggiGator v0.1.1.3 Akai MPC Sample Firmware MOD UPDATE! - Four New Engines!" width="180"><br><sub>ArpeggiGator v0.1.1.3 Akai MPC Sample Firmware MOD UPD</sub></a></td>
<td align="center"><a href="https://www.youtube.com/watch?v=arYTVkpShs4"><img src="https://i.ytimg.com/vi/arYTVkpShs4/hqdefault.jpg" alt="Firmware MOD UPDATE! - Akai MPC Sample - ArpeggiGator v0.1.1.3 - Four New Engines!" width="180"><br><sub>Firmware MOD UPDATE! - Akai MPC Sample - ArpeggiGator </sub></a></td>
<td align="center"><a href="https://www.youtube.com/watch?v=mTeVYvCqEWQ"><img src="https://i.ytimg.com/vi/mTeVYvCqEWQ/hqdefault.jpg" alt="This Mod Makes AKAI MPC Sample Play Music for You — ArpeggiGator Explained #mpc #Arpeggiator #akai" width="180"><br><sub>This Mod Makes AKAI MPC Sample Play Music for You — Ar</sub></a></td>
</tr></table>
<!-- YT-WIDGET:END -->
</div>

[Installation](#installation) · [Interface](#interface-tree) · [Shortcuts](#shortcuts) · [Parameters](#parameters) · [Modes](#modes) · [Procedures](#procedures) · [Download](#download)

---

## ⚠️ BETA SOFTWARE — USE AT YOUR OWN RISK

> **ArpeggiGator is BETA software.** It is unofficial, experimental and provided **“AS IS”**, without warranties of any kind. You install and use it **entirely at your own risk**.
>
> Bugs or incompatibilities may cause crashes, unexpected behaviour, loss of work, damaged or corrupted project files, SD-card data loss, or other software or device problems. **Back up your projects and the entire original SD card (including any existing `autorun/` folder) before installation.**
>
> **To the maximum extent permitted by applicable law, OSCILLUNE and the project's authors and contributors accept no liability for any loss, damage, data loss, device malfunction or other consequences arising from installing or using ArpeggiGator.** Nothing in this notice excludes rights or liabilities that cannot legally be excluded.

**This mod does not replace or flash the stock MPC Sample firmware.** It adds optional functionality within **16 Levels** while preserving the normal MPC workflow. However, that does not eliminate all risks of running experimental software.

---

## What it is

ArpeggiGator is an unofficial, performance-focused mod for **Akai MPC Sample** firmware **1.3.0.12**. It adds nine optional musical engines **inside the existing 16 Levels mode**. Play evolving arpeggios, melodies, chords or orbital patterns using your own samples, with hands-on controls for rate, patterns and HOLD.

**Your MPC stays your MPC.** The mod loads from the SD card at startup, copies its library to volatile `/run` and leaves the verified firmware untouched. Outside the mod's controls you can keep using the MPC Sample as usual.

- **Nine engines:** classic patterns, melodic phrases, evolving mutations, expressive chords and generative ambient movement.
- **Hands-on controls:** three soft keys, the DATA encoder and your pads.
- **Original visuals:** a pixel gator and a different scene for every mode.

## Interface tree

```
MPC Sample (firmware)
└── SAMPLE screen
    └── 16 LEVELS
        └── [SHIFT held OR engine enabled] → ArpeggiGator overlay
            ├── left: animation (a different gator for each mode)
            ├── top right: MODE + parameters + RATE + HOLD
            └── bottom: B1 / B2 / B3 captions (only while SHIFT is held)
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
| **B2** (SCREEN 2) | — | **Parameter 1** — depends on the mode; in **Off** the B2 cell shows `v0.1.1.3` |
| **B3** (SCREEN 3) | — | **Parameter 2** — depends on the mode; **CANCEL** when the ENGINE LIBRARY is open (closes the menu, no engine change) |
| **DATA** (knob) | turn = **RATE**, press = **HOLD on/off** | press = **open the ENGINE LIBRARY**, turn = **browse**, press = **select** |
| **16 LEVELS** | enter/exit the view | does not exit the view |
| **PAD 1…16** | feeds notes into the engine | firmware shortcut, not a note |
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

Screens below: DEV capture of build `0.1.1.3` (29 Nov 2026) plus the SHIFT + DATA MENU capture (30 Nov 2026). The screenshots show the original interface layout; 0.0.7.2 changes only the chord-mode label to `ACCORDATOR` / `MODE: ACCORD`.


### Screens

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

1. **Enable the mod:** go to **Sample**, open **16 LEVELS** and hold **SHIFT** — the softkey captions and the overlay appear. In **Off** the B2 cell shows `v0.1.1.3` and the right panel shows `SHIFT + DATA: MENU`. Use **SHIFT + B1** to pick a mode and **SHIFT + B2/B3** for its parameters.
2. **Choose a module with the ENGINE LIBRARY:** in 16 Levels hold **SHIFT** and press **DATA** — the menu opens on the current module (cursor `0/9…9/9`). Turn **DATA** to browse; the engine and audio stay unchanged. Press **DATA** to select and close, or press **B3** to cancel — B3 closes the menu without changing the engine or parameter. Leaving 16 Levels or a double STOP also dismisses the menu.
3. **HOLD and notes:** press **DATA** to toggle HOLD. In melodic/generative modes a tapped pad becomes a latch (green) and a new pad takes over the voice. In ARPEGGIATOR, HOLD XORs pad bits. Press DATA again to clear the latches and turn HOLD off.
4. **Freeze (MUTATOR):** hold SHIFT and tap **B3** to toggle `FRZ ON/OFF`; subsequent loops play identically.
5. **Swap samples while playing:** set MELODY + HOLD with the sequence running, go back to the **Sample** tab — the music does **not** stop — tap pads to change one sample for the whole sequence, then return to 16 Levels. A voice already sounding is not retuned; the change applies to subsequent notes.
6. **STOP:** a double press within about 650 ms clears engines, HOLD, the active sample and the LEDs, and dismisses the ENGINE LIBRARY.

## Installation

> **Compatibility:** designed for AKAI MPC Sample firmware **1.3.0.12**. Tested in the virtual emulator and confirmed on physical hardware (30-60 min test session). A downloadable ZIP is documented for the **v0.0.7.4** legacy release; 0.1.1.3 and 0.0.7.12 downloads are available. This is still **BETA software** — back up everything before installing.

1. **Back up your entire SD card** to your computer before making any changes.
2. **MOVE / COPY / BACK UP your existing `autorun/` folder.** If the SD card already has an `autorun/` folder, move it to your computer — or copy it there, verify the backup, and then **remove the original `autorun/` folder from the SD card**. The card must have **no existing `autorun/` folder** before installing ArpeggiGator. **NEVER merge the new files into an existing `autorun/` folder.**
3. **Download the ZIP for the version you choose** from the [Download](#download) table below. The default is `arpeggigator-v0.1.1.3.zip`; the stable option is `arpeggigator-v0.0.7.12.zip`; the legacy option is `arpeggigator-v0.0.7.4.zip` (published). Only the ZIP is the SD-card package — the `.so` is for the emulator.
4. **Extract the ZIP.** You should see a new `autorun/` folder inside.
5. **Copy the NEW `autorun/` folder to the root of the SD card**, preserving all files and subfolders. The card should contain `autorun/autorun.sh` — not a ZIP file placed on the card.
6. **Safely eject the SD card**, power off the MPC Sample, insert the card and power it on.
7. **Open Sample → 16 Levels** and use the controls above.

**Already using another mod?** ArpeggiGator's `autorun/` folder **replaces** the previous one on that card; it is **not** merged with it. Keep the old `autorun/` backup safe so you can restore it later. Running multiple autorun mods together is not supported or verified.

**Uninstall / restore:** power off the MPC, remove the ArpeggiGator card or restore your original backed-up `autorun/` folder, then restart.

## Preview

<div align="center">

**Running in the MPC Sample emulator**

<img src="docs/images/led-1-running.jpg" alt="ArpeggiGator running on the MPC Sample" width="760">

</div>

> ### ⚠️ Compatibility — read before you insert the card
>
> **TESTED:** The 0.0.7.x line, including legacy **v0.0.7.4**, was developed and tested in the virtual MPC Sample emulator (QA/DEV) and confirmed on physical AKAI MPC Sample hardware, on **firmware 1.3.0.12** (guard `44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f`). The 0.0.7.x package ships a `native-audio` build targeted at firmware 1.3.0.12 with hook-signature verification. Emulator audio (`MPC_MOD_FEATURES=emulator-audio`) was used only in experimental phases; the release build uses native audio and is firmware-guarded. Builds for **0.1.1.3** (latest) and **0.0.7.12** (stable) were verified by SHA-256 and unit-test results (201/201 and 116/116); no additional hardware or firmware claim is made here.
>
> **NOT TESTED:** **No other firmware version**, **no other MPC model**, and **no other operating system or environment** has been tested. Compatibility outside the tested emulator + firmware 1.3.0.12 combination is **unknown and unverified**.
> **KNOWN ISSUE (emulator only):** In the virtual MPC Sample emulator, the LCD animation may appear to refresh only when a note or sample fires. Pressing and releasing SHIFT forces an immediate repaint.
> >
> **BEFORE YOU INSERT THE CARD:** make a complete backup of your **entire original SD card** and **all your projects** to a computer. Verify the backup, then install. If the card already has an `autorun/` folder, back it up and remove it first — do not merge.
>
> This is **BETA software**, unofficial and provided **“AS IS”**, entirely at your own risk.

## Download

Three versions are listed — **0.1.1.3** (latest / default), **0.0.7.12** (stable) and **0.0.7.4** (legacy). Each version has exactly two artifacts: the ZIP, ready to use per the MPC installation instructions above, and the emulator `.so`, supplied separately for QA/DEV.

| Version | Artifact (two links per version) | Purpose | SHA-256 |
|:--|:--|:--|:--|
| 0.1.1.3 (latest / default) | [`arpeggigator-v0.1.1.3.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.1.3/arpeggigator-v0.1.1.3.zip) | Ready-to-use SD-card package for physical MPC Sample 1.3.0.12. Unzip and copy `autorun/` to the card. | `5571902cc63d192ab8ea655c14be49d995465b7c5ebdc42686f95b49643e747d` |
| 0.1.1.3 (latest / default) | [`arpeggigator-v0.1.1.3-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.1.1.3/arpeggigator-v0.1.1.3-lab.so) | Emulator / QA-DEV via `python3 lab.py preload …`. **This is not an SD-card package.** | `4c5ab3d1272d02e67ffca714aaeddb171075bda2e89b59696c84314a829af064` |
| 0.0.7.12 (stable) | [`arpeggigator-v0.0.7.12.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.12/arpeggigator-v0.0.7.12.zip) | Ready-to-use SD-card package for physical MPC Sample 1.3.0.12. Unzip and copy `autorun/` to the card. | `c066f1214d4acd80473af7229d9a9030491a7461ca0e00f02957dd8395d98e2a` |
| 0.0.7.12 (stable) | [`arpeggigator-v0.0.7.12-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.12/arpeggigator-v0.0.7.12-lab.so) | Emulator / QA-DEV via `python3 lab.py preload …`. **This is not an SD-card package.** | `054a1a7fdc8bda7e325a34d610bec3d703e6a54fed1695fda58a0d5ffe7f204c` |
| 0.0.7.4 (legacy) | [`arpeggigator-v0.0.7.4.zip`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.4/arpeggigator-v0.0.7.4.zip) — published | Ready-to-use SD-card package for physical MPC Sample 1.3.0.12. Unzip and copy `autorun/` to the card. | `dea08ff69b0db23a0f79e053d40f8acede78801139e5f102cd41464ab7119c97` |
| 0.0.7.4 (legacy) | [`arpeggigator-v0.0.7.4-lab.so`](https://github.com/OSCILLUNE/ArpeggiGator/releases/download/v0.0.7.4/arpeggigator-v0.0.7.4-lab.so) — published | Emulator / QA-DEV via `python3 lab.py preload …`. **This is not an SD-card package.** | `60b1cbed5a74def68873fb6ef898946e66619a9ad8198aaf9d9da458375f50ad` |

Verify the chosen package before inserting the card. The expected SHA-256 is the value in the table above:

```
shasum -a 256 arpeggigator-v0.1.1.3.zip
```

## Version history

| Version | Status | Summary | Tag |
|:--|:--|:--|:--|
| 0.1.1.3 | latest / default | BOMBARDINO engine and approved changes; 201/201 tests in both feature modes. | [v0.1.1.3](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.1.3) |
| 0.0.7.12 | stable | Verified 0.0.7.x build; 116/116 tests in both feature modes. | [v0.0.7.12](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.12) |
| 0.0.7.4 | legacy | Native pad LED restoration and the STOP repaint fix; artifacts unchanged. | [v0.0.7.4](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.4) — published |

Full release notes: [CHANGELOG.md](CHANGELOG.md).

## License annotation

ArpeggiGator is licensed **GPL-3.0** (`GPL-3.0-only`); see [LICENSE](LICENSE). The vendored upstream `vendor/mpc-sample-sdk/LICENSE` is an **MIT** license from the upstream SDK; it is left unchanged and is mentioned here only to make the distinction explicit.

- **Verified environment:** firmware-targeted aarch64 MPC Sample emulator and physical MPC Sample hardware.
- **Independent project:** not affiliated with, endorsed by or supported by AKAI Professional.

## Development notes

Interested in the implementation? See the [changelog](CHANGELOG.md) and the [user manual](https://github.com/OSCILLUNE/ArpeggiGator/blob/main/docs/USERS-MANUAL-0.1.1.3.md).

## Contact

Questions, bug reports or feedback: **ArpeggiGator@proton.me**

Built by **[OSCILLUNE](https://github.com/OSCILLUNE)** · [Changelog](CHANGELOG.md) · [License](LICENSE)

License: GNU GPL-3.0 — see [LICENSE](LICENSE).
