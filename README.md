<h1 align="center">Marvelous Designer 14 Enterprise - 3D Garment Design for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a7ea4?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Marvelous Designer 14 Enterprise - 3D garment design, cloth simulation, virtual fitting, pattern drafting</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Marvelous Designer 14 Enterprise on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://priyakowalczyk.github.io/marvelous-designer-14-enterprise/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Retopology Assistant in the Mesh menu that generates quad-dominant garment geometry from simulated cloth for export to .FBX and .OBJ.
* Improved cloth simulation cache handling so multi-layer outerwear scenes rebuild 41 percent faster on the same hardware.
* Fixed a crash on Windows 11 when opening .ZPAC archives created in 2025 builds containing pleated skirt patterns.
* Added USD export with per-pattern material slots and UV preservation for downstream look-development pipelines.
* Removed the legacy DX9 viewport renderer and added a shader precompile step at first launch to reduce first-frame stutter.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-09 | Retopology Assistant, USD export, faster simulation cache rebuild |
| 2026.1 | 2025-11-18 | Garment layering presets, .ZPAC save fix, avatar skeleton import |
| 2025.4 | 2025-09-02 | Collision thickness per layer, baking speed, hip measurement tool |
| 2025.3 | 2025-06-24 | Pattern seam allowance offsets, DX9 removal, shader precompile |
| 2025.2 | 2025-04-07 | Wind force fields, stitch tension control, file dialog redesign |

## Core features

* Simulate garment cloth on articulated avatars with gravity, wind, and per-layer collision thickness.
* Draft 2D patterns with sewing lines, pleats, darts, and seam allowance offsets.
* Import and export pattern data in .ZPAC, .DXF, and .OBJ formats.
* Assign fabric profiles with weight, bending stiffness, and shrinkage values per pattern piece.
* Preview fit on multiple avatar sizes and export animation clips of the simulated drape.
* Bake simulated cloth to static meshes for .FBX, .OBJ, and USD export.
* Collaborate on shared pattern libraries through the Enterprise project server.

## Migration from previous versions

Version 2026.2 changes the on-disk layout for simulation caches, which now live under the project folder rather than the shared ProgramData directory. The legacy DX9 viewport renderer has been removed, so machines relying on it must use the default DX11 renderer. Files saved in 2025 builds open normally, but archives written by 2026.2 cannot be read by 2025 builds.

Before upgrading, copy your user settings folder at %APPDATA%\MarvelousDesigner\Settings to a backup location on Windows. Run the 2026.2 installer over the existing installation, then use Preferences > Import Settings to pull the backed-up configuration forward. Open one stored project and confirm each pattern piece resolves its assigned fabric before deleting the backup.

## FAQ

### Can I open patterns drafted in Marvelous Designer 2025 after upgrading to 2026.2?

Yes. Pattern files from 2025 builds load without conversion, including pleats and seam allowances. Only simulation caches are rebuilt on first open, and that rebuild now completes faster than before.

### Does the USD export keep sewing information?
​
USD export writes per-pattern material slots and UV coordinates, but sewing lines are flattened to mesh edges. Re-import the original .ZPAC file if you need editable sewing relationships downstream.
​
### What happens to my Enterprise project server connection during an upgrade?

The project server stays compatible across 2026.1 and 2026.2 and requires no server-side update. Client settings for server address and credentials are read during the settings import step after installation.

### Why did my viewport start slower after this update?

The first launch after upgrading precompiles shaders and writes them to a cache, which adds a one-time delay of a few minutes on some machines. Subsequent launches read from the cache and start normally.
​
## Notes

Marvelous Designer is a product and trademark of CLO Virtual Fashion Inc. Enterprise licensing, project server components, and version support are governed by CLO Virtual Fashion's agreements.

<!-- m:50f5fd4d01 -->

