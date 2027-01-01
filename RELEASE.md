# Sodium Options for Horizon 2.0.1

**Desktop release for Horizon 26.4.1 · nightly-2026-12-30-66610a2**

Download **sodium_options.hmod** for Windows x64, Linux x86-64 or macOS (Intel and Apple Silicon). The optional Windows x64 ZIP contains precompiled libraries for an existing matching Horizon native runtime. The [Android preview](https://github.com/badmasti2/sodium-options-horizon/releases/tag/mobile-v2.0.1) runs separately and supports fewer features.

## Changes since 1.3.4

- Ten more integrations bring the total to 54. The additions are voice chat, Zoomify, Freecam, Bobby, a JEI-style recipe browser, Falling Leaves, Replay Studio, Armor HUD, Capes and Flowing Capes.
- Press **V** with voice chat enabled to open its new menu. Configure microphone and speaker devices, volume, gain, activation and hotkeys. On compatible servers you can manage groups and individual player volumes.
- Updates to connected textures, entity resource packs, grass transitions, HUD layouts and settings. The public archive includes original voice UI artwork and omits private Java textures.

## Installation

1. Back up your saves and previous mod. Close the game. Use the matching Horizon version above.
2. Place one copy of the unopened desktop archive in the instance’s `horizon-native-mods` folder. Enable `mod.sodium_options:true` in `horizon-mods.txt` without removing other entries.
3. Review the native source before trusting it. Let the launcher build and select the mod. Confirm it lists `sodium_options 2.0.1` before opening a save. Stop if Horizon warns that a mod is missing.

## Verification and limits

Windows x64 passed focused in-game checks and 357 automated tests. Linux and macOS passed Rust compilation checks only and remain untested in-game. Live multiplayer voice has not been verified. Group screens require a compatible voice server. The voice engine lacks noise suppression, automatic gain control, automatic speech detection and recording. Reduced 3D audio uses stereo narrowing.

Integrations use Horizon’s available hooks. Replay Studio uses its own format, and the shader menu requires Horizon-compatible packs. This mod does not aim to increase FPS.

[Build instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v2.0.1/docs/BUILD.md) · [Credits and licences](https://github.com/badmasti2/sodium-options-horizon/blob/v2.0.1/docs/LICENCES.md) · [Known limitations](https://github.com/badmasti2/sodium-options-horizon/blob/v2.0.1/MISSING_API.md)
