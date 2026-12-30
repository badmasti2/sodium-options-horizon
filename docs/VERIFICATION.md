# v1.0.0 verification

| Check | Result |
| --- | --- |
| Pinned launcher build | Passed on Windows x64 with Horizon nightly-2026-12-24-ee172b7, Rust 1.99.1 and the optimized native SDK. |
| Package identity | All 30 archive members matched the files staged for compilation byte for byte. Both native DLL hashes matched the launcher's manifest. |
| Rust tests | 7 passed, 0 failed. See [test instructions](BUILD.md#run-the-tests). |
| Menu session | 93 controller steps, including waits and captures, completed without a controller error. The game exited cleanly. |
| World session | Entered a temporary creative Overworld and opened video settings at 1280 × 720. The log reported one custom animation staged. The game exited cleanly. |
| Personal icons | A separate private test confirmed the 20 PNG files matched the local reference package. It is excluded from release assets. |

## Precompiled Windows ZIP

The separate ZIP was extracted to a new directory and prepared with the pinned launcher's cached runtime. An offscreen Windows x64 session opened Mods, Options and Video Settings. A second session entered a temporary creative Overworld and opened Video Settings from the pause menu. Both exited with code 0 and a null smoke-report error. The world test logged a dropped guest leave notification during local server shutdown. Multiplayer was not tested.

The loaded DLL hashes matched the manifest in both sessions. These hashes differ from a normal launcher build because the standalone DLLs were compiled with remapped paths.

- `sodium_options.dll` — `d1180acd30ece26e378530422dea02062ccf3bb299abda37d6f0755b99c068c9`
- `horizon_patch.dll` — `7020bd05b7ed06c16c4ccdec2bfedca6d030ae80ca20e959f405fa4033766507`

## Launcher package identity

- Public download SHA-256 — `493bcfb5837f30912f02655058a3da575a9b92a595b17301f3574e7008a7c845`
- Launcher source fingerprint — `5da5a21e09ea9fc2615727f66ba53965e8382397ba39a48691d743bbd4e38054`
- Test instance build — `native-ee172b7-e9e50d089b02`

The download checksum covers the ZIP bytes. Horizon fingerprints the unpacked native source separately.

## What the menu test exercised

The 1920 × 1080 test opened the title-screen Mods button, configured 3D Skin Layers, returned to Options, moved the FOV slider and read back 70 and 109 degrees. It set LOD radius to 256 chunks, selected reduced far detail, toggled clouds, entered Advanced and saved. Back discarded a subsequent pending reset.

The Iris picker selected Shallows 0.3.52. The renderer logged shader compilation, the saved key changed to `horizon:shallows`, and the pack editor opened. Disabling shaders cleared the key. Horizon logged an empty-pack lookup while switching off, then rebuilt the renderer and continued. The test also dismissed the donation button.

## Scope

These checks exercise startup, rendering and the principal controls. They do not certify every resource pack, verify every animation frame or cover long multiplayer sessions. Audio was disabled for offscreen testing. The [performance report](BENCHMARKS.md) covers earlier development builds.
