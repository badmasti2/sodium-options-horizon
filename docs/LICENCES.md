# Credits and redistribution

The [MIT grant](../LICENSE) covers the original Rust implementation and packaging work of this project. The public launcher archive contains the original notices for the included code and artwork. Project names identify compatibility and inspiration. None of the upstream teams sponsors or maintains this package.

## Native code and build inputs

- [Horizon 66610a2](https://github.com/horizon-rust/horizon/tree/66610a21ef0f07dd79a9c333f58d96a10c3b4186) by Ludovic Marie and contributors uses LGPL-3.0-or-later. The optional Windows ZIP includes the generated source of the changed functions and entry points in `patch-source/`, with the Horizon licence, GPL v3 text and third-party notices. The launcher supplies the original runtime and SDK separately. The [build guide](BUILD.md) describes how to rebuild or replace the libraries.
- [AppleSkin for Horizon 0.2.1](https://github.com/Jorungandr/horizon-rust-mods/tree/main/native/appleskin) by Jorungandr was adapted for the settings menu, HUD and tooltip hooks. The MIT notice, the original [AppleSkin](https://github.com/squeek502/AppleSkin) credits and The Unlicense for the saturation artwork are in [LICENSE](../LICENSE).
- The public package contains no Java mod executables, game client, prepared game resources or shader packs. The screenshots show the menus running with separately installed resources.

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

The table records the upstream projects and versions used as references. An entry here does not mean that upstream Java code, its complete feature set or its logo is included. The public picker draws its controls without the optional Iris texture. The [local artwork option](BUILD.md#personal-artwork) takes locally supplied files. It grants no additional redistribution rights.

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
