# Sodium Options Mobile 2.0.1

**Experimental. Untested on Android.** Built for the 64-bit [saryu14-hyc Android fork](https://github.com/saryu14-hyc/horizon-android/tree/669cfae4856ea4d2dabf01392c22f75aa1382dd5) running Minecraft 26.3. The fork's Wasm runtime passed the 10-step sandbox test. Touch input, graphics and device installation still need verification.

[Download sodium_options_mobile.hmod](https://raw.githubusercontent.com/badmasti2/sodium-options-horizon/main/android-wasm/sodium_options_mobile.hmod)

SHA-256 `5497c7d1b02fa518336477609d9d4b6b41651a54ea968a150929eba00270282d`

## Installation

Import the file in the Android launcher using a separate test profile. Disable overlapping standalone zoom, minimap and recipe mods first. Open **Options → Mods → Sodium Options Mobile**. Keep desktop saves separate. This mod cannot satisfy a missing desktop mod warning.

- Use `/sodium hud on` to show position, chunk, facing, dimension and target information. Individual rows can be switched off.
- Choose minimap position, size, shape, scale and rotation.
- Use Start zoom and Stop zoom in settings, type `/sodium zoom on` or `/sodium zoom off`, or hold Z and scroll with a keyboard and mouse.
- Search items and view recipes and uses. Some gestures require a mouse or keyboard.

This is a subset for the sandbox API. It has no desktop mixins, voice transport or Java voice screens. The older [native Android preview](../android/README.md) targets a different launcher.

## Build and test

Install Rust with the wasm32-unknown-unknown target and the cargo-horizon-mod tool from the fork revision linked above. From this directory run the following commands. For public builds use Rust's --remap-path-prefix to remove local paths from diagnostics.

```sh
cd mobile
cargo horizon-mod build
cargo horizon-mod test
```

The [zoom, minimap and recipe modules](mobile/src) adapt Horizon's official examples from that revision. The SDK is included with its standalone manifest. See the [MIT notice](mobile/LICENSE).
