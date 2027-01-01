# Desktop 2.1.0

Windows x64, Horizon `nightly-2027-01-01-0632bb9`, Minecraft Java Edition 26.4.1. Checks used temporary profiles and local test worlds with sound enabled. The mod suite passed 329 tests and the voice engine passed 36.

## In-game audio checks

The launcher build completed an 81-step game script. The table shows the native audio channel settings when the same bell event started in five environments. Lower cutoffs remove more high frequencies. The three sends control how much audio reaches each of Horizon's reverberation buses. These readings demonstrate routing and filtering. They cannot establish listening quality.

| Scene | Low-pass cutoff | Reverb sends |
| --- | ---: | --- |
| Open terrain | 19,657 Hz | 0.266 / 0.035 / 0.002 |
| Behind a stone wall | 4,658 Hz | 0.522 / 0.041 / 0.002 |
| Enclosed stone room | 19,724 Hz | 0.880 / 0.880 / 0.119 |
| Constructed underground cavern | 19,657 Hz | 0.286 / 0.371 / 0.770 |
| Underwater | 6,538 Hz | 0.344 / 0.447 / 0.880 |

- Walking, sprinting, jumping, landing, foliage and equipped footwear exercised layered audio. Command-triggered hostile, neutral and player step events selected stone, wood and grass. Silent mobs and remote gait detection remain limited.
- A 37-step resource test mapped stone to a custom sound in a temporary resource pack. Native playback started the custom event for player and hostile steps. Clearing the mapping and pressing F3 + T restored the bundled stone profile in the same world.
- The voice and sound menus opened in-game. Synthetic samples checked spatial filtering, non-positional exclusion, queue clearing and zero direct gain on the reflection signal. No live call, physical microphone test or multiplayer session was performed.

The independently rebuilt Windows ZIP passed its runtime and library checksum checks. It completed a 42-step game script covering the bell, wall, entity steps, walking, cavern and voice menu. The mod source and resources embedded in the ZIP match all 1,300 files in the public launcher archive.

No performance tests were run. Linux, macOS and Android gameplay remain unverified.

# Desktop 2.0.1

On Windows x64 with Horizon 66610a2, the bundle passed 321 tests and the voice engine passed 36. Both the final launcher package and the independently rebuilt Windows ZIP completed a 104-step isolated game script with 20 captures each. Checks included opening the compact voice UI, changing sliders and activation mode, key assignment, audio menus and closing the menu. Group UI checks used simulated data in a separate development build. Live voice and multiplayer quality remain unverified.

The same Rust library passed Cargo checks for Linux x86-64 and macOS Intel and Apple Silicon. The Windows host used an explicit asound link declaration for the Linux check. These were compile checks only. No performance benchmarks were run.

## Earlier verification

# Desktop 1.3.4 verification

Target: Windows x64, Horizon `nightly-2026-12-30-66610a2`, Minecraft Java Edition 26.4.1. Only isolated test profiles were used.

| Artifact | Functional checks |
| --- | --- |
| Public launcher archive | SHA-256 `d1ef07256afbfe9800cd9bbeef316c36479830a95fd09fd92ae4a93c270c7d37`. Launcher compiled the native mod and applied its hooks. The client rendered a custom cow and distinct normal and charged creeper textures. Searching Mod Menu for entity integrations showed EMF and ETF switches. Clean exit. |
| Precompiled Windows ZIP | Extracted the distribution, ran Prepare.ps1 against a matching local runtime and started that client in an empty profile. A terrain fixture displayed connected, repeating and random textures. Clean exit. |
| Development package | The Rust sources match the public package. This build used extra local icons, excluded from public downloads. Four focused Rust checks passed covering settings, defaults and discarding pending reloads. Three game sessions covered the four EMF/ETF combinations, conditional models, pack reloads, Fusion materials and Fresh Animations 1.11.3. |

The baby piglin and villager rendered with missing-part diagnostics. A Fusion cube also logged a generic loader warning while the native connection renderer drew the correct edge and center tiles. See [MISSING_API.md](../MISSING_API.md) for remaining limits.

No benchmarks or multiplayer checks were run. Linux, macOS and Android were not tested for this update. Earlier checks below refer to their stated versions only.

## Earlier 1.3.1 desktop and 0.1.0 mobile verification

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
