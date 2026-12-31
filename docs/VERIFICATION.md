# Release verification for 1.2.0

The public build targets Windows x64, Horizon `nightly-2026-12-30-66610a2` and Minecraft Java Edition 26.4.1. The checks used isolated profiles and disposable local worlds.

## Package checks

- The Rust library suite passed all 21 tests. See [Build from source](BUILD.md#run-the-tests).
- Horizon compiled the public package with 53 native hooks and only `sodium_options` enabled.
- The 451 mod files in the precompiled Windows ZIP match the launcher archive byte for byte. Both library hashes match `native-mods.json`.
- The Windows package includes generated patch source, Horizon notices and a script for using the matching cached runtime. The script checked the runtime files and the two mod libraries before preparing a separate client.
- The complete source ZIP contains the release commit’s tracked files. Packaging a fresh extraction reproduced the public `.hmod` exactly.

## In-game checks

| Area | Result |
| --- | --- |
| Mod Menu | Searching for Soul Fire opened its controls. The public menu uses packaged art and game item icons. |
| Chat | Player faces preceded the opening bracket and the timestamp on a ranked message. Scrolling back past 110 entries reached the earlier conversation. |
| Statistics and advancements | Filtering, saving and loading a statistics file, item and mob tooltips, zoom, panning and requirement details worked. |
| Inventory | Movement stopped on key release. Wheel transfers, collection and drag gestures preserved all 21 test items, including items on the cursor. |
| Datapacks | Shared folder and ZIP functions ran. A new world activated the ZIP selected in the picker. Unrelated ZIP names stayed out of the log. |
| Saving | Leaving and reopening the disposable world preserved a placed diamond block and a stack of 13 emeralds. |
| Precompiled client | The prepared client opened Mod Menu, ran a selected ZIP pack in a new world and rendered blue soul fire next to orange fire. Soul Fire Aspect II and Soul Flame I applied to a sword and bow. |

Four public launcher sessions and three precompiled client sessions completed without controller errors. Additional checks with the same Rust sources and local artwork covered favorite protection, cancellation and recovery markers in World Trash, effect expiry, advancement cards, debug layout and light sources. Solo play covered first- and third-person views. No remote multiplayer, sound playback or performance benchmarks were evaluated for this release.

## Verify a download

Compare the file hash to the matching line in [SHA256SUMS.txt](https://github.com/badmasti2/sodium-options-horizon/releases/download/v1.2.0/SHA256SUMS.txt).

```powershell
Get-FileHash .\sodium_options.hmod -Algorithm SHA256
```

The public launcher archive has SHA-256 `f16de90b76f750d82175929592fc182a4281f382f51fb3472a55916f6cc06822`.
