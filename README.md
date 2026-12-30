# Sodium Options for Horizon

A standalone native client mod for [Horizon](https://github.com/horizon-rust/horizon). Search video settings, manage shader packs and configure distant terrain from one familiar menu.

**v1.0.0** · Windows x64 · Horizon `nightly-2026-12-24-ee172b7` · Minecraft Java Edition 26.4.1 · Mod API 0.2

[Releases](https://github.com/badmasti2/sodium-options-horizon/releases) · [Build from source](docs/BUILD.md) · [Test results](docs/VERIFICATION.md) · [Licences](docs/LICENCES.md)

![Video Settings with searchable sections for display, quality, performance and integrations](docs/video.png)

## Installation

The launcher package below is the simplest option for a new installation. For a separate Windows x64 setup with the native runtime already cached, download the [precompiled ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.0.0/sodium-options-horizon-1.0.0-windows-x64.zip) and follow [its own instructions](precompiled/README.md). It includes both compiled DLLs and the generated patch source. The [source ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.0.0/sodium-options-horizon-1.0.0-source.zip) includes the packaging tools and documentation.

1. In [Horizon Launcher](https://playhorizon.dev/download), prepare an instance of `nightly-2026-12-24-ee172b7` using your own copy of Minecraft Java Edition. Close the game.
2. Download `sodium_options.hmod` from Releases. Check its SHA-256 against `SHA256SUMS.txt`. On Windows, run `Get-FileHash .\sodium_options.hmod -Algorithm SHA256` in the download folder.
3. Open the instance's game folder, the one containing `options.txt`. Put the archive in `horizon-native-mods`. Keep it zipped and install only one copy.
4. In `horizon-mods.txt` beside `options.txt`, add or update the single line `mod.sodium_options:true`. Preserve the other entries.
5. Review the native code trust prompt. Native mods run with your account's permissions. If you trust the source, let the launcher build the mod for this instance and start the game.
6. Open **Options → Video Settings**. For LOD controls, select the square button beside FOV. For shaders, select **Iris → Shader Packs**. The fourth small button on the title screen opens Mods.

To remove the mod, close the game, disable the entry, move its archive out of `horizon-native-mods` and select the original nightly. Changes to shared Horizon settings persist.

## What the mod adds

| Area | Mod implementation | Horizon implementation |
| --- | --- | --- |
| Video Settings | Sodium-style sidebar, text search, grouped options, tooltips, Apply and Undo | Setting validation, persistence and renderer updates |
| Mod Menu | Search, filters, project details and configuration shortcuts | Discovery of installed Horizon mods and native configuration pages |
| Iris | Shader pack picker, selection, enable switch and Apply | Pack scanning, loading, compilation and pack-specific settings |
| Distant Horizons | Radius entry, presets, resets and advanced controls | Existing LOD renderer, cache, worker count and clouds |
| 3D Skin Layers | Supplies missing skin pixels, adjusts outer-layer geometry and handles first-person sleeves | Skin extrusion and bounded model caches |
| Animatica | Converts compatible animation properties and PNG frame strips during pack loading | Atlas animation, interpolation and GPU uploads |
| Culling, BBE and Sodium Extra | Controls for available culling, block entity caches, particles and display settings | Visibility checks, mesh caches and rendering |
| Continuity and Fusion | Resource pack shortcuts | Connected texture support provided by the selected Horizon build |

The Mods list combines installed Horizon mods and built-in integration entries. Use the funnel to filter the list. Right-click it to open Horizon’s own mod manager. Older Java mod JARs are unnecessary for the public build.

| Mod Menu | Distant terrain |
| --- | --- |
| ![Installed mods and integration details](docs/mods.png) | ![Distant Horizons configuration, including native limits](docs/lod.png) |

![Iris-style shader pack picker](docs/iris.png)

## Performance

**This mod is not intended to improve Horizon's existing performance.** On the development terrain route with optional visuals off, the empty native runtime averaged 13.34% fewer FPS than stock. Loading the mod reduced FPS a further 1.31% relative to the empty runtime. With test packs and 3D layers enabled, the measured difference between host and mod was 12.29%.

These are single-run measurements from an earlier development build. See [benchmarks and methodology](docs/BENCHMARKS.md) for frame times, 1% lows, CPU, GPU and memory usage, plus the missing stock sample.

## Compatibility limits

- Only the pinned nightly and Windows x64 were tested. Other revisions may require different mixin targets. Compatibility with other native mods depends on the hooks they use.
- The integration names identify selected capabilities. Horizon cannot execute Fabric or NeoForge JARs. Some Java settings and resource pack formats have no equivalent.
- Distant generation planning and progress controls are disabled. CPU Load changes Horizon's shared chunk workers. Clouds affect the whole game.
- Shaders require a format supported by Horizon. The editor for individual packs and the edition banner remain Horizon's own.
- The public build uses in-game item icons where upstream artwork is omitted. See [personal artwork](docs/BUILD.md#personal-artwork) for optional local packaging.
- No game client, shaders, skins or resource packs are distributed with the mod.

## Credits

[MIT](LICENSE) covers the original implementation. The bundled artwork has separate [credits and licence terms](docs/LICENCES.md). Thanks to Horizon and the upstream mod authors whose interfaces inspired this project.

Independent community project. Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft. No affiliation with Horizon or the named mod projects.
