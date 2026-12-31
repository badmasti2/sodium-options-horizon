# Release verification for 1.1.1

The public launcher archive was built for Windows x64 using Horizon `nightly-2026-12-30-66610a2`, game data 26.4.1, Mod API 0.2 and Rust 1.99.1. It contains one native mod, `sodium_options`.

## Checks completed

| Area | Evidence |
| --- | --- |
| Native build | The launcher produced the mod and integration libraries. All 410 archive entries matched the source in the resulting native version byte for byte. |
| Rust suite | 18 tests passed. See [build instructions](BUILD.md#run-the-tests). |
| Game Menu | The fifth icon opened Mods. The old corner position had no effect. Escape returned to pause. |
| Title and menus | Opened Mods, Options, Video Settings and the shader picker in an isolated title profile. |
| In-world shaders | Exercised preview, F1, staging, Apply, Cancel and pack settings. Applied Shallows and turned shaders off. The last selected pack remained in settings. |
| Windows ZIP | Both DLL hashes matched the embedded manifest. The embedded source files matched every entry of the public launcher archive. |

The four public client sessions ran offscreen at 1920 × 1080 in disposable profiles. The checks cover the launcher build. The separate Windows ZIP uses libraries compiled with local paths removed. Its final public binaries were checked by hash and source correspondence only.

These checks do not establish compatibility with other Horizon versions, every shader or resource pack, every server, or all hardware. OS-level file drops were not exercised. See the [feature limits](../README.md#compatibility-and-limitations).

## Verify a download

Download SHA256SUMS.txt and the desired archive from the [release page](https://github.com/badmasti2/sodium-options-horizon/releases/tag/v1.1.1). Run `Get-FileHash -Algorithm SHA256` on the downloaded file, then compare the result with the entry for its exact filename. The three checksums cover the project downloads. GitHub also generates its own source archives from the tag.

The public launcher archive has SHA-256 `ad0e2abb63c013ae533c40cf5da4824879a711191ed9992cd5ab791775d2ee00`.
