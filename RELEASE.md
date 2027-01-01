# Sodium Options for Horizon 1.3.4

This desktop release combines 44 integrations in one native mod for Horizon `nightly-2026-12-30-66610a2` and Minecraft Java Edition 26.4.1.

## Changes since 1.3.1

- Added Atlas-based minimap and world map screens, radar and waypoints. Press **Y** for settings, **M** for the map, **B** to add a waypoint and **U** to see the list.
- Added EMF and ETF resource-pack support with independent switches. More model and texture rules respond to entity data, held items, distance, light and time.
- Expanded Fusion support for continuous, random and scrolling block textures, glow and biome tinting. Applying pack changes triggers a resource reload.
- Added adjustable door, trapdoor and fence gate animations. Collision and interaction remain immediate.
- Added Better Mount HUD and fixed overlapping AppleSkin overlays while riding. Smooth Swapping defaults to 250 ms for new settings. Saved durations are preserved.

## Installation

1. Close Horizon and back up your current mod. Use the matching December 30 desktop runtime.
2. Install **sodium_options.hmod** in Horizon Launcher's native mods directory. Replace the previous copy. Keep one version enabled.
3. Review the source before approving native code, which runs with your account permissions. Build and select the resulting version. Confirm the launcher lists **sodium_options 1.3.4** before opening a world. Leave worlds closed if the launcher warns of a missing mod.

The **Windows x64 ZIP** is an alternative for an isolated launch with the matching cached Horizon native runtime. Read its README before use. The **source ZIP** includes the build instructions and licences. Use **SHA256SUMS.txt** to verify downloads.

## Compatibility

Windows x64 was checked locally. Linux and macOS are untested for this build. The separate [Android preview](https://github.com/badmasti2/sodium-options-horizon/releases/tag/v1.3.1) is unchanged and remains untested on-device.

Java pack support is partial. Fresh Animations 1.11.3 rendered both baby models despite two missing-part warnings. Fusion's native random ordering can differ from Java. ViaFabricPlus is unavailable. See the [API report](https://github.com/badmasti2/sodium-options-horizon/blob/v1.3.4/MISSING_API.md) and [test coverage](https://github.com/badmasti2/sodium-options-horizon/blob/v1.3.4/docs/VERIFICATION.md). This mod is for customization and is not intended to increase FPS.
