//! Only capabilities in the pinned game appear here. Keys name options.txt,
//! Horizon's graphics, its extras, or this mod's own display preferences.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Check,
    Choice(&'static [(&'static str, &'static str)]),
    Range(i32, i32, i32, &'static str),
    Link(&'static str),
}
#[derive(Clone, Copy)]
pub struct Row {
    pub name: &'static str,
    pub key: &'static str,
    pub kind: Kind,
    pub gap: bool,
}
use Kind::*;

const fn row(name: &'static str, key: &'static str, kind: Kind) -> Row {
    Row {
        name,
        key,
        kind,
        gap: false,
    }
}
impl Row {
    const fn gap(mut self) -> Self {
        self.gap = true;
        self
    }
    pub fn explanation(self) -> &'static str {
        match self.key {
            "g.workers" => {
                "Worker threads for chunk loading and meshing. Auto lets Horizon choose."
            }
            "g.caveCulling" => {
                "Skip enclosed sections of the world using Horizon's visibility checks."
            }
            "g.gpuCulling" => {
                "Use Horizon's GPU visibility checks when supported by the current rendering backend."
            }
            "g.greedyMeshing" => {
                "Combine compatible faces. Requires smooth lighting off and biome blend at zero."
            }
            "g.leafCulling" => {
                "Hidden Faces preserves the outside of the canopy. More aggressive modes can change how the leaves look."
            }
            "g.lodDistance" => {
                "How far to draw Horizon's distant terrain beyond normal chunks. Zero switches it off."
            }
            "g.lodDiskCacheMiB" => "How much disk space Horizon may use for distant terrain.",
            "g.uploadBudgetKiB" => "Maximum chunk mesh data uploaded per frame. Zero is unlimited.",
            "g.chunkUpdates" => "Maximum chunk updates per frame. Zero is unlimited.",
            "x.threeDSkinLayers" => {
                "Give the outer layer of player skins depth. Only nontransparent pixels in an outer layer can protrude."
            }
            "g.animatedTextures" => "Animate textures in Horizon's block atlas.",
            "v.renderDistance" => "How many chunks around the player are fully rendered.",
            "v.simulationDistance" => {
                "How far around the player the local world simulates blocks and entities."
            }
            "v.enableVsync" => "Synchronize frame presentation to your display's refresh rate.",
            "v.guiScale" => {
                "Change the size of menus and the HUD. Auto uses the available screen space."
            }
            "g.entityCulling" | "g.particleCulling" => {
                "Use Horizon's existing visibility checks, either on the main thread or asynchronously."
            }
            "g.resolutionScale" => {
                "Resolution used to draw the world. The menus stay at native display resolution."
            }
            "g.overlay" => "Use Horizon's performance display.",
            "packs" => {
                "Choose a compatible resource pack in Horizon. The game supplies the texture support."
            }
            "shader_packs" => "Select and configure packs with Horizon's native shader loader.",
            _ if self.key.starts_with("g.blockEntityCache") => {
                "Use Horizon's cached block entity geometry for this type."
            }
            _ => "",
        }
    }
}

pub struct Group {
    pub name: &'static str,
    pub sprite: &'static str,
    pub pixels: f32,
    pub accent: u32,
    pub light: u32,
    pub dark: u32,
    pub description: &'static str,
    pub tabs: &'static [(&'static str, &'static [Row])],
}

const CULL: Kind = Choice(&[
    ("off", "Off"),
    ("sync", "Synchronous"),
    ("async", "Asynchronous"),
]);
const PARTICLES: Kind = Choice(&[("0", "All"), ("1", "Decreased"), ("2", "Minimal")]);
const LEAVES: Kind = Choice(&[
    ("off", "Default"),
    ("hidden", "Hidden Faces"),
    ("solid", "Solid"),
    ("solid_aggressive", "Solid Aggressive"),
    ("hollow", "Hollow"),
]);
const SHADER: Row = row("Shader Pack List...", "shader_packs", Link("shader_packs"));
const PACKS: Row = row("Resource Packs...", "packs", Link("packs"));
pub const BBE: usize = 2;
pub const DH: usize = 9;
pub const SKIN: usize = 8;
pub const RAIL: usize = 8;
pub static GROUPS: &[Group] = &[
    Group {
        name: "Sodium",
        sprite: "sodium",
        pixels: 128.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Display, quality and performance options for Horizon.",
        tabs: &[
            (
                "General",
                &[
                    row(
                        "Render Distance",
                        "v.renderDistance",
                        Range(2, 128, 1, " chunks"),
                    ),
                    row(
                        "Simulation Distance",
                        "v.simulationDistance",
                        Range(5, 32, 1, " chunks"),
                    ),
                    row("Brightness", "v.gamma", Range(0, 100, 1, "%")),
                    row("GUI Scale", "v.guiScale", Range(0, 8, 1, "x")).gap(),
                    row("Fullscreen Mode", "v.fullscreen", Check),
                    row("VSync", "v.enableVsync", Check),
                    row("Max Framerate", "v.maxFps", Range(10, 260, 10, " fps")),
                    row(
                        "Attack Indicator",
                        "v.attackIndicator",
                        Choice(&[("0", "Off"), ("1", "Crosshair"), ("2", "Hotbar")]),
                    )
                    .gap(),
                    row("Autosave Indicator", "v.showAutosaveIndicator", Check),
                    row("Horizon Graphics...", "graphics", Link("graphics")).gap(),
                ],
            ),
            (
                "Quality",
                &[
                    row("Fog", "g.fog", Check),
                    row(
                        "Clouds",
                        "v.renderClouds",
                        Choice(&[("false", "Off"), ("fast", "Fast"), ("true", "Fancy")]),
                    ),
                    row(
                        "Cloud Distance",
                        "v.cloudRange",
                        Range(2, 128, 1, " chunks"),
                    ),
                    row("Weather", "g.weather", Check),
                    row(
                        "Leaves",
                        "v.cutoutLeaves",
                        Choice(&[("false", "Fast"), ("true", "Fancy")]),
                    ),
                    row("Particles", "v.particles", PARTICLES),
                    row("Smooth Lighting", "v.ao", Check),
                    row("Biome Blend", "v.biomeBlendRadius", Range(0, 7, 1, "")),
                    row(
                        "Entity Distance",
                        "v.entityDistanceScaling",
                        Range(50, 500, 25, "%"),
                    )
                    .gap(),
                    row("Entity Shadows", "v.entityShadows", Check),
                    row("Vignette", "v.vignette", Check),
                    row("Improved Transparency", "v.improvedTransparency", Check),
                    row("Mipmap Levels", "v.mipmapLevels", Range(0, 4, 1, "")).gap(),
                    row(
                        "Resolution Scale",
                        "g.resolutionScale",
                        Range(50, 200, 1, "%"),
                    ),
                ],
            ),
            (
                "Performance",
                &[
                    row("Chunk Update Threads", "g.workers", Range(0, 64, 1, "")),
                    row("Use Cave Culling", "g.caveCulling", Check).gap(),
                    row("Use Entity Culling", "g.entityCulling", CULL),
                    row("Particle Culling", "g.particleCulling", CULL),
                    row(
                        "Chunk Upload Budget",
                        "g.uploadBudgetKiB",
                        Range(0, 65536, 256, " KiB"),
                    )
                    .gap(),
                    row(
                        "Chunk Updates per Frame",
                        "g.chunkUpdates",
                        Range(0, 512, 1, ""),
                    ),
                    row(
                        "GPU Culling",
                        "g.gpuCulling",
                        Choice(&[("auto", "Auto"), ("true", "On"), ("false", "Off")]),
                    ),
                    row("Greedy Meshing", "g.greedyMeshing", Check),
                ],
            ),
        ],
    },
    Group {
        name: "Animatica Refabricated",
        sprite: "animatica",
        pixels: 256.,
        accent: 0xffab94e4,
        light: 0xffd2c0ff,
        dark: 0xff8d80af,
        description: "Plays compatible texture animations from active resource packs.",
        tabs: &[(
            "Animatica",
            &[row("Animated Textures", "g.animatedTextures", Check), PACKS],
        )],
    },
    Group {
        name: "BBE",
        sprite: "betterblockentities",
        pixels: 128.,
        accent: 0xffc68e46,
        light: 0xffffca8b,
        dark: 0xff98764c,
        description: "Native block entity mesh caches for signs, chests, banners and more.",
        tabs: &[
            ("General", &[row("Enable BBE", "cache", Check)]),
            (
                "Optimizations",
                &[
                    row("Optimize Sign", "g.blockEntityCacheSigns", Check),
                    row("Optimize Chest", "g.blockEntityCacheChests", Check),
                    row("Optimize Banner", "g.blockEntityCacheBanners", Check),
                    row(
                        "Optimize Shulker Box",
                        "g.blockEntityCacheShulkerBoxes",
                        Check,
                    ),
                    row(
                        "Optimize Decorated Pot",
                        "g.blockEntityCacheDecoratedPots",
                        Check,
                    ),
                    row("Optimize Bell", "g.blockEntityCacheBells", Check),
                    row(
                        "Optimize Copper Golem Statue",
                        "g.blockEntityCacheCopperGolemStatues",
                        Check,
                    ),
                ],
            ),
        ],
    },
    Group {
        name: "Continuity",
        sprite: "continuity",
        pixels: 16.,
        accent: 0xffe4d394,
        light: 0xfffff1c0,
        dark: 0xffafa580,
        description: "Choose connected textures using Horizon's built-in resource pack support.",
        tabs: &[("Continuity", &[PACKS])],
    },
    Group {
        name: "Iris",
        sprite: "iris",
        pixels: 256.,
        accent: 0xfff556e2,
        light: 0xffff8af0,
        dark: 0xffbc5db0,
        description: "Select shader packs and configure their settings.",
        tabs: &[
            ("Shader Packs", &[SHADER]),
            (
                "Settings",
                &[SHADER, row("Shadow Cache", "g.shadowCache", Check)],
            ),
        ],
    },
    Group {
        name: "More Culling",
        sprite: "moreculling",
        pixels: 128.,
        accent: 0xffcde494,
        light: 0xffedffc0,
        dark: 0xffa2af80,
        description: "Use the visibility and leaf culling modes already available in Horizon.",
        tabs: &[
            (
                "General Culling",
                &[
                    row("Cave Culling", "g.caveCulling", Check),
                    row("Entity Culling", "g.entityCulling", CULL),
                    row(
                        "Entity Culling Precheck",
                        "g.entityCullingPrecheck",
                        Range(0, 512, 1, ""),
                    ),
                    row("Particle Culling", "g.particleCulling", CULL),
                    row(
                        "GPU Culling",
                        "g.gpuCulling",
                        Choice(&[("auto", "Auto"), ("true", "On"), ("false", "Off")]),
                    ),
                ],
            ),
            (
                "Leaves Culling",
                &[row("Leaves Culling Mode", "g.leafCulling", LEAVES)],
            ),
        ],
    },
    Group {
        name: "Sodium Extra",
        sprite: "sodium-extra",
        pixels: 128.,
        accent: 0xffab94e4,
        light: 0xffd2c0ff,
        dark: 0xff8d80af,
        description: "Animation, particle, weather and performance display controls.",
        tabs: &[
            (
                "Animations",
                &[row("Block Animations", "g.animatedTextures", Check)],
            ),
            (
                "Particles",
                &[
                    row("Particles", "v.particles", PARTICLES),
                    row("Hide Block Particles", "x.hideBlockParticles", Check),
                ],
            ),
            (
                "Details",
                &[
                    row("Sky", "g.sky", Check),
                    row("Weather", "g.weather", Check),
                    row("Hide Lightning Flashes", "v.hideLightningFlashes", Check),
                ],
            ),
            (
                "Render",
                &[
                    row("Fog", "g.fog", Check),
                    row("Entity Shadows", "v.entityShadows", Check),
                    row("View Bobbing", "v.bobView", Check),
                    row("Vignette", "v.vignette", Check),
                ],
            ),
            (
                "Extras",
                &[
                    row(
                        "FPS Display",
                        "g.overlay",
                        Choice(&[("off", "Off"), ("fps", "FPS"), ("graph", "Graph")]),
                    ),
                    row("3D Skin Layers", "x.threeDSkinLayers", Check).gap(),
                ],
            ),
        ],
    },
    Group {
        name: "Reese's Sodium Options",
        sprite: "reeses-sodium-options",
        pixels: 512.,
        accent: 0xffcde494,
        light: 0xffedffc0,
        dark: 0xffa2af80,
        description: "Search, navigate and edit video settings from this sidebar.",
        tabs: &[(
            "Reese's Sodium Options",
            &[
                row("Tab Header Icons", "m.icons", Check),
                row("Use Mod Colors", "m.colors", Check),
                row("Collapsible Headers", "m.collapse", Check),
                row("Reduced Motion", "m.reduced", Check),
                row("Show Donation Button", "m.coffee", Check),
                row("Shift + Scroll", "m.shift", Check),
                row("Tooltips", "m.tips", Check),
            ],
        )],
    },
    Group {
        name: "3D Skin Layers",
        sprite: "skinlayers3d",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Horizon’s native player skin extrusion switch.",
        tabs: &[(
            "3D Skin Layers",
            &[row("3D Skin Layers", "x.threeDSkinLayers", Check)],
        )],
    },
    Group {
        name: "Distant Horizons",
        sprite: "distanthorizons",
        pixels: 1025.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Horizon’s built-in distant terrain renderer, draw distance and disk cache.",
        tabs: &[(
            "Distant Horizons",
            &[
                row("Enable Rendering", "lod", Check),
                row(
                    "LOD Chunk Render Distance Radius",
                    "g.lodDistance",
                    Range(0, 1024, 8, " chunks"),
                ),
                row(
                    "Quality Preset",
                    "g.farDetail",
                    Choice(&[("full", "Full"), ("reduced", "Reduced")]),
                ),
                row(
                    "LOD Disk Cache",
                    "g.lodDiskCacheMiB",
                    Choice(&[
                        ("0", "Off"),
                        ("512", "512 MiB"),
                        ("2048", "2 GiB"),
                        ("8192", "8 GiB"),
                        ("unlimited", "Unlimited"),
                    ]),
                ),
                row("LOD Zoom Detail", "x.lodZoomDetail", Check),
            ],
        )],
    },
    Group {
        name: "Mod Menu",
        sprite: "modmenu",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Search installed Horizon mods and native video integrations.",
        tabs: &[("Mod Menu", &[row("Compact List", "m.compact", Check)])],
    },
    Group {
        name: "Fusion",
        sprite: "fusion",
        pixels: 1000.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Choose Fusion textures supported by Horizon's resource loader.",
        tabs: &[("Fusion", &[PACKS])],
    },
    Group {
        name: "AppleSkin (Horizon)",
        sprite: "appleskin_hzn",
        pixels: 16.,
        accent: 0xffff5656,
        light: 0xffffcece,
        dark: 0xffb66767,
        description: "Show your saturation and how much food will restore.",
        tabs: &[(
            "AppleSkin",
            &[
                row("AppleSkin", "m.appleskin", Check),
                row("Saturation on the hunger bar", "m.show_saturation", Check),
                row("Food values in item tooltips", "m.show_tooltip", Check),
            ],
        )],
    },
    Group {
        name: "Smooth Scrolling Refurbished",
        sprite: "smoothscrollingrefurbished",
        pixels: 128.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Turn wheel input into momentum with a soft stop at list edges.",
        tabs: &[(
            "Smooth Scrolling Refurbished",
            &[
                row("Smooth Scrolling", "m.scroll", Check),
                row("Smooth Hotbar", "m.smooth_hotbar", Check),
            ],
        )],
    },
    Group {
        name: "Smooth Swapping",
        sprite: "smoothswapping",
        pixels: 128.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Animate movements between inventory slots.",
        tabs: &[(
            "Smooth Swapping",
            &[row("Smooth Swapping", "m.swapping", Check)],
        )],
    },
    Group {
        name: "ChatAnimation",
        sprite: "chatanimation",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Animate incoming messages and the chat input field.",
        tabs: &[(
            "ChatAnimation",
            &[
                row("Message Animation", "m.message_motion", Check),
                row("Message Opacity", "m.message_fade", Check),
                row("Remove Message Indicator", "m.hide_indicator", Check),
                row("Text Field Animation", "m.input_motion", Check),
            ],
        )],
    },
    Group {
        name: "EaseGUI",
        sprite: "easegui",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Animate screen elements as menus open.",
        tabs: &[(
            "EaseGUI",
            &[
                row("Enable Animations", "m.ease", Check),
                row("Logo Animation", "m.ease_logo", Check),
                row("List Animation", "m.ease_lists", Check),
                row("Container Animation", "m.ease_containers", Check),
            ],
        )],
    },
    Group {
        name: "LambdaBetterGrass",
        sprite: "lambdabettergrass",
        pixels: 8.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Connect exposed grass sides with surrounding terrain.",
        tabs: &[(
            "LambdaBetterGrass",
            &[row(
                "Better Grass",
                "x.betterGrass",
                Choice(&[
                    ("auto", "Auto"),
                    ("off", "Off"),
                    ("fast", "Fast"),
                    ("fancy", "Fancy"),
                ]),
            )],
        )],
    },
    Group {
        name: "Chat Heads",
        sprite: "chat_heads",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Show the sender's player face alongside chat messages.",
        tabs: &[(
            "Chat Heads",
            &[
                row("Chat Heads", "m.chat_heads", Check),
                row("Draw Shadow", "m.head_shadow", Check),
            ],
        )],
    },
    Group {
        name: "Eating Animation",
        sprite: "eatinganimationid",
        pixels: 64.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Show bites on held food while eating.",
        tabs: &[(
            "Eating Animation",
            &[row("Eating Animation", "m.eating", Check)],
        )],
    },
    Group {
        name: "Remove Reloading Screen",
        sprite: "rrls",
        pixels: 96.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Keep the screen available while Horizon reloads resource packs.",
        tabs: &[(
            "Remove Reloading Screen",
            &[
                row("Hide Reload Overlay", "m.background_reload", Check),
                row("Show Progress", "m.progress", Check),
            ],
        )],
    },
    Group {
        name: "Shulker Box Tooltip",
        sprite: "shulkerboxtooltip",
        pixels: 128.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Hold Shift to preview contents, Alt for a full preview and Ctrl to lock.",
        tabs: &[(
            "Shulker Box Tooltip",
            &[
                row("Show Preview", "m.previews", Check),
                row("Colored Preview", "m.colored_boxes", Check),
            ],
        )],
    },
    Group {
        name: "Visuality",
        sprite: "visuality",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Add particles to rain, combat, mobs, blocks and armor.",
        tabs: &[(
            "Visuality",
            &[
                row("Enable Visuality", "m.visuality", Check),
                row("Slime", "m.slime", Check),
                row("Charge", "m.charge", Check),
                row("Sparkles", "m.sparkle", Check),
                row("Soul", "m.soul", Check),
                row("Water Circles", "m.circles", Check),
                row("Hit Particles", "m.hit_particles", Check),
                row("Shiny Armor", "m.shiny_armor", Check),
                row("Shiny Blocks", "m.shiny_blocks", Check),
            ],
        )],
    },
    Group {
        name: "Confirm Reset Keys",
        sprite: "confirmresetkeys",
        pixels: 400.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Makes sure you don't accidentally reset your keys!",
        tabs: &[(
            "Confirm Reset Keys",
            &[row("Confirm Reset Keys", "m.confirm_reset_keys", Check)],
        )],
    },
    Group {
        name: "More Chat History",
        sprite: "morechathistory",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Keep up to 16,384 chat messages, lines and recall entries. Restart to apply.",
        tabs: &[("More Chat History", &[
                row("More Chat History (restart)", "m.more_chat_history", Check),
        ])],
    },
    Group {
        name: "Sodium Dynamic Lights",
        sprite: "sodiumdynamiclights",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Use Horizon’s native lights for held items, dropped items and burning entities.",
        tabs: &[("Sodium Dynamic Lights", &[
                row("Dynamic Lights", "x.dynamicLights", Check),
                row("Player Light Source", "m.dynamic_self", Check),
                row("Entity Light Sources", "m.dynamic_entities", Check),
                row("Water Sensitive Check", "m.dynamic_water", Check),
                row("TNT Lighting", "m.dynamic_tnt", Choice(&[("0","Off"),("1","Simple"),("2","Fancy")])),
                row("Creeper Lighting", "m.dynamic_creeper", Choice(&[("0","Off"),("1","Simple"),("2","Fancy")])),
        ])],
    },
    Group {
        name: "Status Effect Bars",
        sprite: "status_effect_bars",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Show remaining effect time on HUD and inventory icons.",
        tabs: &[("Status Effect Bars", &[
                row("HUD Bars", "m.bar_hud", Check),
                row("Inventory Bars", "m.bar_inventory", Check),
                row("Use Effect Colors", "m.bar_color", Check),
                row("Below Icons", "m.bar_bottom", Check),
                row("Hide Fresh Beacon Effects", "m.bar_beacons", Check),
        ])],
    },
    Group {
        name: "InvMove",
        sprite: "invmove",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Move while browsing inventories and containers. Typing takes priority.",
        tabs: &[("InvMove", &[
                row("Inventory Movement", "m.inv_move", Check),
                row("Creative Inventory", "m.inv_creative", Check),
                row("Allow Jumping", "m.inv_jump", Check),
                row("Allow Sprinting", "m.inv_sprint", Check),
                row("Hide Inventory Background", "m.inv_background", Check),
        ])],
    },
    Group {
        name: "Mouse Tweaks",
        sprite: "mousetweaks",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Transfer items with the scroll wheel or by dragging over slots.",
        tabs: &[("Mouse Tweaks", &[
                row("Wheel Transfers", "m.mouse_wheel", Check),
                row("Right Drag to Place", "m.mouse_place", Check),
                row("Left Drag to Collect", "m.mouse_collect", Check),
                row("Shift Drag Quick Move", "m.mouse_shift", Check),
        ])],
    },
    Group {
        name: "Cherished Worlds",
        sprite: "cherishedworlds",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Star worlds and servers to pin them and prevent accidental deletion.",
        tabs: &[("Cherished Worlds", &[
                row("Favorite Worlds and Servers", "m.cherished", Check),
        ])],
    },
    Group {
        name: "Delete Worlds To Trash",
        sprite: "deleteworldstotrash",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Move deleted worlds to a recoverable folder next to saves.",
        tabs: &[("Delete Worlds To Trash", &[
                row("Move Deleted Worlds to Trash", "m.world_trash", Check),
        ])],
    },
    Group {
        name: "Simple Datapacks",
        sprite: "simple_datapacks",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Select data packs from the game datapacks directory or Downloads without moving them.",
        tabs: &[("Simple Datapacks", &[
                row("Shared Data Packs", "m.simple_packs", Check),
                row("Check Downloads for Packs", "m.download_packs", Check),
        ])],
    },
    Group {
        name: "FastQuit",
        sprite: "fastquit",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Return to the main menu during a local save. Wait for the save before entering another world or quitting.",
        tabs: &[("FastQuit", &[
                row("Save in Background", "m.fast_quit", Check),
        ])],
    },
    Group {
        name: "BetterF3",
        sprite: "betterf3",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Customize the debug overlay. Horizon’s debug options control which modules appear.",
        tabs: &[("BetterF3", &[
                row("BetterF3", "m.better_f3", Check),
                row("Color Palette", "m.debug_colors", Choice(&[("0", "Classic"), ("1", "Pastel"), ("2", "Sunset"), ("3", "Mint"), ("4", "Monochrome")])),
                row("Text Shadow", "m.debug_shadow", Check),
                row("Default Column Sides", "m.debug_sides", Check),
                row("Module Spacing", "m.debug_gap", Range(0, 12, 1, " px")),
                row("Screen Margin", "m.debug_margin", Range(0, 16, 1, " px")),
                row("Background Opacity", "m.debug_opacity", Range(0, 100, 5, "%")),
        ])],
    },
    Group {
        name: "Fancy Toasts",
        sprite: "fancytoasts",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Display advancement cards with configurable colors, placement, motion and sounds.",
        tabs: &[("Fancy Toasts", &[
                row("Fancy Toasts", "m.fancy_toasts", Check),
                row("Theme", "m.toast_skin", Choice(&[("0", "Vanilla"), ("1", "Modern"), ("2", "Nature"), ("3", "Neon"), ("4", "OG"), ("5", "Steamy"), ("6", "Terracraft"), ("7", "Landspaper")])),
                row("Animate Toasts", "m.toast_animation", Check),
                row("Animation", "m.toast_motion", Choice(&[("0", "Standard"), ("1", "Playful"), ("2", "Quirky"), ("3", "Old-Like")])),
                row("Animation Speed", "m.toast_speed", Range(50, 200, 10, "%")),
                row("Position", "m.toast_anchor", Choice(&[("0", "Top"), ("1", "Bottom"), ("2", "Top Left"), ("3", "Top Right")])),
                row("Transparent in Menus", "m.toast_transparent", Check),
                row("Task and Goal Sounds", "m.toast_sound", Check),
        ])],
    },
    Group {
        name: "Better Statistics Screen",
        sprite: "betterstats",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Find, sort and group your stats. Browse local snapshots without changing your world.",
        tabs: &[("Better Statistics Screen", &[
                row("Statistics browser", "m.better_stats", Check),
                row("Render mob previews", "m.stat_models", Check),
        ])],
    },
    Group {
        name: "Better Advancements",
        sprite: "betteradvancements",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Expand and zoom the advancement tree. Hover to see progress and individual requirements.",
        tabs: &[("Better Advancements", &[
                row("Better Advancements", "m.better_advancements", Check),
                row("Window size", "m.adv_size", Range(50, 100, 5, "%")),
                row("Default zoom", "m.adv_zoom", Range(50, 200, 10, "%")),
                row("Fade on hover", "m.adv_fade", Check),
                row("Show title", "m.adv_title", Check),
                row("Criteria", "m.adv_details", Choice(&[("0", "All"), ("1", "Remaining"), ("2", "Hidden")])),
                row("Tab order", "m.adv_order", Choice(&[("0", "Default"), ("1", "A - Z")])),
                row("Connections", "m.adv_lines", Choice(&[("0", "Default"), ("1", "Direct"), ("2", "Hidden")])),
                row("Colors", "m.adv_tint", Choice(&[("0", "Default"), ("1", "Emerald"), ("2", "Aqua"), ("3", "Violet")])),
        ])],
    },
    Group {
        name: "Soul Fire'd",
        sprite: "soulfired",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Soul fire burns blue and deals extra burn damage in local worlds. Ordinary fire stays unchanged.",
        tabs: &[("Soul Fire'd", &[
                row("Soul Fire'd", "m.soul_fire", Check),
                row("Blue Flames", "m.soul_visual", Check),
                row("Extra Burn Damage", "m.soul_damage", Check),
                row("Transfer Soul Fire", "m.soul_spread", Check),
                row("Soul Enchantments (reload)", "m.soul_enchantments", Check),
        ])],
    },
];
