# Sodium Options for Horizon 1.3.1

## Desktop

Use `sodium_options.hmod` on Horizon `nightly-2026-12-30-66610a2` for Minecraft 26.4.1. This native source archive targets Windows x64, Linux x86-64 (glibc), Intel Mac and Apple silicon. The launcher compiles it for the current machine.

- Linux data-pack discovery respects XDG Downloads settings, including disabled folders.
- On macOS, Command works with the existing edit, search and BetterF3 distance shortcuts.
- Survival Shift-drag continues moving stacks after the first click in both directions.

Close the game and back up saves. Follow the [desktop instructions](README.md#installation) to replace the old archive while preserving the mod ID. Keep the game closed for any world showing a missing-mod warning.

## Android ARM64 preview

Use `sodium_options_mobile.hnmod` with Rayan-XOO's Horizon for Android 0.4.7 and Minecraft 26.3. Follow the [mobile instructions](android/README.md) to install it. Enter `/sodium hud on` in a test world to show coordinates, chunk, facing, dimension and target information. Culling controls are optional.

This separate package has a different mod ID and a smaller feature set. The mobile loader cannot run the desktop game hooks. Keep desktop worlds on the matching desktop build.

See [verification and limits](docs/VERIFICATION.md), [build instructions](docs/BUILD.md) and [credits](docs/LICENCES.md). The mobile build is experimental. No performance results are claimed.
