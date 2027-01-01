# Sodium Options for Horizon 2.1.0

Desktop release for Horizon `nightly-2027-01-01-0632bb9` and Minecraft Java Edition 26.4.1.

**Sound Physics Remastered** adds material-dependent muffling, underwater filtering and room reflections. Positional Simple Voice Chat audio can use the same environment. **Hear yourself** is off by default and plays reflections only while transmitting. Use headphones if you enable it.

**Presence Footsteps** adds layered sounds for different surfaces, movement, footwear, foliage and audible entities. Resource packs can override supported mappings and add sound events.

Both integrations are enabled by default. Open **Mods**, search for the name, then use the switch or the settings button. The bundle now contains 56 integrations.

## Install

1. Close the game and back up the previous mod and saves. Prepare the matching game version in Horizon Launcher.
2. Download **sodium_options.hmod** and verify it against **SHA256SUMS.txt**. Move any earlier copy out of your instance's `horizon-native-mods` folder. Put the new file there unopened.
3. Ensure `mod.sodium_options:true` is in `horizon-mods.txt`. Review the code before approving native execution. Let the launcher compile it and select the resulting build.
4. Confirm that the launcher lists `sodium_options 2.1.0`. Leave any world with a missing-mod warning closed.

The optional Windows x64 ZIP provides precompiled libraries for the matching native runtime. Follow its README in a fresh folder. The source ZIP includes the build scripts and notices. Android remains on its separate preview.

## What to expect

Horizon supplies the audio filters and three shared reverb buses. Echo timing, custom resource stacking and entity gait detection differ from Java. Voice reflections use short clips. They can arrive late or drop out, and require matching game and voice output selections. Group reception bypasses these effects.

Windows x64 functional checks used isolated worlds. The test suite covered audio routing with synthetic voice samples. A live multiplayer call, physical microphone monitoring, Linux and macOS remain unverified for this release.

[Settings and custom footsteps](https://github.com/badmasti2/sodium-options-horizon/blob/v2.1.0/docs/SETTINGS.md#audio) · [Verification](https://github.com/badmasti2/sodium-options-horizon/blob/v2.1.0/docs/VERIFICATION.md) · [Build instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v2.1.0/docs/BUILD.md) · [Credits and licences](https://github.com/badmasti2/sodium-options-horizon/blob/v2.1.0/docs/LICENCES.md)
