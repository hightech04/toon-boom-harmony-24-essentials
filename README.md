<h1 align="center">Toon Boom Harmony 24 Essentials - 2D Animation and Rigging Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1f6feb?style=flat" alt="Version 2026"></p>

<p align="center"><i>Toon Boom Harmony 24 Essentials - 2D animation software, frame-by-frame animation, rigging tools, camera workspace</i></p>

<p align="center"><img src="./assets/cover.png" alt="Toon Boom Harmony 24 Essentials on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Click to Install</h2>

<p align="center">
  <a href="https://hightech04.github.io/toon-boom-harmony-24-essentials/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a node-based camera view in the Compositing workspace so camera moves can be previewed without leaving the scene.
* Fixed a crash when importing multi-layer PSD files whose layer names contained square brackets.
* Improved playback performance on scenes with more than 40 drawing layers by caching exposed frames during scrubbing.
* Removed the legacy Sound Scrubbing preference panel; audio sync options now live under Edit > Preferences > Audio.
* Updated the bundled FFmpeg libraries to 7.1 for H.264 and ProRes export.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 24.0.3 | 2026-02-11 | Camera node view, PSD import crash fix, faster scrubbing |
| 24.0.2 | 2026-01-20 | Audio preferences relocation, FFmpeg 7.1, timeline snap fixes |
| 24.0.1 | 2025-12-09 | Rig deformation fixes, Brush Tool pressure curve editor |
| 24.0.0 | 2025-11-18 | New file format, reworked camera workspace, rigging presets |
| 23.3.4 | 2025-09-30 | Stability fixes, SVG export corrections, font handling |
​
## Core features

* Draw vector and bitmap artwork with pressure-sensitive brushes, pencil lines, and textured fills.
* Build character rigs with bone deformation, cut-out hierarchies, and reusable rig presets.
* Animate frame by frame with onion skinning, exposure sheet timing, and drawing substitution.
* Composite scenes in a node-based workspace with camera moves, multiplane layers, and depth of field.
* Export to MP4, MOV, image sequences, and PSD layer stacks from the same scene.
* Sync dialogue and effects against imported WAV and MP3 audio tracks on the timeline.
* Work with 12-field and 16-field camera setups and switch field size per scene.

## Migration from previous versions

Version 24 introduces the HMY24 scene format. Scenes saved in 23.x open in read-only compatibility mode until you use File > Save As to write them in the new format, and the old .hmx project container is no longer accepted. The Sound Scrubbing panel has been retired, so any audio sync settings you had there must be re-entered under Edit > Preferences > Audio. Custom tool presets stored in the user profile folder are carried over automatically on first launch.

Before upgrading, open each active production in 23.x and use File > Export > Scene Package to create a backup archive, then copy your user profile folder from `%APPDATA%\Toon Boom Animation\Harmony` to a safe location. Install version 24 over the existing install, launch it once to let the preset migration run, and verify brush and rig presets in Preferences before reopening scenes. If you keep multiple versions on one machine, install 24 to a separate directory so the 23.x file associations remain intact.

## FAQ

### Can I open scenes created in Harmony 23 after updating to version 24?

Yes, but they load in read-only compatibility mode. Use File > Save As to convert them to the HMY24 format before editing, and keep the original file until the conversion is verified.

### Where did the Sound Scrubbing settings go?

The dedicated panel was removed in 24.0.2. The same options, including frame offset and waveform scaling, are now under Edit > Preferences > Audio.

### Does the Essentials edition support node-based compositing?

Yes. The Compositing workspace includes the node view, camera nodes, and multiplane layers. Advanced effects nodes that require the Premium edition are listed but disabled.
​
### How do I move my custom brushes to a new Windows machine?

Copy the `Brushes` folder from `%APPDATA%\Toon Boom Animation\Harmony` on the old machine into the same path on the new one, then restart Harmony so the brush library rescans.

## Notes

Toon Boom Harmony is a trademark of Toon Boom Animation Inc. This page describes the Essentials edition for Windows and is maintained independently of the vendor. Feature availability and file compatibility follow the official release notes for each version.

<!-- m:c1f1b26b2e -->
