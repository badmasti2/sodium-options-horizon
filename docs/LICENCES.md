# Credits and redistribution

The [MIT grant](../LICENSE) covers the original Rust implementation and packaging work of this project. The default build includes the original notices for the bundled code and artwork. Project names identify compatibility and inspiration. None of the upstream teams sponsors or maintains this package.

## Maps and Java pack support

The map code in `src/atlas/` adapts [Horizon Atlas 0.2.0](https://github.com/MrCloudy2/horizon-atlas/releases/tag/v0.2.0). Its MIT licence and the Nirokx and MrCloudy2 notices are included in [LICENSE](../LICENSE). Xaero’s names describe the interface inspiration. The project distributes no Xaero’s binaries, code or artwork. EMF, ETF, Better Mount HUD and Fancy World Animations are native adaptations. No Java mods or test resource packs are bundled.

## Android edition

The mobile package uses [horizon-native-abi](https://github.com/Rayan-XOO/horizon/tree/4bd82ed45b724f919f1c91c6fa8508906d85d981/crates/horizon-native-abi) from Horizon for Android 0.4.7. The unmodified mod-side Rust file and [upstream MIT notice](../android/abi/LICENSE) are in `android/abi`. The native package includes both MIT notices in `mixins/sodium_options_mobile/LICENSE`. The Google Android NDK is a separate build tool.

## Native code and build inputs

- [Horizon 0632bb9](https://github.com/horizon-rust/horizon/tree/0632bb989214233e82dcd837950a521c15d97d02) by Ludovic Marie and contributors uses LGPL-3.0-or-later. Horizon Launcher provides the runtime, compiler and SDK. See [Build from source](BUILD.md).
- [AppleSkin for Horizon 0.2.1](https://github.com/Jorungandr/horizon-rust-mods/tree/main/native/appleskin) by Jorungandr was adapted for the settings menu, HUD and tooltip hooks. The MIT notice, the original [AppleSkin](https://github.com/squeek502/AppleSkin) credits and The Unlicense for the saturation artwork are in [LICENSE](../LICENSE).
- The default archive contains no Java mod executables, game client, prepared game resources or shader packs.

## Bundled artwork

| Project and version examined | Credit | Distribution basis |
| --- | --- | --- |
| [Mod Menu 22.0.0-rc.3](https://github.com/TerraformersMC/ModMenu) | Prospector and Mod Menu contributors | MIT. The mod icon and configure, filters and mods button states use the notice in LICENSE_modmenu. |
| [Reese's Sodium Options 2.2.9](https://github.com/FlashyReese/reeses-sodium-options) | FlashyReese | MIT. Project icon with the original LICENSE.txt notice. |
| [Distant Horizons 3.5.0](https://gitlab.com/distant-horizons-team/distant-horizons) | Logo by Pankakes, 2024 | The logo and logo button retain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) under LICENSE-LOGOS.txt. The mod declares LGPL-3 separately. |
| [Eating Animation Fork 6.0.2](https://github.com/Fring-BS/Eating-Animation-Fork) | theone_ss, Fring and contributors | MIT. Icon, food textures and model resources adapted for Horizon. |
| [Visuality 0.8.0](https://github.com/PinkGoosik/visuality) | Alexey Belyaev | MIT. Icon and particle art. |
| [Smooth Scrolling Refurbished 1.11.1](https://github.com/JustAlittleWolf/SmoothScrollingRefurbished) | JustAlittleWolf | MIT. Icon. |
| [ChatAnimation 1.3.7](https://github.com/Ezzenix/ChatAnimation) | Ezzenix | MIT. Icon. |
| [Shulker Box Tooltip 5.4.4](https://github.com/MisterPeModder/ShulkerBoxTooltip) | Yanis Guaye | MIT. Icon and preview sprite. |

All bundled MIT notices are in [LICENSE](../LICENSE). The unmodified Distant Horizons logo files retain their separate [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) terms.

## Compatibility references

The table records the upstream projects and versions used as references. An entry here does not mean that upstream Java code, its complete feature set or its logo is included. The default picker draws its controls without the optional Iris texture. The [local artwork option](BUILD.md#personal-artwork) takes locally supplied files. It grants no additional redistribution rights.

| Project | Version | Author or team | Declared terms |
| --- | --- | --- | --- |
| [Sodium](https://github.com/CaffeineMC/sodium) | 0.9.4 | JellySquid and CaffeineMC | [PolyForm Shield 1.0.0](https://polyformproject.org/licenses/shield/1.0.0) |
| [Animatica Refabricated](https://github.com/coredex-source/AnimaticaRefabricated) | 0.8.0-beta.1 | FoundationGames and coredex-source | LGPLv3 |
| [Better Block Entities](https://github.com/ceeden/betterblockentities) | 1.5.1 | ceeden | LGPLv3 |
| [Continuity](https://github.com/PepperCode1/Continuity) | 3.0.1 | PepperCode1 | LGPL-3.0-only |
| [Iris](https://github.com/IrisShaders/Iris) | 1.12.5 | coderbot, IMS212, Justsnoopy30 and FoundationGames | LGPL-3.0-only |
| [More Culling](https://github.com/fxmorin/moreculling) | 1.10.0-beta.1 | FX - PR0CESS and 1Foxy2 | GPL-3.0-only |
| [Sodium Extra](https://github.com/FlashyReese/sodium-extra-fabric) | 0.9.10 | FlashyReese | LGPLv3 |
| [3D Skin Layers](https://github.com/tr7zw/3d-skin-layers) | 1.12.0 | tr7zw | tr7zw Protective License |
| [Fusion](https://github.com/SuperMartijn642/Fusion) | 1.3.20 | SuperMartijn642 | All rights reserved |
| [Chat Heads](https://github.com/dzwdz/chat_heads) | 1.3.8 | dzwdz, Fourmisain | MPL-2.0 |
| [ChatAnimation](https://github.com/Ezzenix/ChatAnimation) | 1.3.7 | Ezzenix | MIT |
| [Confirm Reset Keys](https://codeberg.org/MicrocontrollersDev/ConfirmResetKeys) | 1.0.2 | Microcontrollers | LGPLv3 |
| [EaseGUI](https://github.com/Weyne1/EaseGUI) | 1.0.0+26.3 | Weyne1 | LGPLv3 |
| [Eating Animation Fork](https://github.com/Fring-BS/Eating-Animation-Fork) | 26.4.1+6.0.2 | theone_ss, spusik_, PinkGoosik, DoctorNight1, Fring | MIT |
| [LambdaBetterGrass](https://github.com/LambdAurora/LambdaBetterGrass) | 2.9.1+26.3 | LambdAurora | Lambda License |
| [Remove Reloading Screen](https://github.com/dima-dencep/rrls) | 5.3.0+mc.26.4.1 | dima_dencep | OSL-3.0 |
| [Shulker Box Tooltip](https://github.com/MisterPeModder/ShulkerBoxTooltip) | 5.4.4+26.4 | MisterPeModder | MIT |
| [Smooth Scrolling Refurbished](https://github.com/JustAlittleWolf/SmoothScrollingRefurbished) | 1.11.1 | JustAlittleWolf | MIT |
| [Smooth Swapping](https://github.com/Schauweg/Smooth-Swapping) | 0.9.11 | Schauweg, Riflusso | GNU LGPL 3.0 |
| [Visuality](https://github.com/PinkGoosik/visuality) | 0.8.0+26.4 | PinkGoosik | MIT |

## Reference projects

The Java projects below are references for the Rust integrations. BetterF3 module names, defaults, layout and motion are adapted from BetterF3 20.0.0 under the MIT licence. Its full notice is in the root LICENSE. The Java JAR and Java source tree are excluded. Their licences apply to their respective upstream projects. See the existing notices for AppleSkin and the earlier integrations.

| Reference project | Maintainer | Upstream licence |
| --- | --- | --- |
| [Soul Fire'd](https://github.com/Crystal-Nest/soul-fire-d/tree/e8f3144f300dad329f4fa87b35215b3a14531881) | Crystal-Nest | Crystal Nest Community License v1 |
| [Better Statistics Screen](https://github.com/TheCSDev/betterstats/tree/3cf71df88c5ca4a6c4cfafea88cb5ec749dc7ea2) | TheCSDev | TheCSDev custom licence |
| [Better Advancements](https://github.com/way2muchnoise/BetterAdvancements/tree/45764197d929bd59524ae5fa7a42da6c5c6c0b5e) | way2muchnoise | Don’t Be a Jerk (non-commercial) |
| [Simple Datapacks](https://github.com/BizCub/simple-datapacks/tree/c1debeae07734ecffd8285cf251df89562b5f1e7) | BizCub | MIT |
| [Delete Worlds To Trash](https://github.com/Fuzss/delete-worlds-to-trash/tree/04b0f9acd074672ba8fe8d0356e27f77b204bda6) | Fuzss | MPL-2.0 |
| [BetterF3](https://github.com/TreyRuffy/BetterF3/tree/d7c9ba60bad11e68dbfb7f1a210bb2c74e4bcc2f) | TreyRuffy | MIT |
| [Cherished Worlds](https://github.com/illusivesoulworks/cherishedworlds/tree/e5a566e94fbb80d3a1b0ae4681f1566143a75f91) | illusivesoulworks | LGPL-3.0-or-later |
| [FastQuit](https://github.com/contariaa/FastQuit/tree/8efed17360a89ca0b23d56a88830a2b3d535eeed) | contariaa | MIT |
| [InvMove](https://github.com/PieKing1215/InvMove/tree/194f3f18b8aa6cf21def34066e1dd04e4c9fc0c6) | PieKing1215 | LGPL-3.0 |
| [Mouse Tweaks](https://github.com/YaLTeR/MouseTweaks/tree/7b957a0174e3303f4e1a345d529b46874f61de89) | YaLTeR | BSD-3-Clause |
| [Fancy Toasts](https://github.com/Bivrik/FancyToasts/tree/14efeeffb3dc25ed9c27b6a37669d7d37b92af31) | Bivrik | MIT |
| [More Chat History](https://github.com/JackFred2/MoreChatHistory/tree/b5e8bd8a46f0ac2c458427f4682a5d55e7e4276a) | JackFred2 | CC0-1.0 |
| [Sodium Dynamic Lights](https://github.com/txnimc/SodiumDynamicLights/tree/e8fac07765da4273c25c16bd508b09bbe90550cc) | txnimc | MIT |
| [Status Effect Bars](https://github.com/A5b84/status-effect-bars/tree/c67ecb869a4c575137d2087cf7be4db92ec964a3) | A5b84 | LGPL-3.0 |

## Audio in 2.1.0


* [Sound Physics Remastered](https://github.com/henkelmax/sound-physics-remastered/tree/841bf2048716d6d0f06509d9f6e6f9b29c1b45c8) supplied behavioral and configuration references. Its GPL Java implementation is not bundled. [The existing Horizon port](https://github.com/Sparticle62ops/horizon-sound-physics-remastered/tree/0ac5363878b2b4163959d801db3da50bd1a83344) was reviewed for comparison. This mod connects an independent Rust implementation to the client’s own sound hooks.
* [Presence Footsteps](https://github.com/Sollace/Presence-Footsteps/tree/30546ca055b1cbdae57659f74dcf66becca28a2a) supplied the behavior and settings reference. Mono effects and maps come from [Presence Footsteps Open Source](https://github.com/NGSpace/Presence-Footsteps-Open-Source/tree/14b61c446f7c807992466f8626e3e2aafd1aa9f9). The archive includes its MIT notice, copyright 2019 Mine Little Pony. The sound namespace, event aliases and material maps have been adapted for Horizon. Credit goes to Ha3, Sollace, NGSpace and contributors.

The public package includes 455 mono effects and adapted profiles under the MIT notice reproduced in [LICENSE](../LICENSE). The original commercial-use-restricted Java audio collection is excluded.

## Desktop 2.1.0

The 2.1.0 distribution adapts the following projects. The source revisions, modification notices and upstream licence texts are in [LICENSE](../LICENSE). The MIT grant for this project applies to original work only. The source archive includes the modified libraries and scripts to rebuild the combined mod. The public voice panel and symbols are original pixel graphics. No Simple Voice Chat JAR textures are distributed.

- [Freecam+ 2.0.1](https://github.com/umbx-dot/horizon-freecam/tree/f4509d8755ad3ee694928ac9325744e4711bce69)
- [Bobby Horizon 0.1.6](https://github.com/zclut/bobby-horizon/tree/0bc925b9196f3269f76b3b42f911dac8b2dda2b4)
- [Zoomify 2.17.2-horizon.2](https://github.com/ItsTheLemon/horizon-zoomify/tree/90f184b7a4961e4ea709dbb7d9e1b622380dc18d)
- [Hipped´s Just Enough Items for Horizon 0.10.12](https://github.com/HippedPainter68/hippeds-jei/tree/4b0f4bb48744a7b2d01286e5781efd938858490d)
- [Falling Leaves 0.22.3](https://github.com/AdLf0208/fallingleaves/tree/214f0ffb744dff027a42a6faba4aa1e72eea31bd)
- [Horizon Voice Chat 2.0.0](https://github.com/Nirokx/horizon-voice-chat/tree/ca2c18fdff02168053e76c470e12f0680b6c3438)
- [Replay Studio 0.2.1](https://github.com/horizon-rust/horizon-mods/tree/850272bff6f5eae67d04af3b207ad97d0f5e670e/native/replay-studio)
- [ukus_armor_hud 1.0.0](https://github.com/Sparticle62ops/horizon-ukus-armor-hud/tree/2adedf1f23c2f748bce15ab07df52b40619cde71)
- [Capes 1.0.1](https://github.com/Sparticle62ops/horizon-capes/tree/2f965ee987008d1953f2a72b8b77ffc30c410200)
- [Flowing Capes 1.2.4](https://github.com/GePandaYT/horizon-mods/tree/c25ed41dd153a886eb70eb98dddbc7d7a3448343/flowing_capes)

See the [Android Wasm edition](../android-wasm/README.md) for the separate mobile notices.
