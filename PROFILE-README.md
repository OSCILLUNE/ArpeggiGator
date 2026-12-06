<div align="center">

# OSCILLUNE 🐊

**AKAI MPC Sample modding, arpeggiator tools and live techno jams.**

[ArpeggiGator](https://github.com/OSCILLUNE/ArpeggiGator) · [User manual](https://oscillune.github.io/ArpeggiGator/) · [YouTube](https://www.youtube.com/@oscillune)

[♥ Sponsor on GitHub](https://github.com/sponsors/OSCILLUNE) · [☕ Ko-fi](https://ko-fi.com/arpeggigator)

</div>

---

## Featured project — ArpeggiGator

**ArpeggiGator** is an open-source **AKAI MPC Sample** arpeggiator mod: nine musical engines
(`ARPEGGIATOR` · `MELODY` · `MUTATOR` · `ACCORDATOR` · `ORBITATOR` · `AUTOKRATOR` · `ROTATOR` · `T-REX` · `BOMBARDINO`) inside **16 Levels**,
firmware-guarded SD-card autorun with volatile `/run` runtime setup + `ExecStopPost` pad cleanup, stock workflow preserved.

<strong style="color:#dc2626">NEW! Now works on BOTH AKAI MPC Sample firmware 1.4 (1.4.0.8) and 1.3 (1.3.0.12) in one universal package!</strong>

- [Source code](https://github.com/OSCILLUNE/ArpeggiGator)
- [v0.1.2.1 release — latest / default (universal 1.4.0.8 + 1.3.0.12 SD-card ZIP + emulator .so)](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.2.1) (`arpeggigator-v0.1.2.1.zip`: `8dc93dbb8f487ce78c47e887f5c94a6d733781a03bd53927da1bc063201e31cc`; `-lab.so`: `772910c98267d16c10a94602107585fdda245e8d6cd677e31788f59c21fd69cc`)
- [v0.1.1.3 release — previous (1.3.0.12 only)](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.1.1.3)
- [v0.0.7.12 release — stable (1.3.0.12 only)](https://github.com/OSCILLUNE/ArpeggiGator/releases/tag/v0.0.7.12)
- [User manual / website](https://oscillune.github.io/ArpeggiGator/)

**BETA software** — verified in both 1.4.0.8 and 1.3.0.12 QA emulators (`205/205` unit tests, `20/20` package verifier) and confirmed on physical AKAI MPC Sample hardware. Back up your entire original SD card and all projects before installing.

> ### ⚠️ Compatibility — read before you insert the card
>
> **TESTED (`v0.1.2.1`):** Developed and verified in BOTH QA emulator environments (**1.4.0.8** guard `2b1ce171e951c90bf08cf375d7db9065f1782745b07a436bb2d22fdaabba0af0` and **1.3.0.12** guard `44507c7a7d3029c411b2e3780ea286ca3e08b7e3ffd7b5047d52f73bf5299d1f`) and confirmed working on physical AKAI MPC Sample hardware. On **1.4.0.8**, extract **all** ZIP files (`autorun/` + root `autorun.sh`) to the SD card root, enable **MIDI Config (`SHIFT + PAD 8`) → Dev Enhancements (Beta) → Developer Mode**, perform a **full reboot**, and accept `autorun.sh` (`Yes`).
>
> **NOT TESTED:** **No other firmware version** (`1.4.0.8` and `1.3.0.12` only), **no other MPC model**, and **no other operating system or environment** has been tested. Compatibility outside those environments is unknown and unverified.
>
> **BEFORE YOU INSERT THE CARD:** make a complete backup of your **entire original SD card** and **all your projects** to a computer. If the card already has `autorun/` or `autorun.sh`, back it up and remove it first — do not merge.
>
> This is **BETA software**, unofficial and provided **"AS IS"**, entirely at your own risk (`GPL-3.0-only`).

> ArpeggiGator is not affiliated with, endorsed by or supported by AKAI Professional.

<!-- YT-WIDGET:START -->
**Latest videos — [OSCILLUNE on YouTube](https://www.youtube.com/@oscillune)**

<table><tr>
<td align="center"><a href="https://www.youtube.com/watch?v=mH8SURQ0RRU"><img src="https://i.ytimg.com/vi/mH8SURQ0RRU/hqdefault.jpg" alt="AUTOKRATOR - AKAI MPC SAMPLE 1.3 &amp; 1.4 Firmware Test with ArpeggiGator update v0.1.2.1" width="180"><br><sub>AUTOKRATOR - AKAI MPC SAMPLE 1.3 &amp; 1.4 Firmware Test w</sub></a></td>
<td align="center"><a href="https://www.youtube.com/watch?v=AzDIfSVc5CU"><img src="https://i.ytimg.com/vi/AzDIfSVc5CU/hqdefault.jpg" alt="MPC Sample FIRMWARE 1.4 &amp; 1.3: ONE Mod, NINE Engines! - NEW ApreggiGator 0.1.2.1 for AKAI MPC SAMPLE" width="180"><br><sub>MPC Sample FIRMWARE 1.4 &amp; 1.3: ONE Mod, NINE Engines! </sub></a></td>
<td align="center"><a href="https://www.youtube.com/watch?v=-Br9-3fAZzo"><img src="https://i.ytimg.com/vi/-Br9-3fAZzo/hqdefault.jpg" alt="AKAI MPC Sample Firmware 1.4 + 1.3: NEW ArpeggiGator Mod Update! Now Works on BOTH Firmwares!" width="180"><br><sub>AKAI MPC Sample Firmware 1.4 + 1.3: NEW ArpeggiGator M</sub></a></td>
</tr></table>
<!-- YT-WIDGET:END -->

## Contact

Questions and feedback: **ArpeggiGator@proton.me**

Built by OSCILLUNE · [Sponsor](https://github.com/sponsors/OSCILLUNE) · [Ko-fi](https://ko-fi.com/arpeggigator) · [License (GPL-3.0)](LICENSE)
