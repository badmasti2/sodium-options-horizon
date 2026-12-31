# Sodium Options for Horizon v1.1.1

Menu, HUD and inventory improvements for **Windows x64**, **Horizon nightly-2026-12-30-66610a2** and **Minecraft Java Edition 26.4.1**. This standalone native mod includes the changes since the last public version, v1.0.0.

## Downloads

- [sodium_options.hmod](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium_options.hmod) is the recommended launcher install. Horizon compiles its native source for your instance.
- [Windows x64 ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium-options-horizon-1.1.1-windows-x64.zip) contains the compiled mod and patch libraries, generated source and setup script. It requires the matching cached native runtime. Follow the [isolated setup](https://github.com/badmasti2/sodium-options-horizon/blob/v1.1.1/precompiled/README.md).
- [Complete source ZIP](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/sodium-options-horizon-1.1.1-source.zip) includes the public assets, build scripts, documentation and notices. See the [build guide](https://github.com/badmasti2/sodium-options-horizon/blob/v1.1.1/docs/BUILD.md).
- [SHA256SUMS.txt](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.1.1/SHA256SUMS.txt) lists the hashes of the three project downloads.

## Changes

- Updated the native integrations for the December 30 Horizon revision. The Mods button now sits beside Feedback in the pause row.
- Updated the shader picker, pack selection, Apply and Cancel behaviour, and in-world preview. Horizon continues to render the shaders and supply pack settings and distant terrain.
- Added smooth scrolling, animated inventory swaps and a separate smooth hotbar switch. The held item still changes immediately.
- Added chat animation, chat heads, menu transitions, connected grass, staged eating, resource reload controls, shulker previews, particles and AppleSkin information.
- Added confirmation before resetting all key bindings.

## Installing or upgrading

1. Back up your worlds. Close the game and prepare the exact Horizon version above. Move any older copy of the mod outside the instance.
2. Verify the download with `Get-FileHash .\sodium_options.hmod -Algorithm SHA256`. Keep one unopened `sodium_options.hmod` in the instance’s `horizon-native-mods` folder.
3. Set `mod.sodium_options:true` in `horizon-mods.txt`, preserving other settings. Review the native code before trusting it. Native mods run with your Windows permissions.
4. Let Horizon Launcher build and select the native version. Confirm `sodium_options 1.1.1` is present. **Leave any world with a missing-mod warning closed.** Open **Options → Video Settings** to configure the mod.

## Scope

This revision is tied to the listed Horizon build. Java mod JARs do not run here. Shader and texture compatibility depends on Horizon. Some original project icons are replaced with item icons. This is a functionality release with no performance claim.

Read the [verification notes](https://github.com/badmasti2/sodium-options-horizon/blob/v1.1.1/docs/VERIFICATION.md), [feature list and limitations](https://github.com/badmasti2/sodium-options-horizon/tree/v1.1.1#compatibility-and-limitations) and [credits](https://github.com/badmasti2/sodium-options-horizon/blob/v1.1.1/docs/LICENCES.md).
