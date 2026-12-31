# Sodium Options for Horizon v1.3.0

**Windows x64** · **Horizon nightly-2026-12-30-66610a2** · **Minecraft Java Edition 26.4.1**

Open **Mods** to enable or disable each of the 38 built-in integrations. Switches save immediately. Use the sliders button for detailed settings, then choose **Apply** or **Undo**. If you disable Mod Menu, open the stock **Mods** screen and select **Integrations** to restore it. Separate native mod files remain managed by Horizon Launcher.

Press **F3 + M** in a world to customize BetterF3. Add, reorder or repeat 15 module types across two columns. Edit individual lines, colors, spacing, scale and graphs. **F3 + F** adjusts render distance. Hold Ctrl for simulation distance or Shift to decrease it. Horizon supplies the readings. Java-only buffer data is unavailable and clock formats use presets.

**Shift + left-drag** moves stacks between your main inventory and hotbar in either direction. In a container, drag across stacks to transfer them to the other side. A quick sweep includes slots between mouse events. Dragging back across a slot or into your inventory during the same sweep leaves the transferred stacks in place. Toggle **Mouse Tweaks → Shift Drag Quick Move** to control this behavior.

**Upgrading from December 24** — In your instance, open **Settings → Installation → Game version** and select the December 30 update before building. December 24 lacks the required tooltip hook. Keep any world with a missing-mod warning closed until the launcher lists sodium_options 1.3.0.

[Settings guide](https://github.com/badmasti2/sodium-options-horizon/blob/v1.3.0/docs/SETTINGS.md)

## Downloads

- [Launcher mod](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.3.0/sodium_options.hmod) for normal installation
- [Precompiled Windows x64 ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.3.0/sodium-options-horizon-1.3.0-windows-x64.zip) for a separate profile with the matching cached Horizon runtime
- [Complete source ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.3.0/sodium-options-horizon-1.3.0-source.zip) with build scripts, tests and notices
- [SHA-256 checksums](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.3.0/SHA256SUMS.txt)

## Install or upgrade

1. Back up important saves and close Horizon. Prepare the exact build listed above in [Horizon Launcher](https://playhorizon.dev/download).
2. Verify the download. Keep one unopened `sodium_options.hmod` in the instance’s `horizon-native-mods` folder. Move the previous copy outside that folder.
3. Set `mod.sodium_options:true` in `horizon-mods.txt`, preserving other entries. Review native code before trusting it. It runs with your Windows permissions.
4. Let the launcher build and select the native version. Confirm that **Sodium Options 1.3.0** is present before opening saves. **Leave any world with a missing-mod warning closed.**

For the alternative Windows ZIP, follow the [isolated setup instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v1.3.0/precompiled/README.md). Choose one installation method.

## Scope

World Trash is stored in the instance’s `world-trash` directory. Keep the mod installed in worlds that use its enchantments. Remote servers control their own damage and item behavior. These are independent Rust integrations with a subset of the original projects’ configuration options. This project is not intended to improve Horizon’s existing performance.

[Features and recovery instructions](https://github.com/badmasti2/sodium-options-horizon/tree/v1.3.0) · [Verification](https://github.com/badmasti2/sodium-options-horizon/blob/v1.3.0/docs/VERIFICATION.md) · [Credits and licences](https://github.com/badmasti2/sodium-options-horizon/blob/v1.3.0/docs/LICENCES.md)
