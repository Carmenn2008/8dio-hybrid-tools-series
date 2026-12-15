<h1 align="center">8dio Hybrid Tools Series - Cinematic Trailer Hit Libraries on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat" alt="Release 2026"></p>

<p align="center"><i>8dio Hybrid Tools Series - hybrid trailer hits, cinematic risers, ensemble grooves, film scoring</i></p>

<p align="center"><img src="./assets/cover.png" alt="8dio Hybrid Tools Series on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Run the Setup</h2>

<p align="center">
  <a href="https://carmenn2008.github.io/8dio-hybrid-tools-series/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-microphone Mixer Snapshot system so trailer hit balances can be recalled across projects without reloading instruments.
* Fixed a groove engine drift that occurred when tempo ramps crossed 120 BPM during sustained ensemble patterns.
* Improved disk streaming for the riser articulations, cutting first-note latency by roughly 40 percent on 7200 RPM drives.
* Replaced the legacy NKI browser with the unified Library Manager, which scans KONTAKT content folders and flags missing samples on load.
* Removed the 32-bit VST2 installer components; the package now ships VST3 and standalone builds only.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 7.4.0 | 2026-02-11 | Mixer snapshots, faster riser streaming, VST3 only |
| 7.3.2 | 2025-11-19 | Groove tempo drift fix, Manager rescan bug |
| 7.3.0 | 2025-09-03 | New ensemble groove set, hit round-robin expansion |
| 7.2.1 | 2025-06-24 | Sample path repair, installer rollback handling |
| 7.2.0 | 2025-04-08 | Library Manager, unified NKI browser, zone purge |
​
## Core features

* Layers sub, mid and high impact hits into single playable trailer bursts.
* Ships tempo-synced riser articulations that follow host automation curves.
* Provides ensemble groove patterns with per-part microphone control.
* Includes a Mixer Snapshot system for recalling hit balances across sessions.
* Supports round-robin hit variation to avoid repeated transient playback.
* Runs as VST3 and standalone builds alongside KONTAKT content libraries.
* Offers zone purge and batch sample path repair from the Library Manager.

## Migration from previous versions

Version 7.4 drops the 32-bit VST2 installer and the legacy NKI browser, so projects saved with the old browser favorites will not restore their custom library view. Mixer settings stored in the old global config file are read once and converted into the new snapshot format, but the original file is left untouched as a backup. Any groove patterns edited before 7.3 keep their MIDI data, though tempo-ramp behavior now follows the corrected engine.

Before upgrading, open the Library Manager in your existing install and export your Library Manager favorites and Mixer presets to a folder outside the plugin directory, for example Documents\8dio Hybrid Tools Backup. Run the 7.4 installer as administrator, then use Import Settings in the Library Manager to load the exported files and re-point any relocated sample folders. Keep the 7.3 installer available until you have confirmed that every project opens with the expected hit balances.

## FAQ
​
### Does the Mixer Snapshot system cover all Hybrid Tools Series volumes in one file?

Snapshots are stored per instrument instance, so a hit patch and a riser patch saved at the same time produce two separate snapshot entries. A combined snapshot can be assembled from the Library Manager preset panel.

### Can I keep using the old NKI browser favorites after the browser was removed?
​
No direct importer exists, but the Library Manager reads KONTAKT content folder listings, so previously favorited libraries reappear once their folders are added to the scan path. Custom user browser views are not carried over.

### Why does the groove engine no longer accept tempo ramps above 120 BPM on older patterns?

The corrected engine evaluates ramps against the pattern grid instead of a fixed threshold. Patterns written under 7.3 may need their ramp points nudged one grid division later to sound identical.

### Are the legacy VST2 plugin files still supported if a host has not moved to VST3?

Hosts that only load VST2 cannot run 7.4. Keep 7.3 installed side by side until the host adds VST3 support, then remove the older plugin folder to avoid duplicate entries.

## Notes

8dio and Hybrid Tools are trademarks of their respective owners. KONTAKT is a registered trademark of Native Instruments. This page describes Windows 10 and Windows 11 releases of the Hybrid Tools Series installer and is not affiliated with the trademark holders.

<!-- m:f0aae37d21 -->

