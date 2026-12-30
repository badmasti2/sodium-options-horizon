# Credits and redistribution

The original Rust implementation and packaging scripts are MIT-licensed. The [licence and notices](../LICENSE) travel inside the public source package. No upstream Java code, Java mod archives, game files, shader packs or resource packs are bundled. The project names describe the controls or compatibility being provided. They do not indicate endorsement.

## Bundled artwork

The public package includes these PNGs unchanged. The source files are under [sprites](../assets/sodium_options/textures/gui/sprites), with one copy of the Reese's icon at the package root.

| Project and version examined | Credit | Distribution basis |
| --- | --- | --- |
| [Mod Menu 22.0.0-rc.3](https://github.com/TerraformersMC/ModMenu) | Prospector and Mod Menu contributors | MIT. The mod icon and configure, filters and mods button states use the notice in LICENSE_modmenu. |
| [Reese's Sodium Options 2.2.9](https://github.com/FlashyReese/reeses-sodium-options) | FlashyReese | MIT. Project icon with the original LICENSE.txt notice. |
| [Distant Horizons 3.5.0](https://gitlab.com/distant-horizons-team/distant-horizons) | Logo by Pankakes, 2024 | The logo and logo button retain [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) under LICENSE-LOGOS.txt. The mod declares LGPL-3 separately. |

## Other references

The following declarations come from the examined distributions. The public package uses game items for these entries. It makes no claim that a code licence grants trademark rights or separately licensed artwork rights.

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

The optional personal build reads only the exact icon entries and SHA-256 values listed in [package.py](../package.py). Those files retain their original terms. Do not distribute the personal package or commit its contents. The public release uses only the default build.

## Runtime and screenshots

[Horizon](https://github.com/horizon-rust/horizon/tree/ee172b7b26ebc080a62d0914363e5e3c4de68c84) is an LGPL-3.0-or-later dependency. Horizon Launcher supplies its SDK, the mixin compiler and the native game. The separate Windows ZIP contains the mod DLL and a patch DLL with five modified Horizon functions. The generated patch source, Horizon notices, LGPL and GPL texts are in `patch-source`. MIT applies only to the project's original work. The client and runtime are supplied separately by the user.

Screenshots document the public configuration running in Horizon. They show game assets and third-party interfaces that remain the property of their respective owners. The code licence does not grant rights to those assets. See the [Minecraft usage guidelines](https://www.minecraft.net/en-us/usage-guidelines).
