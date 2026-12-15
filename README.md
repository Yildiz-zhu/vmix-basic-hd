<h1 align="center">Vmix Basic HD - Live Video Mixing and Broadcast Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7e57c2?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Vmix Basic HD - live video mixer, broadcast software, multi-camera production, streaming encoder</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vmix Basic HD on Windows, reference page banner" width="100%"></p>

<h2 align="center">Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://yildiz-zhu.github.io/vmix-basic-hd/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added support for four NDI inputs in the same preset, with automatic source naming in the Inputs panel.
* Fixed a crash when switching between 1080p50 and 720p60 output formats while a stream was active.
* Improved audio mixer latency by roughly 40 ms on USB audio interfaces during recording to MP4.
* Removed the legacy DirectShow capture path from Settings > Devices, leaving WDM and NDI capture.
* Updated the bundled FFmpeg encoder to version 7.1, adding AV1 output for local recording profiles.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 27.1.2 | 2026-02-11 | Four NDI inputs, FFmpeg 7.1, audio latency fix |
| 27.1.0 | 2026-01-28 | AV1 recording profiles, WDM device detection, UI scaling |
| 27.0.4 | 2025-12-09 | Stream reconnect logic, overlay title presets, crash fixes |
| 27.0.0 | 2025-11-18 | New presets format, four-input mixing, redesigned Inputs panel |
| 26.4.3 | 2025-09-30 | SRT output stability, clip playback timing, audio sync repair |

## Core features

* Mix up to four camera, NDI, and screen capture inputs into a single output.
* Route audio through the internal mixer with per-input faders and independent mute.
* Build overlay graphics with the built-in title designer and PNG alpha layers.
* Stream to RTMP, RTMPS, and SRT destinations while recording locally to MP4 or MKV.
* Record the full program output and individual inputs to separate files in one pass.
* Control transitions, cuts, and input selection from a MIDI controller or shortcut key set.
* Save and reload complete production setups as .vmix preset files.
* Monitor program, preview, and multiview outputs across multiple displays.

## Migration from previous versions

Version 27 replaces the older XML preset format with the .vmix preset format, and the four input limit is enforced per preset rather than per session. Presets saved before version 27.0.0 will not load directly, and the DirectShow capture option has been removed from Settings > Devices, so any device entries referencing it need to be reassigned to WDM or NDI.
​
Before upgrading, open version 26 and export each active preset through File > Export Preset to back up the configuration, then copy the contents of %APPDATA%\vMix to a separate folder on Windows. Install version 27, run File > Import Legacy Preset on each backup, reassign any capture devices in Settings > Devices, and confirm the audio routing in the mixer before going live.

## FAQ

### Can Vmix Basic HD run multiple outputs at once?

Yes. The program output can be streamed and recorded simultaneously, and a second output can be sent to a separate display or NDI destination while the primary stream continues.

### What happens to recordings if a stream drops mid-broadcast?
​
Local recording continues on its own pipeline, so the MP4 or MKV file is written to completion even when the RTMP or SRT connection reconnects. Version 27.0.4 added automatic reconnect attempts for dropped streams.

### Does Vmix Basic HD require a separate license for each machine?

Yes. The license key activates one Windows machine at a time, and moving the key to another machine requires deactivation through the Help > License menu on the original install first.

### Which capture cards work with the WDM capture path?

Any card exposing a standard WDM driver on Windows, including common USB 3.0 capture devices, appears under Settings > Devices. Cards that only ship DirectShow drivers need a WDM driver update from the vendor.
​
## Notes

Vmix Basic HD is a product of StudioCoast Pty Ltd. Windows is a trademark of Microsoft Corporation. Version numbers and dates listed here reflect published release notes and may differ from builds distributed through other channels.

<!-- m:3932d23121 -->
