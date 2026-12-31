# Sodium Options for Horizon 1.2.0 · Precompiled Windows x64

This ZIP supplies the two compiled mod libraries, their source, generated patch source and notices. Use it with the matching native runtime from Horizon Launcher and Minecraft Java Edition 26.4.1 resources from your own installation. The native runtime and game are separate downloads.

**For normal play**, install [sodium_options.hmod](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.2.0/sodium_options.hmod) through Horizon Launcher. The ZIP is an alternative for people who already have a native build of `nightly-2026-12-30-66610a2` cached. The stock executable alone cannot load these DLLs.

## Isolated launch

1. Check the ZIP against SHA256SUMS.txt. Extract to a new empty folder.
2. Review Prepare.ps1 and the included sources. Native libraries run with your Windows permissions.
3. From the extracted folder run the following in PowerShell. The script copies matching local runtime files into a new directory. Do not put the DLLs in your normal Horizon installation.

```powershell
.\Prepare.ps1
$resources = Join-Path $env:APPDATA 'horizon-launcher/versions/nightly-2026-12-30-66610a2/.local/horizon-client/26.4.1'
$game = Join-Path $PWD 'game'
New-Item -ItemType Directory -Path $game -ErrorAction Stop | Out-Null
'mod.sodium_options:true' | Set-Content (Join-Path $game 'horizon-mods.txt') -Encoding ascii
& .\client\horizon-client.exe --home $game --game-dir $game --resources $resources
```

This starts a separate profile with no saved worlds. Use the Launcher for ordinary play.
See horizon-native-mods/sodium_options/LICENSE for attribution and patch-source for generated integration code and Horizon notices.

## Rebuilding and upgrading

The two DLLs were compiled with local paths removed. The script verifies the pinned hashes of the matching runtime and mod libraries before copying files. If any file is missing or different, use the Launcher package for this exact Horizon revision. Keep your existing worlds closed while testing.

The [v1.2.0 source](https://github.com/badmasti2/sodium-options-horizon/tree/v1.2.0) includes the build scripts, dependency pins and [rebuild instructions](https://github.com/badmasti2/sodium-options-horizon/blob/v1.2.0/docs/BUILD.md). The patch integrates the mod with Horizon’s native hooks. Horizon code remains under LGPL-3.0-or-later. See the Horizon licence, GPL text and third-party notices in `patch-source/`. You can rebuild the DLLs with the corresponding source and matching SDK.
