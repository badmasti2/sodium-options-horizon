# Sodium Options for Horizon v1.0.0

First standalone release for Windows x64, Horizon `nightly-2026-12-24-ee172b7` and Minecraft Java Edition 26.4.1.

Search video settings, browse installed mods and integrations, choose shaders and configure Horizon’s native distant terrain. This release also adds support for compatible animation properties and improves how Horizon handles skin layers and first-person sleeves.

## Downloads

- **Precompiled Windows x64 ZIP** (`sodium-options-horizon-1.0.0-windows-x64.zip`) includes the two compiled libraries, generated patch source and setup script. Requires the matching native runtime already cached by Horizon Launcher. Extract into an empty folder and follow the [Windows instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v1.0.0/precompiled/README.md). It runs separately from the launcher.
- **Source ZIP** (`sodium-options-horizon-1.0.0-source.zip`) includes the complete project, packaging scripts, instructions and tests.
- **Launcher package** (`sodium_options.hmod`) is recommended for a new setup. The launcher compiles it locally.

Check each download against `SHA256SUMS.txt`. Native libraries run with your account's permissions. Review the code and scripts before running them.

## Install the launcher package

1. Prepare the pinned nightly with [Horizon Launcher](https://playhorizon.dev/download) and close the game.
2. Download `sodium_options.hmod`. Verify its SHA-256 against `SHA256SUMS.txt`.
3. Put the archive in the instance's `horizon-native-mods` folder. Add or update `mod.sodium_options:true` in `horizon-mods.txt` beside `options.txt`.
4. Review the source and native trust prompt. Native mods run with your account’s permissions. Allow the launcher to build it if you trust it.
5. Open **Options → Video Settings**. The fourth small title button opens Mods.

## Before you install

- This is a settings and compatibility mod. It is not intended to improve Horizon’s performance. Earlier tests measured both native runtime overhead and additional mod overhead.
- Only the pinned nightly was tested. Shader and connected texture support depend on Horizon. Distant generation controls without a native equivalent are disabled.
- The public build uses in-game icons where third-party logos are omitted. No JARs, packs, client executables or private artwork archive are included.
- Seven Rust tests, isolated menu checks and a temporary world smoke test passed.

The source ZIP contains the code, build script, test instructions and licences. See the [README](https://github.com/badmasti2/sodium-options-horizon#readme), [verification](https://github.com/badmasti2/sodium-options-horizon/blob/main/docs/VERIFICATION.md) and [benchmarks](https://github.com/badmasti2/sodium-options-horizon/blob/main/docs/BENCHMARKS.md).

Independent community project. Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
