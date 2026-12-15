<h1 align="center">Ardour 8 - Multitrack Audio Editing and Mixing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-4c9a2a?style=flat" alt="Version 2026"></p>

<p align="center"><i>Ardour 8 - multitrack audio editor, DAW for Windows, plugin host, audio routing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ardour 8 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://saurabhdesign6.github.io/ardour-8/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added per-session Lua scripting hooks for batch renaming of regions and route automation in the Mixer.
* Fixed a playback glitch in sessions with more than 96 mono tracks when using the Windows WASAPI backend.
* Improved plugin scanning so VST3 bundles with missing sidechain descriptors no longer stall the initial scan.
* Removed the legacy JACK-only routing preset from the Audio Setup dialog on Windows.
* Updated the bundled LV2 and VST3 build toolchains to the current stable releases, with smaller plugin cache files.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 8.12 | 2026-01-14 | Lua session hooks, WASAPI playback fix, faster plugin scan |
| 8.11 | 2025-11-27 | Region rename batch, mixer automation copy, VST3 cache fix |
| 8.10 | 2025-10-09 | Export dialog presets, MIDI clock drift fix, theme contrast |
| 8.9 | 2025-08-22 | Loop range editing, undo history limit, plugin reset |
| 8.8 | 2025-07-04 | Latency compensation for buses, gridded snap fix |

## Core features

* Records and plays back multitrack sessions with sample-accurate transport and punch in/out.
* Routes audio through arbitrary buses, inserts, and sends with a full mixer strip per route.
* Hosts LV2, VST3, and LV2 instrument plugins, with per-plugin latency compensation.
* Edits audio and MIDI non-destructively using region gain, fades, and automation lanes.
* Exports stems and full mixes to WAV, FLAC, OGG, and MP3 with configurable dithering.
* Synchronizes to external MIDI clock and timecode, and acts as a timecode slave.
* Supports separate keyboard shortcuts, monitor section, and cue monitoring for large sessions.

## Migration from previous versions

Ardour 8 reads sessions saved by Ardour 7 on Windows without a conversion step, but the session archive format and the plugin cache moved to new locations under the user profile. The legacy JACK-only routing preset was removed from the Audio Setup dialog, and sessions that relied on it need their Audio Setup configuration re-selected. Stereo panning settings saved in Ardour 6 and earlier are not imported and must be reset manually. Sidechain configurations saved with VST2 plugins are not carried over to VST3 scans, so check plugin routing on first open.

Before upgrading, copy your Ardour 7 sessions folder and your shortcuts file to another drive on Windows, then run the Ardour 8 installer and launch it once. The first launch prompts to import existing configuration from the old profile directory; accept the import and confirm the audio backend under Audio Setup. Open one session from Ardour 7 and check plugin state, tempo map, and export presets before deleting the backup.
​
## FAQ

### Which audio backends are supported on Windows?
Ardour 8 on Windows ships with WASAPI and ASIO backends and can also run through the JACK for Windows server. The backend is selected per session in Audio Setup, not in the project settings.

### Can Ardour 8 open sessions saved by Ardour 7?
Yes. Ardour 8 loads Ardour 7 sessions directly as long as they use the same audio backend type. Sessions from Ardour 6 and earlier load in compatibility mode with some panning settings reset.
​
### How does Ardour 8 handle VST2 and LV3 plugin migration?
Existing VST2 plugins remain usable in Ardour 8 and are still scanned, but new projects default to LV2 and VST3. You can re-scan plugin folders from Preferences > Plugins whenever a plugin bundle is installed.

### Where are Ardour 8 sessions and configuration stored on Windows?
Sessions live in the folder you choose at creation, while configuration files, plugin cache, and shortcut maps are kept under your user profile in the AppData directory for Ardour 8.

## Notes

Ardour is a project of the Ardour community and is distributed under the GPL. Windows builds are prepared by the Ardour project. Windows, ASIO, and VST are trademarks of their respective owners. Plugin compatibility depends on the plugin vendor's build.

<!-- m:0425e9b954 -->
