# Sodium Options for Horizon v1.2.0

**Windows x64** · **Horizon nightly-2026-12-30-66610a2** · **Minecraft Java Edition 26.4.1**

Chat Heads now places the face before the entire message, including timestamps, ranks and the opening bracket. This release also adds 14 native integrations. Open **Mods** to find their settings.

## Downloads

- [Launcher mod](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.2.0/sodium_options.hmod) for normal installation
- [Precompiled Windows x64 ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.2.0/sodium-options-horizon-1.2.0-windows-x64.zip) for a separate profile with the matching cached Horizon runtime
- [Complete source ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.2.0/sodium-options-horizon-1.2.0-source.zip) with build scripts, tests and notices
- [SHA-256 checksums](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.2.0/SHA256SUMS.txt)

## Changes

- **Better Statistics Screen** adds search, filters, item and mob views and local snapshots. **Better Advancements** adds zoom, pan and requirement details.
- **BetterF3**, **Fancy Toasts** and **Status Effect Bars** customize debug information, advancement cards and effect timers. **More Chat History** retains up to 16,384 messages per session.
- **InvMove** and **Mouse Tweaks** add inventory movement, wheel transfers and drag controls.
- **Cherished Worlds**, **Delete Worlds to Trash** and **FastQuit** add protected favorites, recoverable world removal and background saving. **Simple Datapacks** lets you select shared packs without copying them to each world.
- **Sodium Dynamic Lights** builds on Horizon’s lighting controls. **Soul Fire’d** adds blue flames, stronger burns, fire transfer and two enchantments in local worlds.

## Install or upgrade

1. Back up important saves and close Horizon. Prepare the exact build listed above in [Horizon Launcher](https://playhorizon.dev/download).
2. Verify the download. Keep one unopened `sodium_options.hmod` in the instance’s `horizon-native-mods` folder. Move the previous copy outside that folder.
3. Set `mod.sodium_options:true` in `horizon-mods.txt`, preserving other entries. Review native code before trusting it. It runs with your Windows permissions.
4. Let the launcher build and select the native version. Confirm that **Sodium Options 1.2.0** is present before opening saves. **Leave any world with a missing-mod warning closed.**

For the alternative Windows ZIP, follow the [isolated setup instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v1.2.0/precompiled/README.md). Choose one installation method.

## Scope

World Trash is stored in the instance’s `world-trash` directory. Keep the mod installed in worlds that use its enchantments. Remote servers control their own damage and item behavior. These are independent Rust integrations with a subset of the original projects’ configuration options. This project is not intended to improve Horizon’s existing performance.

[Features and recovery instructions](https://github.com/badmasti2/sodium-options-horizon/tree/v1.2.0) · [Verification](https://github.com/badmasti2/sodium-options-horizon/blob/v1.2.0/docs/VERIFICATION.md) · [Credits and licences](https://github.com/badmasti2/sodium-options-horizon/blob/v1.2.0/docs/LICENCES.md)
