# Sodium Options for Horizon

Sodium-style video settings, a searchable Mods screen, shader and LOD controls, and everyday HUD and inventory improvements in one native Horizon mod. The interface is written in Rust and uses Horizon’s renderer and settings.

**Version 1.1.1** · **Windows x64** · **Horizon nightly-2026-12-30-66610a2** · **Minecraft Java Edition 26.4.1**

[Download the launcher mod](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium_options.hmod) · [Windows x64 ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium-options-horizon-1.1.1-windows-x64.zip) · [Source ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium-options-horizon-1.1.1-source.zip) · [Checksums](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/SHA256SUMS.txt)

![Sodium-style video settings in Horizon](docs/video.png)

## Installation

1. In [Horizon Launcher](https://playhorizon.dev/download), prepare `nightly-2026-12-30-66610a2` using your own game files. Close the game. On upgrade, back up your saves and move the previous mod outside the instance.
2. Download [sodium_options.hmod](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium_options.hmod) and compare its SHA-256 with [SHA256SUMS.txt](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/SHA256SUMS.txt). In PowerShell, run `Get-FileHash .\sodium_options.hmod -Algorithm SHA256`.
3. Open the instance folder containing `options.txt`. Place the unopened archive in `horizon-native-mods`. Keep one copy. In `horizon-mods.txt` add or update the line `mod.sodium_options:true`. Preserve the other entries.
4. Review the native code before approving it. It runs with your Windows permissions. Let the launcher compile the mod, then select the resulting native build. Confirm that the launcher lists `sodium_options 1.1.1` before opening a saved world.
5. Open **Options → Video Settings**. Use the **Mods** icon to search for features and open their settings.

**If the launcher warns about a missing mod, leave that world closed.** Check the selected build and restore the matching mod first.

Already have the exact native runtime cached? The [precompiled package](precompiled/README.md) runs separately using those files. Choose one installation method. For a different Horizon revision the hooks need a compatible build. See [build instructions](docs/BUILD.md).

## What’s new since 1.0.0

- **Menus** now include a centered five-icon pause row. The list icon beside Feedback opens Mods. Press Escape to return.
- **Shader Packs** remembers the previous selection when shaders are disabled. Apply keeps the picker open. Done saves and closes it. Cancel discards pending changes. Press F1 in a world to preview the scene without the menu.
- **Smooth Hotbar** is on by default and has its own switch under Smooth Scrolling Refurbished. Only the outline glides. Item selection stays immediate. Reduced Motion stops the glide.
- **Inventory and HUD** add animated swaps, food information, eating stages and shulker previews. Hold Shift for counts, Alt for slots and Ctrl to lock the preview.
- **Chat and visual effects** include chat heads, animated messages and menus, connected grass, extra particles and a less intrusive resource reload overlay.
- **Confirm Reset Keys** asks before resetting every binding. Cancel or Escape keeps your current keys.

![In-game pause menu with the Mods icon on the right](docs/pause.png)

## Features and native integrations

| Feature | Implementation |
| --- | --- |
| Sodium, Reese’s Sodium Options and Mod Menu | Native Rust menus, search, controls, integration details and installed mod discovery. Horizon saves and applies the underlying options. |
| BBE, More Culling, Sodium Extra | Controls use Horizon’s available mesh caches, visibility, animation, particle and display systems. |
| Distant Horizons | A dedicated [settings screen](docs/lod.png) beside FOV drives Horizon’s existing LOD system. CPU Load shares Horizon’s workers. Some generator settings are unavailable. |
| Iris | The picker and preview are implemented in Rust. Horizon loads shaders and provides pack-specific settings. Support for Java GLSL packs depends on Horizon. |
| Continuity and Fusion | Use Horizon’s resource loader and supported connected texture formats. |
| Animatica Refabricated | Adapts supported pack animations for Horizon’s animated sprites. |
| 3D Skin Layers | Horizon’s cached extrusion handles the player model and sleeves. The mod supplies loaded built-in and resource-pack skin pixels to that system. |
| Smooth Scrolling Refurbished, Smooth Hotbar and Smooth Swapping | Wheel momentum, the visual selection outline and inventory transfers animate separately from selection and inventory logic. |
| ChatAnimation, Chat Heads and EaseGUI | Message, chat input, menu and inventory motion. The sender’s face uses Horizon’s inline player profiles. |
| LambdaBetterGrass | Uses Horizon’s native connected grass. Auto selects Fancy at runtime, and explicit modes remain available. |
| Eating Animation | Uses item model conditions and staged textures for 43 supported food definitions. |
| Remove Reloading Screen | Hides the resource reload overlay and can show a small progress bar. Initial startup, world loading and renderer rebuilds remain under Horizon’s control. |
| Shulker Box Tooltip | Reads the stack’s existing container component for compact and full previews, locking and hover. |
| Visuality | Uses native particle spawning for rain ripples, sparkles, hit effects, slime and other supported effects. |
| AppleSkin | Adapted from [AppleSkin for Horizon 0.2.1](https://github.com/Jorungandr/horizon-rust-mods/tree/main/native/appleskin). Shows saturation and food tooltips. The integrated overlays defer to a separately loaded `appleskin_hzn`. |
| Confirm Reset Keys | Intercepts bulk reset by mouse or keyboard. Only Continue applies the game and mod binding defaults. |

## Screenshots

| Mods | Shader Packs |
| --- | --- |
| ![Filterable mod list](docs/mods.png) | ![Shader selection and preview controls](docs/iris.png) |

## Compatibility and limitations

- Tested on the exact Windows x64 revision above with Mod API 0.2. Native hooks are tied to that revision. Java mod JARs cannot run in this client.
- Horizon handles shader rendering and pack-specific options. Connected textures, animations and shaders depend on the supported formats. Some advanced LOD generator settings are unavailable.
- Modded chat formats can obscure the sender’s identity. Fancy World Animations and Sodium Shadowy Path Blocks are not standalone ports in this release. EMF and ETF are outside its scope.
- The public package uses bundled artwork with the available notices, item icons and drawn controls. [Personal artwork](docs/BUILD.md#personal-artwork) can be supplied locally.
- This project adds interface and visual features. **It is not intended to improve Horizon’s existing performance.** This release makes no FPS claim.

See [release notes](RELEASE.md), [verification](docs/VERIFICATION.md), [build instructions](docs/BUILD.md) and [third-party credits](docs/LICENCES.md).

The [MIT licence](LICENSE) covers this project’s original work only. Other code and artwork retain their respective terms. This is an independent community project. It is not an official Minecraft product or endorsed by Mojang, Microsoft, Horizon or the named mod authors.
