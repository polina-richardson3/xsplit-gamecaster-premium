<h1 align="center">Xsplit Gamecaster Premium - Gameplay Streaming and Recording Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><i>Xsplit Gamecaster Premium - gameplay streaming, scene overlays, chat integration, screen recording</i></p>

<p align="center"><img src="./assets/cover.png" alt="Xsplit Gamecaster Premium on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://polina-richardson3.github.io/xsplit-gamecaster-premium/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a scene overlay editor that supports PNG, WebP and animated GIF sources with per-source opacity and hotkey binding.
* Fixed an audio desync issue where game capture audio drifted from webcam audio after streams longer than 90 minutes.
* Improved encoder initialization time on the DirectX 11 capture path, cutting first-frame latency by roughly 40 percent.
* Updated the bundled chat integration to support Twitch event subscriptions and YouTube live chat moderation actions from inside the overlay dock.
* Removed the legacy MP4 muxer options panel; recording now defaults to fragmented MP4 with automatic crash recovery.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-09 | Overlay editor with animated sources, audio sync fix |
| 2026.1 | 2026-01-12 | Twitch event subscriptions, fragmented MP4 recording |
| 2025.4.2 | 2025-11-18 | Hotkey conflict fix, NVENC preset refresh |
| 2025.4.1 | 2025-10-27 | Webcam color correction, chat dock theming |
| 2025.4 | 2025-10-06 | Scene transitions, Gamecaster Audio Mixer revamp |

## Core features

* Capture gameplay from full screen, window, or a specific DirectX or Vulkan process.
* Compose scenes from game capture, webcam, image, text, and browser overlay sources.
* Stream to Twitch, YouTube, and custom RTMP endpoints with per-target encoder presets.
* Display live chat in a resizable dock with moderation and highlight actions.
* Record locally to fragmented MP4 or MKV with crash recovery and chapter markers.
* Adjust game, microphone, and system audio independently through the built-in mixer.
* Bind scene switches, mute toggles, and recording start and stop to global hotkeys.
* Import and export scene collections and encoder profiles as portable files.

## Migration from previous versions

Scenes and profiles created in 2025.4 and earlier are still readable, but the legacy muxer settings panel has been removed and any custom MP4 options stored there are now ignored. Scene collections keep their export format, while the old `Codec.xml` encoder profile file is replaced by the new profile store under `%APPDATA%\Xsplit\Gamecaster\profiles`.

Before installing, open Settings, then Backup, and export your scene collection and a copy of the `profiles` folder. Run the 2026.2 installer, and when it prompts, point the import dialog at the exported scene collection file; the installer converts legacy encoder settings automatically. Keep the backup until you have verified your overlay sources and hotkeys after the first launch.

## FAQ

### Do my existing RTMP stream targets carry over after the upgrade?

Custom RTMP targets are migrated by the installer and appear under Stream Outputs with the same keys. Verify the endpoint URL and stream key once, since keys are not revalidated during import.

### Why does the overlay editor show some PNG sources as missing?

Animated PNG files that were referenced from a legacy single-file scene collection need their path re-linked. Re-add them from the overlay editor, or restore them from the scene collection export taken before the update.

### Can I run Gamecaster and capture from the same machine in one session?
​
Yes, local recording and streaming to one target can run at the same time. Recording runs on a separate encoder instance, so a streaming outage does not stop the local file.

### How are hotkey conflicts handled when two scenes use the same key?

The editor flags the conflict with a warning badge and blocks saving until one binding changes. Existing scenes with duplicate bindings are migrated by clearing the second binding and listing it in the post-upgrade report.

## Notes
​
Xsplit Gamecaster Premium is a commercial product of SplitmediaLabs Limited. Windows is a trademark of Microsoft Corporation. Twitch and YouTube are trademarks of their respective owners. Version numbers and dates listed above reflect this distribution's release history.

<!-- m:9d7ceff1af -->
