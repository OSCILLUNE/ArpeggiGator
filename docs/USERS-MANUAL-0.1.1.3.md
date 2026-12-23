> **Historical manual.** For the current installation and downloads, see the [v0.1.3 manual](USERS-MANUAL-0.1.3.md).

# ArpeggiGator - User Manual / GUI 0.1.1.3


**Version described:** `0.1.1.3` (DEV/card build; the full module list and the SHIFT+DATA engine library)
**UI baseline of the overlay:** tag `v0.0.6.0`, commit `b912eed1028c9b9c54a166b36433cd349e782be0`
**Current source:** branch `feature/0.1.1.3`, files `src/lib.rs`, `src/engine_browser.rs`, `src/splash.rs`, `src/playback.rs`, `src/v8/`
**DEV/card hash:** `1952d7a39976908d5567ef15482504eec87c3a419e9480109b06da161b398fa0`
**Sources:** the 0.0.7.4 manual (kept as `USERS-MANUAL-0.0.7.4.md`, ARCHIVED), the project's working notes and internal specifications, and the source files listed above.
**Purpose:** a user manual. AI test procedures remain in internal QA documentation only and are not part of this public version.
**Scope note:** section 4 (Modes) was carried over from the 0.0.7.4 manual in ASCII and has now been updated with all nine modules and fresh DEV LCD-only captures; the older 1200x650 screenshots remain on disk as archived files only. All unusual glyphs in this manual were replaced by ASCII equivalents.


---


> ### WARNING: Compatibility - read before you insert the card
>
> **TESTED / PROVEN:** the 0.0.7.x line was developed and tested in the virtual MPC Sample emulator (QA/DEV) and confirmed on physical AKAI MPC Sample hardware with **firmware 1.3.0.12** (guard `44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f`). Physical confirmation exists for **0.0.7.4** (DEV/QA emulators and physical hardware, `CHANGELOG.md`) and for **0.0.7.12**, accepted for use with the card after physical testing (internal test records). The 0.0.7.x package ships a `native-audio` build targeted at firmware 1.3.0.12 with hook-signature verification. Emulator audio (`MPC_MOD_FEATURES=emulator-audio`) was used only in experimental phases; the release build uses native audio and is firmware-guarded.
>
> **INFERRED (0.1.1.3):** the author reported that this build "works decently" on the physical MPC. A single consolidated physical ACK for 0.1.1.3 is not recorded in the internal notes, so this is an INFERRED field report, not a formal PROVEN hardware sign-off.
>
> **NOT TESTED:** **No other firmware version**, **no other MPC model**, and **no other operating system or environment** has been tested. A dedicated, consolidated physical acceptance test of 0.1.1.3 is not documented; compatibility outside the documented firmware 1.3.0.12 / MPC Sample combination is **unknown and unverified**.
> **KNOWN ISSUE (emulator only):** In the virtual MPC Sample emulator, the LCD animation may appear to refresh only when a note or sample fires. Pressing and releasing SHIFT forces an immediate repaint.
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
| **B1** (SCREEN 1) | - | **Change mode**: Off -> ARPEGGIATOR -> MELODY -> MUTATOR -> ACCORDATOR -> ORBITATOR -> AUTOKRATOR -> ROTATOR -> T-REX -> BOMBARDINO -> Off |
| **B2** (SCREEN 2) | - | **Parameter 1** - depends on the mode (see the table below). In **Off** the B2 cell shows the version `v0.1.1.3` |
| **B3** (SCREEN 3) | - | **Parameter 2** - depends on the mode; **CANCEL** while the ENGINE LIBRARY menu is open (see 2.1) |
| **DATA** (knob) | turn = **RATE**, press = **HOLD on/off** | press = **open the ENGINE LIBRARY**, turn = **browse**, press = **select** |
| **16 LEVELS** | enter/exit the view (only on the Sample screen) | does not exit the view |
