# 1.3.1 desktop and 0.1.0 mobile verification

| Check | Result |
| --- | --- |
| Desktop archive | Native source package, SHA-256 `ce6c35c4caf4ad6e5cb3714ecc46771eb4d1c4e8738162f3a77523fc7e8304d0` |
| Windows x64 | The isolated launcher compiled the archive and all game hooks against `nightly-2026-12-30-66610a2`. All 28 Rust tests passed through both the pinned SDK and Cargo |
| Windows in-game | In a disposable Survival inventory, Shift-drag moved 9 stacks from grid to hotbar and back. All 45 items were preserved, with an empty cursor. Clean exit |
| Linux and macOS | Rust library built and test code type-checked for `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin` and `x86_64-apple-darwin` against the pinned Horizon API source. No native launcher, injected game hooks or gameplay run on these systems |
| Android ARM64 | The ABI 4 host test exercised the entry point, commands, defaults, HUD, negative chunks, culling callbacks, saved values and failed writes. NDK r30 generated an API 26 AArch64 library with a public `horizon_mod_entry`, 16 KB load alignment and only libc and libdl dynamic dependencies. No device or emulator run |

## Remaining device checks

Use a fresh profile. On Linux and macOS, launch the native build, open Video Settings, search for an option and confirm the inventory gesture. Check Linux data-pack discovery against a custom XDG folder and macOS search using Command+F. On Android, install the bundle, run `/sodium hud on` and verify settings survive a restart. Check culling with native entity culling set to Off. No performance benchmarks were run.

## Earlier Windows 1.3.0 checks

The target is Windows x64 and Horizon nightly-2026-12-30-66610a2. The December 24 build lacks the item tooltip hook.

The integration checks used disposable profiles with the same Rust code and local icons. All 38 switches were exercised. The checks covered persistence of the BetterF3 layout, keyboard controls, colors, stock menu recovery, chest render distance, connected and animated textures, player lighting, inventory transfers, chat, statistics, advancements and world protection. A test save retained its block and inventory contents after reopening.

The public build uses distributable artwork. The launcher compiled it separately. The Rust suite passed 26 tests. The precompiled archive is checked against the public mod sources and the pinned SDK.

Remote multiplayer, sound, every combination of settings and other Horizon revisions were outside these checks. No performance benchmarks were run.

The public build was also checked with a nine-stack chest. A fast Shift-drag across the row and back into the inventory moved all nine stacks exactly once. With Shift Drag Quick Move off, only the original shift-click moved a stack.

In the survival inventory, the same gesture moved nine different stacks from the main grid to the hotbar and back. All 45 items were accounted for and the cursor was empty after both transfers. A separate barrel test also moved all nine stacks.
