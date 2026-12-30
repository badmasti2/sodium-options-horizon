# Sodium Options for Horizon v1.0.0 · Precompiled Windows x64 mod

Use this ZIP if you have already built a native mod on Horizon `nightly-2026-12-24-ee172b7`. It contains the compiled mod and its five Horizon hooks. The regular nightly executable alone cannot load them. You need the matching native runtime files cached by Horizon Launcher, plus Minecraft Java Edition 26.4.1 resources prepared from your own installation. For a fresh setup use [the launcher .hmod](https://github.com/badmasti2/sodium-options-horizon/releases/tag/v1.0.0) instead.

## Run separately

1. Compare the ZIP's SHA-256 with the release checksums. Extract to a **new empty folder**. Do not copy the DLLs over an existing Horizon installation.
2. Review the script and source before running. The native code runs with your Windows permissions. The launcher does not manage this separate copy.
3. In PowerShell in the extracted folder, run the commands below. Adjust the launcher home if needed. Preparation checks the runtime and mod DLL hashes and copies files locally without downloading or compiling anything.

```powershell
$launcher = Join-Path $env:APPDATA 'horizon-launcher'
.\Prepare.ps1 -LauncherHome $launcher
$resources = Join-Path $launcher 'versions\nightly-2026-12-24-ee172b7\.local\horizon-client\26.4.1'
$game = Join-Path $PWD 'game'
New-Item -ItemType Directory -Path $game -ErrorAction Stop | Out-Null
'mod.sodium_options:true' | Set-Content -Encoding ascii "$game\horizon-mods.txt"
.\client\horizon-client.exe --home $game --game-dir $game --resources $resources
```

For later launches, set the three path variables again and run only the final command. Keep the `game` folder if you want to keep this profile's worlds and settings. Do not add other native mods to this build. For multiple native mods, let the launcher build them together.

## Source and notices

The mod source, MIT licence and artwork credits are in `horizon-native-mods/sodium_options`. The separate source ZIP includes the packaging scripts and [build instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v1.0.0/docs/BUILD.md).

The generated patch modifies five functions from [Horizon ee172b7](https://github.com/horizon-rust/horizon/tree/ee172b7b26ebc080a62d0914363e5e3c4de68c84) to call this mod. The modified functions, generated entry modules, SDK dependency list, Horizon notices and LGPL v3 and GPL v3 texts are in `patch-source`. Horizon code remains under LGPL-3.0-or-later. You can rebuild or replace the libraries and debug your modifications. No game executable or prepared Minecraft assets are included.
