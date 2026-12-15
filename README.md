<h1 align="center">Newbluefx Totalfx - GPU Video Effects Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-6366f1?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Newbluefx Totalfx - video effects plugins, GPU filters, OFX host support, real-time preview</i></p>

<p align="center"><img src="./assets/cover.png" alt="Newbluefx Totalfx on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Download Button</h2>

<p align="center">
  <a href="https://codebearnet984.github.io/newbluefx-totalfx/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added 18 new GPU-accelerated transitions to the Transitions library, including light leaks, film burn, and shutter wipe presets.
* Improved real-time preview rendering on 4K timelines by moving scene analysis to the GPU pipeline, cutting scrub latency by roughly 30 percent.
* Fixed a crash in the OFX plugin host when loading a project that referenced a missing third-party OFX bundle.
* Updated the bundled OFX host to version 1.5.2 and refreshed GPU driver validation for the latest NVIDIA and AMD Windows releases.
* Removed the legacy 32-bit effects preview module; all previews now run through the unified 64-bit renderer.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.3 | 2025-11-18 | 18 new GPU transitions, faster 4K preview, OFX host update |
| 2025.2 | 2025-09-02 | Color grading panel rework, HDR preview fixes, faster preset search |
| 2025.1.1 | 2025-07-21 | Hotfix for missing OFX bundles, renderer stability patch |
| 2025.1 | 2025-06-10 | New filter browser, batch preset export, GPU memory handling |
| 2024.4 | 2025-03-04 | 40 new filters, timeline snapping fixes, codec decoding update |

## Core features

* Ships 300+ GPU-accelerated filters and transitions covering color correction, keying, blur, glow, and stylized looks.
* Runs as an OFX plugin host so effects work inside compatible video editors on Windows.
* Renders real-time previews on the GPU without a separate transcode step.
* Organizes effects in a searchable filter browser with categories, favorites, and custom collections.
* Supports preset save and export across projects, with batch preset transfer between machines.
* Handles HDR and 10-bit footage in preview and render paths.
* Includes keyframeable parameter controls with curve editing for each effect.

## Migration from previous versions

Projects created in 2024.x open in 2025.x with their effect chains intact, but the legacy 32-bit preview module is gone, so any preset that referenced it is remapped to the 64-bit renderer on first load. Custom effect collections and favorites moved from the old sidebar index to a new browser database, and the previous OFX bundle cache location under the user profile is no longer read.

Before upgrading, export your preset collections to a `.nbpreset` file and copy your project folders. After installing 2025.3, use the preset import command in the filter browser to reload the exported file, then open a recent project once to confirm effect chains resolve correctly. Keep the 2024.4 installer available until that check passes.
​
## FAQ

### Which video editors recognize the OFX plugin bundle?

Any editor on Windows that supports OFX plugin hosts can load the bundle, including the common NLE and compositing applications that expose an OFX scan path. Point the host at the installed plugin folder and rescan.

### Do my saved presets carry over between major versions?

Presets export as `.nbpreset` files and import cleanly into 2025.x. Presets that used the retired 32-bit preview module are remapped automatically the first time they load.

### Why does preview performance drop on long timelines?

Preview rendering depends on GPU memory available for cached frames. Reduce the preview resolution or clear the frame cache from the render settings panel, then restart the preview.

### Can I run the effects on a workstation without a discrete GPU?

Integrated GPUs can render most filters at reduced preview resolution, but some heavy transitions require a discrete GPU. The filter browser flags effects that exceed the detected GPU capability.
​
## Notes

NewBlueFX and TotalFX are trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. Plugin host support and editor compatibility depend on the third-party application in use.

<!-- m:9480527454 -->

