# Sodium Options Mobile 0.1.0

An experimental ARM64 add-on for [Rayan-XOO’s Horizon for Android 0.4.7](https://github.com/Rayan-XOO/horizon/releases/tag/android-v0.4.7), Minecraft Java 26.3, Android 8 or later. The package uses the port’s [native mod interface](https://github.com/Rayan-XOO/horizon/blob/4bd82ed45b724f919f1c91c6fa8508906d85d981/docs/android-mods.md). It does not run on 32-bit phones or Java launchers.

## Install

1. Use a fresh profile in this Android port. Keep your desktop saves separate. This mobile add-on has its own ID and cannot satisfy a missing desktop mod warning.
2. Review the code before enabling it. The native library runs with the game’s permissions. In **Profile → Install a mod** select `sodium_options_mobile.hnmod`, then restart the game.
3. Check **Options → Mods** for `sodium_options_mobile`. In a test world, type `/sodium hud on` in chat. The overlay appears during play after you close chat.

## Controls

Use `/sodium` for help. Commands are handled locally. The overlay starts off and culling stays under game control until changed.

| Command | Effect |
| --- | --- |
| `/sodium hud on` or `off` | Show or hide the overlay |
| `/sodium xyz off` or `on` | Toggle coordinates |
| `/sodium chunk off` or `on` | Toggle chunk and local X/Z |
| `/sodium facing off` or `on` | Toggle compass direction, yaw and pitch |
| `/sodium dimension off` or `on` | Toggle dimension and minimum height |
| `/sodium target off` or `on` | Toggle the targeted block position when available |
| `/sodium culling async`, `sync` or `off` | Set the native entity and block-entity culling override. The game's own culling setting takes priority when enabled |
| `/sodium hide-tags on` or `off` | Hide or show name tags behind blocks |

Settings persist in the mod’s own `settings.txt`. Avoid combining add-ons that change the same culling options. To restore full control to the game, disable this mod and restart.

The ARM64 loader exposes HUD lines, commands and a narrow set of native options. This edition omits desktop menus, advanced BetterF3 layout editing, inventory gestures, world management, shaders, texture changes and other game-code hooks. No desktop configuration or saves are imported.

## Build and test

Use Python 3.11+, Rust with edition 2024 support (tested with 1.100.1), and the [Google Android NDK](https://developer.android.com/ndk/downloads) (tested with r30). Point `ANDROID_NDK_HOME` at the extracted NDK root, then run these from the source root.

```sh
rustup target add aarch64-linux-android
python3 android/build.py
```

On Windows, use `python` in place of `python3`. The script runs the callback tests on the build machine, cross-compiles the shared library for API 26, checks its entry point and 16 KB alignment, and writes `dist/sodium_options_mobile.hnmod`.

The vendored [ABI 4 Rust file](https://github.com/Rayan-XOO/horizon/blob/4bd82ed45b724f919f1c91c6fa8508906d85d981/crates/horizon-native-abi/src/lib.rs) and its [MIT licence](abi/LICENSE) come from the pinned Android release. The game supplies the host side.

The library passed host tests and static binary inspection. Device installation, touch input, on-screen layout and actual culling still need verification on Android.
