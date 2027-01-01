# Sodium Options for Horizon

**Linux, macOS and Android are untested in-game.** Only Windows x64 has been tested in Horizon. The [Android WebAssembly preview](android-wasm/README.md) includes a debug HUD, minimap, zoom and recipe browser.

Sodium-style video settings, a searchable Mods screen, shader and LOD controls, and everyday HUD and inventory improvements in one native Horizon mod. The interface is written in Rust and uses Horizon’s renderer and settings.

**Desktop 2.1.0** · Horizon `nightly-2027-01-01-0632bb9` · Minecraft Java Edition 26.4.1

[Download desktop v2.1.0](https://github.com/badmasti2/sodium-options-horizon/releases/download/v2.1.0/sodium_options.hmod) · [Android 2.0.1 preview](android-wasm/README.md) · [Windows ZIP, source and checksums](https://github.com/badmasti2/sodium-options-horizon/releases/tag/v2.1.0)

| Platform | File | Verification |
| --- | --- | --- |
| Windows x64 | `sodium_options.hmod` | Launcher build and focused functional checks |
| Linux x86-64 (glibc) | Same desktop file | **Untested for 2.1.0** |
| macOS, Intel or Apple silicon | Same desktop file | **Untested for 2.1.0** |
| Android 64-bit · saryu14-hyc | [Mobile 2.0.1](android-wasm/README.md) | **Untested on Android.** 10 sandbox steps passed |
| Android ARM64 · Rayan-XOO | [Sodium Options Mobile 0.1.0](android/README.md) | **Untested on Android.** Host tests and binary inspection only |

Earlier Linux checks used an explicit ALSA link declaration. Linking, launcher integration and gameplay on Linux and macOS remain unverified.

![Sodium-style video settings in Horizon](docs/video.png)

## Installation

1. In [Horizon Launcher](https://playhorizon.dev/download), prepare `nightly-2027-01-01-0632bb9` using your own game files. Close the game. On upgrade, back up your saves and move the previous mod outside the instance.
2. Use `sodium_options.hmod` from this package or [build it locally](docs/BUILD.md). Check it against `SHA256SUMS.txt` with `sha256sum sodium_options.hmod` on Linux, `shasum -a 256 sodium_options.hmod` on macOS or `Get-FileHash .\sodium_options.hmod -Algorithm SHA256` on Windows.
3. Open the instance folder containing `options.txt`. Place the unopened archive in `horizon-native-mods`. Keep one copy. In `horizon-mods.txt` add or update the line `mod.sodium_options:true`. Preserve the other entries.
4. Review the native code before approving it. It runs with your user account’s permissions. Let the launcher compile the mod, then select the resulting native build. Confirm that the launcher lists `sodium_options 2.1.0` before opening a saved world.
5. Open **Options → Video Settings**. Use the **Mods** icon to search for features and open their settings.

**If the launcher warns about a missing mod, leave that world closed.** Check the selected build and restore the matching mod first.

The launcher compiles the desktop archive locally. Use the matching native SDK for your machine. The optional [Windows build scripts](precompiled/README.md) are only for Windows x64.

## New in 2.1.0

**Sound Physics Remastered** adds material-dependent muffling, underwater filtering and room reflections. Positional Simple Voice Chat audio can use the same environment. **Hear yourself** is off by default and plays reflections only while transmitting. Use headphones if you enable it.

**Presence Footsteps** adds layered sounds for different surfaces, movement, footwear, foliage and audible entities. Resource packs can override supported mappings and add sound events.

Both integrations are enabled by default. Open **Mods**, search for the name, then use the switch or the settings button. The bundle now contains 56 integrations. See [audio settings and the resource-pack example](docs/SETTINGS.md#audio).

## Earlier changes in 2.0.1

- Ten more integrations bring the total to 54. The additions are voice chat, Zoomify, Freecam, Bobby, a JEI-style recipe browser, Falling Leaves, Replay Studio, Armor HUD, Capes and Flowing Capes.
- Press **V** with voice chat enabled to open its new menu. Configure microphone and speaker devices, volume, gain, activation and hotkeys. On compatible servers you can manage groups and individual player volumes.
- Updates to connected textures, entity resource packs, grass transitions, HUD layouts and settings. The public archive includes original voice UI artwork and omits private Java textures.

![Voice Chat on Windows](docs/voice-chat.png)

## Earlier changes in 1.3.4

- Added Atlas-based minimap and world map screens, radar and waypoints. Press **Y** for settings, **M** for the map, **B** to add a waypoint and **U** to see the list.
- Added EMF and ETF resource-pack support with independent switches. More model and texture rules respond to entity data, held items, distance, light and time.
- Expanded Fusion support for continuous, random and scrolling block textures, glow and biome tinting. Applying pack changes triggers a resource reload.
- Added adjustable door, trapdoor and fence gate animations. Collision and interaction remain immediate.
- Added Better Mount HUD and fixed overlapping AppleSkin overlays while riding. Smooth Swapping defaults to 250 ms for new settings. Saved durations are preserved.

[Release notes](RELEASE.md) · [Verification](docs/VERIFICATION.md) · [Horizon API report](MISSING_API.md)

## Desktop controls

Linux respects the configured XDG Downloads folder when **Check Downloads for Packs** is enabled. On macOS, use Command or Ctrl for search and edit shortcuts. Use Fn with F3 if your keyboard reserves the function keys for system controls.

Open **Mods** to enable or disable each of the 56 built-in integrations. Switches save immediately. Use the sliders button for detailed settings, then choose **Apply** or **Undo**. If you disable Mod Menu, open the stock **Mods** screen and select **Integrations** to restore it. Separate native mod files remain managed by Horizon Launcher.

Press **F3 + M** in a world to customize BetterF3. Add, reorder or repeat 15 module types across two columns. Edit individual lines, colors, spacing, scale and graphs. **F3 + F** adjusts render distance. Hold Ctrl (or Command on Mac) for simulation distance or Shift to decrease it. Horizon supplies the readings. Java-only buffer data is unavailable and clock formats use presets.

**Shift + left-drag** moves stacks between your main inventory and hotbar in either direction. In a container, drag across stacks to transfer them to the other side. A quick sweep includes slots between mouse events. Dragging back across a slot or into your inventory during the same sweep leaves the transferred stacks in place. Toggle **Mouse Tweaks → Shift Drag Quick Move** to control this behavior.


[Browse the settings guide](docs/SETTINGS.md)

## Gameplay and interface integrations

| Integration | How to use it |
| --- | --- |
| Better Statistics Screen | Search, sort, filter and group statistics. Inspect items and mobs. **Save** writes JSON snapshots to `stats_exports`. Click the source name to cycle through them. Reading a snapshot leaves world statistics alone. |
| Better Advancements | Drag to pan, scroll to zoom and click the percentage to reset. Hover over a node to inspect its requirements. |
| BetterF3 | Customize the debug overlay with F3 + M or restore the stock overlay from Mods. |
| Fancy Toasts | Customize the theme, movement, position and sound of advancement cards. Recipe notifications keep Horizon’s layout. |
| More Chat History | Scroll back through up to 16,384 messages in the current session. |
| InvMove | Use mapped movement keys in supported inventory screens. Text fields take priority. |
| Mouse Tweaks | Move items with the wheel, collect matching stacks with left-drag, distribute with right-drag and transfer stacks with Shift-drag. |
| Status Effect Bars | Track remaining durations in the HUD and inventory. Change color, bar position and beacon visibility. |
| Simple Datapacks | Select a folder or ZIP from the instance’s `datapacks` directory or your Downloads folder when creating a world. Only enable trusted packs. Keep enabled files in place. |
| Cherished Worlds | Use the star to pin and protect worlds and servers. Unstar a favorite before removing it. |
| Delete Worlds to Trash | Confirm a removal to move the save into the instance’s `world-trash` folder. The **Trash** button opens that folder. |
| FastQuit | Return to the title while an ordinary single-player save finishes. Horizon waits for the save before rejoining or exiting. |
| Sodium Dynamic Lights | Control Horizon’s dynamic lighting for players and entities, torch behavior in water, primed TNT and ignited creepers. Creeper light starts off. |
| Soul Fire’d | Blue flames, extra burn damage, fire transfer from burning mobs and arrows, Soul Fire Aspect and Soul Flame in local worlds. |

### Saves and soul fire

To recover a world, close the game. Open the timestamped folder in `world-trash` and move the world folder containing `level.dat` back to `saves`. Use a unique name to avoid overwriting another save. World Trash is separate from your system trash. Keep backups.

Keep the mod installed for worlds with its enchantments. To try them with commands enabled, hold the appropriate sword or bow and use the matching line. Changing the enchantment setting requires a reload.

```text
/enchant @s sodium_options:soul_fire_aspect 2
/enchant @s sodium_options:soul_flame 1
```

The blue burn state is tracked during play. A client installation alone cannot change server damage or add enchantments on a remote server.

## Existing features and native integrations

| Feature | Implementation |
| --- | --- |
| Sodium, Reese’s Sodium Options and Mod Menu | Native Rust menus, search, controls, integration details and installed mod discovery. Horizon saves and applies the underlying options. |
| BBE, More Culling, Sodium Extra | Set block entity draw limits by type, cave visibility, animation, particle and display options. |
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

| Better Advancements | Better Statistics Screen |
| --- | --- |
| ![Advancement tree with individual requirements](docs/advancements.png) | ![Statistics with mob previews](docs/statistics.png) |

![In-game pause menu with the Mods icon on the right](docs/pause.png)

| Mods | Shader Packs |
| --- | --- |
| ![Filterable mod list](docs/mods.png) | ![Shader selection and preview controls](docs/iris.png) |

## Compatibility and limitations

- The new integrations use Horizon’s native UI and game data. Statistics files stay local. Custom Java module editors, online statistics sharing, mandatory pack lists and third-party screen support are outside this release.
- The Windows in-game check used the exact desktop revision above with Mod API 0.2. Native hooks are tied to that revision. Java mod JARs cannot run in this client.
- Horizon handles shader rendering and pack-specific options. Connected textures, animations and shaders depend on the supported formats. Some advanced LOD generator settings are unavailable.
- Modded chat formats can obscure the sender’s identity. EMF, ETF and Fusion support a subset of Java packs. ViaFabricPlus and Sodium Shadowy Path Blocks are unavailable. See [API limitations](MISSING_API.md).
- The public package uses bundled artwork with the available notices, item icons and drawn controls. [Personal artwork](docs/BUILD.md#personal-artwork) can be supplied locally.
- This project adds interface and visual features. **It is not intended to improve Horizon’s existing performance.** This release makes no FPS claim.

See [release notes](RELEASE.md), [verification](docs/VERIFICATION.md), [build instructions](docs/BUILD.md) and [third-party credits](docs/LICENCES.md).

The [MIT licence](LICENSE) covers this project’s original work only. Other code and artwork retain their respective terms. This is an independent community project. It is not an official Minecraft product or endorsed by Mojang, Microsoft, Horizon or the named mod authors.
