# v1.3.0 verification

The target is Windows x64 and Horizon nightly-2026-12-30-66610a2. The December 24 build lacks the item tooltip hook.

The integration checks used disposable profiles with the same Rust code and local icons. All 38 switches were exercised. The checks covered persistence of the BetterF3 layout, keyboard controls, colors, stock menu recovery, chest render distance, connected and animated textures, player lighting, inventory transfers, chat, statistics, advancements and world protection. A test save retained its block and inventory contents after reopening.

The public build uses distributable artwork. The launcher compiled it separately. The Rust suite passed 26 tests. The precompiled archive is checked against the public mod sources and the pinned SDK.

Remote multiplayer, sound, every combination of settings and other Horizon revisions were outside these checks. No performance benchmarks were run.

The public build was also checked with a nine-stack chest. A fast Shift-drag across the row and back into the inventory moved all nine stacks exactly once. With Shift Drag Quick Move off, only the original shift-click moved a stack.

In the survival inventory, the same gesture moved nine different stacks from the main grid to the hotbar and back. All 45 items were accounted for and the cursor was empty after both transfers. A separate barrel test also moved all nine stacks.
