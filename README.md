<h1 align="center">Filmlight Baselight Student - Colour Grading and Finishing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0969da?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Filmlight Baselight Student - colour grading, scene-referred colour management, timeline grading, render nodes</i></p>

<p align="center"><img src="./assets/cover.png" alt="Filmlight Baselight Student on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Windows Installer</h2>

<p align="center">
  <a href="https://marilynio43.github.io/filmlight-baselight-student/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release
​
* Added ACES 1.3 Output Transform presets to the Colour Space menu, selectable per scene and per timeline.
* Improved playback performance on multi-layer timelines by caching grade node results across adjacent frames.
* Fixed a crash when loading BLG grades that referenced missing LUT files from a network share.
* Added a render node queue view that shows per-frame progress and lets you reorder pending jobs.
* Fixed EXR export writing incorrect alpha channel metadata when the timeline used a non-square pixel aspect.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-17 | ACES 1.3 presets, render queue view, EXR metadata fix |
| 2026.1 | 2026-01-20 | Grade node caching, BLG load crash fix, LUT path handling |
| 2025.4 | 2025-11-11 | Scene-referred timeline export, scopes refresh rate, Windows 11 fixes |
| 2025.3 | 2025-09-02 | Non-linear timeline grading, colour space conversion fixes, faster cache build |
| 2025.2 | 2025-06-24 | Render node submission, EXR and DPX export, project backup tool |

## Core features
​
* Scene-referred colour management with per-scene and per-timeline colour space assignment.
* Non-linear timeline grading with grade nodes, layer stacks, and tracking linked to shots.
* Baselight grade (BLG) import and export for round-tripping grades between workstations.
* Render node submission from the Windows workstation to queue-based background rendering.
* ACES and wide gamut workflow support with selectable input and output transforms.
* Scopes, histogram, and false colour views docked alongside the grade workspace.
* Project and grade backup tooling writing to local or network paths.

## Migration from previous versions

Version 2026.2 changes how colour space presets are stored: ACES 1.3 transforms replace the older ACES 1.1 entries, and any project that referenced the old presets is mapped to the nearest 1.3 equivalent on first open. Grade caches from 2025.x are invalidated and rebuild on first playback, and the LUT search path now resolves relative to the project folder before checking the shared network location.

To upgrade, close Baselight Student and back up your projects folder and the Baselight preferences directory under `%APPDATA%`. Run the 2026.2 installer over the existing installation, then open each active project once so colour space presets are remapped and caches rebuild. If you kept custom LUTs in the old shared path, verify the new relative path resolves before starting a render.

## FAQ

### Can I open grades saved in the full Baselight?

Yes. BLG files written by the full Baselight application load in Baselight Student, provided the referenced LUTs and colour space presets are available on the Windows machine.

### Do render nodes need a separate licence?

Render node submission from Baselight Student uses the same queue the full Baselight render nodes read from. Node licensing is handled separately by Filmlight and is not included with the Student install.

### Why did my grade cache rebuild after upgrading?
​
Caches from 2025.x releases are keyed to the old colour space preset set. Version 2026.2 invalidates them so grades render against ACES 1.3 transforms, and they rebuild during first playback.

### Can I keep two versions installed side by side?

Not recommended. Both versions share the preferences directory and project database location, so the older install will see remapped presets it cannot interpret correctly. Upgrade in place.

## Notes

Baselight, Filmlight, and ACES are trademarks of their respective owners. Baselight Student is distributed by Filmlight. Feature availability and behaviour may differ between releases and Windows builds.

<!-- m:7d923827bd -->
