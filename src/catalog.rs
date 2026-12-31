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
            "m.cave_culling" => {
                "Skip enclosed sections of the world using Horizon's visibility checks."
            }
            "g.forceGpuCulling" => {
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
            _ if self.key.starts_with("m.bbe_") => {
                "Maximum distance in blocks from your view. Zero leaves Horizon’s rendering unchanged."
            }
            _ => "",
        }
    }
}

pub struct Group {
    pub switch: &'static str,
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
pub const DH: usize = 9;
pub const SKIN: usize = 8;
pub const RAIL: usize = 8;
pub const DEBUG: usize = 33;
pub static GROUPS: &[Group] = &[
    Group {
        switch: "m.sodium",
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
                    row("FXAA", "g.fxaa", Check).gap(),
                    row("Temporal Anti-Aliasing", "g.taa", Check),
                    row("Dither Cutout Mipmaps", "g.ditherCutoutMips", Check),
                    row("Opaque Ice", "g.opaqueIce", Check),
                    row(
                        "Upscaling Sharpness",
                        "g.upscalingSharpness",
                        Range(0, 100, 1, "%"),
                    ),
                ],
            ),
            (
                "Performance",
                &[
                    row("Chunk Update Threads", "g.workers", Range(0, 64, 1, "")),
                    row("Use Cave Culling", "m.cave_culling", Check).gap(),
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
                        "g.forceGpuCulling",
                        Choice(&[("auto", "Auto"), ("true", "On"), ("false", "Off")]),
                    ),
                    row("Greedy Meshing", "g.greedyMeshing", Check),
                    row(
                        "Frame Pacing",
                        "g.framePacing",
                        Choice(&[("efficient", "Efficient"), ("precise", "Precise")]),
                    )
                    .gap(),
                    row("Dynamic Resolution", "g.dynamicResolution", Check),
                    row("Target Framerate", "g.targetFps", Range(30, 240, 5, " fps")),
                ],
            ),
        ],
    },
    Group {
        switch: "m.animatica",
        name: "Animatica Refabricated",
        sprite: "animatica",
        pixels: 256.,
        accent: 0xffab94e4,
        light: 0xffd2c0ff,
        dark: 0xff8d80af,
        description: "Plays compatible texture animations from active resource packs.",
        tabs: &[(
            "Animatica",
            &[
                row("Animated Textures", "g.animatedTextures", Check),
                PACKS,
                row("Custom Texture Animations", "m.animatica", Check),
                row("OptiFine Animations", "m.anim_optifine", Check),
                row("MCPatcher Animations", "m.anim_mcpatcher", Check),
                row("Animatica Animations", "m.anim_own", Check),
                row("Playback Speed", "m.anim_speed", Range(25, 400, 25, "%")),
                row(
                    "Frame Interpolation",
                    "m.anim_blend",
                    Choice(&[("0", "Pack Default"), ("1", "On"), ("2", "Off")]),
                ),
                row("Partial Texture Animations", "m.anim_regions", Check),
            ],
        )],
    },
    Group {
        switch: "m.bbe",
        name: "BBE",
        sprite: "betterblockentities",
        pixels: 128.,
        accent: 0xffc68e46,
        light: 0xffffca8b,
        dark: 0xff98764c,
        description: "Limit the draw distance of individual block entity types. Zero keeps Horizon’s normal range.",
        tabs: &[
            (
                "General",
                &[
                    row("Enable BBE", "m.bbe", Check),
                    row(
                        "Simplify Distant Decorations",
                        "g.simpleDistantDecorations",
                        Choice(&[
                            ("0", "Off"),
                            ("8", "8 blocks"),
                            ("16", "16 blocks"),
                            ("24", "24 blocks"),
                            ("32", "32 blocks"),
                            ("48", "48 blocks"),
                        ]),
                    ),
                ],
            ),
            (
                "Optimizations",
                &[
                    row("Signs", "m.bbe_sign", Range(0, 256, 4, " blocks")),
                    row("Chests", "m.bbe_chest", Range(0, 256, 4, " blocks")),
                    row("Banners", "m.bbe_banner", Range(0, 256, 4, " blocks")),
                    row(
                        "Shulker Boxes",
                        "m.bbe_shulker",
                        Range(0, 256, 4, " blocks"),
                    ),
                    row("Decorated Pots", "m.bbe_pot", Range(0, 256, 4, " blocks")),
                    row("Bells", "m.bbe_bell", Range(0, 256, 4, " blocks")),
                    row(
                        "Copper Golem Statues",
                        "m.bbe_golem",
                        Range(0, 256, 4, " blocks"),
                    ),
                ],
            ),
        ],
    },
    Group {
        switch: "m.continuity",
        name: "Continuity",
        sprite: "continuity",
        pixels: 16.,
        accent: 0xffe4d394,
        light: 0xfffff1c0,
        dark: 0xffafa580,
        description: "Choose connected textures using Horizon's built-in resource pack support.",
        tabs: &[(
            "Continuity",
            &[
                PACKS,
                row("Connected Textures", "m.continuity", Check),
                row("Full & Compact Connections", "m.ctm_join", Check),
                row("Horizontal, Vertical & Top", "m.ctm_edges", Check),
                row("Overlays", "m.ctm_overlay", Check),
                row("Random Tiles", "m.ctm_random", Check),
                row("Repeating Patterns", "m.ctm_repeat", Check),
                row("Fixed Replacements", "m.ctm_fixed", Check),
            ],
        )],
    },
    Group {
        switch: "m.iris",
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
                &[
                    SHADER,
                    row("Shadow Cache", "g.shadowCache", Check),
                    row(
                        "Pack Order",
                        "m.iris_order",
                        Choice(&[
                            ("0", "Horizon"),
                            ("1", "A to Z"),
                            ("2", "Z to A"),
                            ("3", "Active First"),
                        ]),
                    )
                    .gap(),
                    row("Pack Row Height", "m.iris_row", Range(14, 32, 1, " px")),
                    row("Show File Extensions", "m.iris_extensions", Check),
                    row("Drag and Drop Hint", "m.iris_hint", Check),
                    row("Show Preview Button", "m.iris_preview", Check),
                    row("Highlight Active Pack", "m.iris_highlight", Check),
                ],
            ),
        ],
    },
    Group {
        switch: "m.more_culling",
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
                    row("Cave Culling", "m.cave_culling", Check),
                    row("Entity Culling", "g.entityCulling", CULL),
                    row(
                        "Entity Culling Precheck",
                        "g.entityCullingPrecheck",
                        Range(0, 512, 1, ""),
                    ),
                    row("Particle Culling", "g.particleCulling", CULL),
                    row(
                        "GPU Culling",
                        "g.forceGpuCulling",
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
        switch: "m.sodium_extra",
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
                &[
                    row("Block Animations", "g.animatedTextures", Check),
                    row(
                        "Hide Performance Overlay in Menus",
                        "m.hide_menu_hud",
                        Check,
                    ),
                ],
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
                    row(
                        "Simplify Distant Mobs",
                        "g.simpleDistantMobs",
                        Choice(&[
                            ("0", "Off"),
                            ("16", "16 blocks"),
                            ("24", "24 blocks"),
                            ("32", "32 blocks"),
                            ("48", "48 blocks"),
                            ("64", "64 blocks"),
                        ]),
                    ),
                    row(
                        "Simplify Distant Decorations",
                        "g.simpleDistantDecorations",
                        Choice(&[
                            ("0", "Off"),
                            ("8", "8 blocks"),
                            ("16", "16 blocks"),
                            ("24", "24 blocks"),
                            ("32", "32 blocks"),
                            ("48", "48 blocks"),
                        ]),
                    ),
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
        switch: "m.reeses",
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
                row("Show All Mods in Sidebar", "m.show_all", Check),
                row("Tooltip Delay", "m.tip_delay", Range(0, 1500, 50, " ms")),
                row("Sidebar Width", "m.rail_width", Range(120, 224, 2, " px")),
            ],
        )],
    },
    Group {
        switch: "x.threeDSkinLayers",
        name: "3D Skin Layers",
        sprite: "skinlayers3d",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Select which outer skin layers render in 3D, their depth and the first-person sleeve.",
        tabs: &[(
            "3D Skin Layers",
            &[
                row("3D Skin Layers", "x.threeDSkinLayers", Check),
                row("First Person Sleeves", "m.skin_sleeve", Check),
                row("Layer Thickness", "m.skin_depth", Range(25, 150, 5, "%")),
                row("Hat", "m.skin_hat", Check),
                row("Jacket", "m.skin_jacket", Check),
                row("Left Sleeve", "m.skin_left", Check),
                row("Right Sleeve", "m.skin_right", Check),
                row("Left Trouser Leg", "m.skin_legs_l", Check),
                row("Right Trouser Leg", "m.skin_legs_r", Check),
            ],
        )],
    },
    Group {
        switch: "lod",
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
                row(
                    "Simplify Distant Chunks",
                    "g.simpleDistantChunks",
                    Choice(&[
                        ("0", "Off"),
                        ("8", "8 chunks"),
                        ("12", "12 chunks"),
                        ("16", "16 chunks"),
                        ("20", "20 chunks"),
                        ("24", "24 chunks"),
                        ("28", "28 chunks"),
                        ("32", "32 chunks"),
                        ("40", "40 chunks"),
                        ("48", "48 chunks"),
                        ("64", "64 chunks"),
                    ]),
                ),
                row(
                    "Simplify Distant Lighting",
                    "g.simpleDistantLighting",
                    Choice(&[
                        ("0", "Off"),
                        ("8", "8 chunks"),
                        ("12", "12 chunks"),
                        ("16", "16 chunks"),
                        ("20", "20 chunks"),
                        ("24", "24 chunks"),
                        ("28", "28 chunks"),
                        ("32", "32 chunks"),
                        ("40", "40 chunks"),
                        ("48", "48 chunks"),
                        ("64", "64 chunks"),
                    ]),
                ),
                row(
                    "Simplify Distant Mobs",
                    "g.simpleDistantMobs",
                    Choice(&[
                        ("0", "Off"),
                        ("16", "16 blocks"),
                        ("24", "24 blocks"),
                        ("32", "32 blocks"),
                        ("48", "48 blocks"),
                        ("64", "64 blocks"),
                    ]),
                ),
                row(
                    "Simplify Distant Decorations",
                    "g.simpleDistantDecorations",
                    Choice(&[
                        ("0", "Off"),
                        ("8", "8 blocks"),
                        ("16", "16 blocks"),
                        ("24", "24 blocks"),
                        ("32", "32 blocks"),
                        ("48", "48 blocks"),
                    ]),
                ),
            ],
        )],
    },
    Group {
        switch: "m.mod_menu",
        name: "Mod Menu",
        sprite: "modmenu",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Search installed Horizon mods and native video integrations.",
        tabs: &[(
            "Mod Menu",
            &[
                row("Compact List", "m.compact", Check),
                row("Mod Badges", "m.mod_badges", Check),
                row("Descriptions in List", "m.mod_desc", Check),
                row("Mod Icons", "m.mod_icons", Check),
                row(
                    "Sort Mods",
                    "m.mod_sort",
                    Choice(&[
                        ("0", "Name A–Z"),
                        ("1", "Name Z–A"),
                        ("2", "Enabled First"),
                        ("3", "Disabled First"),
                    ]),
                ),
                row("Search Descriptions", "m.mod_search_desc", Check),
            ],
        )],
    },
    Group {
        switch: "m.fusion",
        name: "Fusion",
        sprite: "fusion",
        pixels: 1000.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Choose Fusion textures supported by Horizon's resource loader.",
        tabs: &[(
            "Fusion",
            &[
                PACKS,
                row("Fusion Textures", "m.fusion", Check),
                row("Connected Textures", "m.fusion_connect", Check),
                row("Connection Overlays", "m.fusion_overlay", Check),
                row("Random Textures", "m.fusion_random", Check),
                row("Continuous Textures", "m.fusion_continuous", Check),
                row("Emissive Materials", "m.fusion_emissive", Check),
                row("Pack Tinting", "m.fusion_tint", Check),
            ],
        )],
    },
    Group {
        switch: "m.appleskin",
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
                row("Show Hunger Value", "m.food_hunger", Check),
                row("Show Saturation Value", "m.food_sat", Check),
                row("Colored Food Values", "m.food_colors", Check),
                row("Saturation Opacity", "m.food_alpha", Range(10, 100, 5, "%")),
                row("Place Above Hunger Bar", "m.food_above", Check),
                row("Vertical Offset", "m.food_lift", Range(0, 40, 1, " px")),
            ],
        )],
    },
    Group {
        switch: "m.smooth_scrolling",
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
                row("Wheel Speed", "m.wheel_speed", Range(25, 250, 5, "%")),
                row("Momentum Duration", "m.wheel_decay", Range(40, 200, 5, "%")),
                row("Bounce at List Edges", "m.wheel_bounce", Check),
                row("Hotbar Speed", "m.hotbar_speed", Range(10, 80, 1, "")),
                row(
                    "Hotbar Motion",
                    "m.hotbar_style",
                    Choice(&[("0", "Java"), ("1", "Smooth Exponential"), ("2", "Linear")]),
                ),
                row("Animate Across Ends", "m.hotbar_wrap", Check),
            ],
        )],
    },
    Group {
        switch: "m.swapping",
        name: "Smooth Swapping",
        sprite: "smoothswapping",
        pixels: 128.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Animate movements between inventory slots.",
        tabs: &[(
            "Smooth Swapping",
            &[
                row("Smooth Swapping", "m.swapping", Check),
                row(
                    "Animation Duration",
                    "m.swap_time",
                    Range(50, 1000, 25, " ms"),
                ),
                row(
                    "Motion Curve",
                    "m.swap_curve",
                    Choice(&[("0", "Linear"), ("1", "Ease Out"), ("2", "Ease In / Out")]),
                ),
                row("Split & Merged Stacks", "m.swap_partial", Check),
                row("Player Inventory", "m.swap_inventory", Check),
                row("Containers", "m.swap_container", Check),
                row("Creative Inventory", "m.swap_creative", Check),
            ],
        )],
    },
    Group {
        switch: "m.chat_animation",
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
                row(
                    "Message Duration",
                    "m.chat_time",
                    Range(50, 1000, 10, " ms"),
                ),
                row("Message Distance", "m.chat_slide", Range(0, 200, 5, "%")),
                row(
                    "Slide Direction",
                    "m.chat_axis",
                    Choice(&[("0", "Up"), ("1", "Right"), ("2", "Down"), ("3", "Left")]),
                ),
                row(
                    "Input Duration",
                    "m.chat_field_time",
                    Range(50, 1000, 10, " ms"),
                ),
                row(
                    "Input Distance",
                    "m.chat_field_travel",
                    Range(0, 24, 1, " px"),
                ),
            ],
        )],
    },
    Group {
        switch: "m.ease",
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
                row("Animation Speed", "m.ease_speed", Range(25, 250, 5, "%")),
                row("Travel Distance", "m.ease_distance", Range(0, 200, 5, "%")),
                row("Fade In", "m.ease_fade", Check),
                row("Overshoot", "m.ease_bounce", Check),
                row("Stagger Rows", "m.ease_stagger", Check),
            ],
        )],
    },
    Group {
        switch: "grass",
        name: "LambdaBetterGrass",
        sprite: "lambdabettergrass",
        pixels: 8.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Connect exposed grass sides with surrounding terrain.",
        tabs: &[(
            "LambdaBetterGrass",
            &[
                row(
                    "Better Grass",
                    "x.betterGrass",
                    Choice(&[
                        ("auto", "Auto"),
                        ("off", "Off"),
                        ("fast", "Fast"),
                        ("fancy", "Fancy"),
                    ]),
                ),
                row("Grass Blocks", "m.grass_grass", Check),
                row("Dirt Paths", "m.grass_path", Check),
                row("Mycelium", "m.grass_mycelium", Check),
                row("Podzol", "m.grass_podzol", Check),
                row("Nether Nylium", "m.grass_nylium", Check),
                row("Snow-covered Sides", "m.grass_snow", Check),
                row(
                    "Layered Grass",
                    "m.grass_layers",
                    Choice(&[("0", "Pack Default"), ("1", "On"), ("2", "Off")]),
                ),
            ],
        )],
    },
    Group {
        switch: "m.chat_heads",
        name: "Chat Heads",
        sprite: "chat_heads",
        pixels: 512.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Show player faces before names, indicators and message text.",
        tabs: &[(
            "Chat Heads",
            &[
                row("Chat Heads", "m.chat_heads", Check),
                row("Draw Shadow", "m.head_shadow", Check),
                row("Show Hat Layer", "m.head_hat", Check),
                row("Space After Head", "m.head_gap", Range(0, 4, 1, " spaces")),
                row("Join & Leave Messages", "m.head_joins", Check),
                row("Advancements", "m.head_awards", Check),
                row("Death Messages", "m.head_deaths", Check),
                row("Whispers", "m.head_whisper", Check),
            ],
        )],
    },
    Group {
        switch: "m.eating",
        name: "Eating Animation",
        sprite: "eatinganimationid",
        pixels: 64.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Show bites on held food while eating.",
        tabs: &[(
            "Eating Animation",
            &[
                row("Eating Animation", "m.eating", Check),
                row("Fruit & Vegetables", "m.eat_plants", Check),
                row("Meat & Fish", "m.eat_meat", Check),
                row("Bread, Cookies & Pie", "m.eat_snacks", Check),
                row("Soups & Stews", "m.eat_stew", Check),
                row("Bottles, Potions & Milk", "m.eat_drinks", Check),
                row("Golden Foods", "m.eat_rare", Check),
            ],
        )],
    },
    Group {
        switch: "m.background_reload",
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
                row(
                    "Progress Position",
                    "m.reload_anchor",
                    Choice(&[
                        ("0", "Bottom Right"),
                        ("1", "Bottom Left"),
                        ("2", "Top Right"),
                        ("3", "Top Left"),
                        ("4", "Bottom Center"),
                    ]),
                ),
                row("Progress Width", "m.reload_width", Range(40, 240, 5, " px")),
                row("Progress Height", "m.reload_height", Range(1, 8, 1, " px")),
                row(
                    "Progress Color",
                    "m.reload_color",
                    Choice(&[
                        ("0", "White"),
                        ("1", "Mint"),
                        ("2", "Gold"),
                        ("3", "Blue"),
                        ("4", "Purple"),
                    ]),
                ),
                row("Bar Background", "m.reload_track", Check),
            ],
        )],
    },
    Group {
        switch: "m.previews",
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
                row(
                    "Preview Mode",
                    "m.box_mode",
                    Choice(&[
                        ("0", "Shift / Alt"),
                        ("1", "Always Compact"),
                        ("2", "Always Full"),
                        ("3", "Shift for Full"),
                    ]),
                ),
                row("Other Filled Containers", "m.box_other", Check),
                row("Lock with Ctrl", "m.box_lock", Check),
                row("Show Stack Counts", "m.box_counts", Check),
                row("Abbreviate Thousands", "m.box_abbrev", Check),
                row("Item Names When Locked", "m.box_hover", Check),
                row("Compact Columns", "m.box_columns", Range(3, 9, 1, "")),
            ],
        )],
    },
    Group {
        switch: "m.visuality",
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
                row("Particle Density", "m.visual_rate", Range(10, 100, 5, "%")),
                row("Particle Size", "m.visual_size", Range(25, 200, 5, "%")),
                row("Particle Lifetime", "m.visual_life", Range(25, 150, 5, "%")),
                row("Opacity", "m.visual_alpha", Range(10, 100, 5, "%")),
                row(
                    "Entity Effect Distance",
                    "m.visual_range",
                    Range(4, 32, 2, " blocks"),
                ),
                row("Full Bright Sparkles", "m.visual_bright", Check),
                row("Sprinting Soul Trails", "m.visual_trails", Check),
                row("Soul Sand & Soil Wisps", "m.visual_soil", Check),
            ],
        )],
    },
    Group {
        switch: "m.confirm_reset_keys",
        name: "Confirm Reset Keys",
        sprite: "confirmresetkeys",
        pixels: 400.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Makes sure you don't accidentally reset your keys!",
        tabs: &[(
            "Confirm Reset Keys",
            &[
                row("Confirm Reset Keys", "m.confirm_reset_keys", Check),
                row(
                    "Confirmation Delay",
                    "m.reset_delay",
                    Range(0, 3000, 250, " ms"),
                ),
                row("Highlight Continue in Red", "m.reset_warning", Check),
                row("Keyboard Confirmation", "m.reset_keyboard", Check),
                row("Swap Button Positions", "m.reset_flip", Check),
            ],
        )],
    },
    Group {
        switch: "m.more_chat_history",
        name: "More Chat History",
        sprite: "morechathistory",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Keep up to 16,384 chat messages, lines and recall entries. Restart to apply.",
        tabs: &[(
            "More Chat History",
            &[
                row("More Chat History", "m.more_chat_history", Check),
                row("Message Limit", "m.history_size", Range(100, 16384, 1, "")),
                row(
                    "Focused Height",
                    "v.chatHeightFocused",
                    Range(0, 100, 1, "%"),
                ),
                row(
                    "Unfocused Height",
                    "v.chatHeightUnfocused",
                    Range(0, 100, 1, "%"),
                ),
                row("Line Spacing", "v.chatLineSpacing", Range(0, 100, 1, "%")),
                row("Chat Width", "v.chatWidth", Range(0, 100, 1, "%")),
                row("Chat Scale", "v.chatScale", Range(0, 100, 1, "%")),
                row("Chat Opacity", "v.chatOpacity", Range(0, 100, 1, "%")),
            ],
        )],
    },
    Group {
        switch: "x.dynamicLights",
        name: "Sodium Dynamic Lights",
        sprite: "sodiumdynamiclights",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Use Horizon’s native lights for held items, dropped items and burning entities.",
        tabs: &[(
            "Sodium Dynamic Lights",
            &[
                row("Dynamic Lights", "x.dynamicLights", Check),
                row("Player Light Source", "m.dynamic_self", Check),
                row("Entity Light Sources", "m.dynamic_entities", Check),
                row("Water Sensitive Check", "m.dynamic_water", Check),
                row(
                    "TNT Lighting",
                    "m.dynamic_tnt",
                    Choice(&[("0", "Off"), ("1", "Simple"), ("2", "Fancy")]),
                ),
                row(
                    "Creeper Lighting",
                    "m.dynamic_creeper",
                    Choice(&[("0", "Off"), ("1", "Simple"), ("2", "Fancy")]),
                ),
                row("Light Strength", "m.dynamic_level", Range(10, 100, 5, "%")),
                row(
                    "Maximum Light Level",
                    "m.dynamic_limit",
                    Range(1, 15, 1, ""),
                ),
                row(
                    "Source Distance",
                    "m.dynamic_distance",
                    Range(4, 128, 4, " blocks"),
                ),
                row("Held & Dropped Items", "m.dynamic_item", Check),
                row("Burning & Luminous Entities", "m.dynamic_fire", Check),
            ],
        )],
    },
    Group {
        switch: "m.effect_bars",
        name: "Status Effect Bars",
        sprite: "status_effect_bars",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Show remaining effect time on HUD and inventory icons.",
        tabs: &[(
            "Status Effect Bars",
            &[
                row("HUD Bars", "m.bar_hud", Check),
                row("Inventory Bars", "m.bar_inventory", Check),
                row("Use Effect Colors", "m.bar_color", Check),
                row("Below Icons", "m.bar_bottom", Check),
                row("Hide Fresh Beacon Effects", "m.bar_beacons", Check),
                row("Bar Thickness", "m.bar_height", Range(1, 4, 1, " px")),
                row("Bar Opacity", "m.bar_opacity", Range(10, 100, 5, "%")),
                row("Show Empty Track", "m.bar_back", Check),
                row("Bar Width", "m.bar_width", Range(50, 100, 5, "%")),
                row("Drain Left to Right", "m.bar_reverse", Check),
                row("Low Time Warning", "m.bar_warn", Range(0, 30, 1, " sec")),
            ],
        )],
    },
    Group {
        switch: "m.inv_move",
        name: "InvMove",
        sprite: "invmove",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Move while browsing inventories and containers. Typing takes priority.",
        tabs: &[(
            "InvMove",
            &[
                row("Inventory Movement", "m.inv_move", Check),
                row("Creative Inventory", "m.inv_creative", Check),
                row("Allow Jumping", "m.inv_jump", Check),
                row("Allow Sprinting", "m.inv_sprint", Check),
                row("Hide Inventory Background", "m.inv_background", Check),
                row("Forward & Back", "m.inv_forward", Check),
                row("Strafe Left & Right", "m.inv_strafe", Check),
                row("Survival Inventory & Containers", "m.inv_normal", Check),
                row(
                    "Sneak Key",
                    "m.inv_sneak",
                    Choice(&[("0", "Flying or Crouched"), ("1", "Always"), ("2", "Never")]),
                ),
            ],
        )],
    },
    Group {
        switch: "m.mouse_tweaks",
        name: "Mouse Tweaks",
        sprite: "mousetweaks",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Transfer items with the scroll wheel or by dragging over slots.",
        tabs: &[(
            "Mouse Tweaks",
            &[
                row("Wheel Transfers", "m.mouse_wheel", Check),
                row("Right Drag to Place", "m.mouse_place", Check),
                row("Left Drag to Collect", "m.mouse_collect", Check),
                row("Shift Drag Quick Move", "m.mouse_shift", Check),
                row("Invert Scroll Direction", "m.wheel_invert", Check),
                row("Items per Wheel Step", "m.wheel_count", Range(1, 16, 1, "")),
                row("Require Shift for Wheel", "m.wheel_shift", Check),
                row("Scroll Crafting Results", "m.wheel_output", Check),
                row("Pull Matching Items", "m.wheel_pull", Check),
                row("Move Items Out", "m.wheel_push", Check),
            ],
        )],
    },
    Group {
        switch: "m.cherished",
        name: "Cherished Worlds",
        sprite: "cherishedworlds",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Star worlds and servers to pin them and prevent accidental deletion.",
        tabs: &[(
            "Cherished Worlds",
            &[
                row("Favorite Worlds and Servers", "m.cherished", Check),
                row("Favorite Worlds", "m.star_worlds", Check),
                row("Favorite Servers", "m.star_servers", Check),
                row("Sort Favorites First", "m.star_top", Check),
                row("Show Empty Stars Only on Hover", "m.star_hover", Check),
                row("Star Tooltips", "m.star_tips", Check),
                row(
                    "Star Color",
                    "m.star_color",
                    Choice(&[
                        ("0", "Gold"),
                        ("1", "Mint"),
                        ("2", "Coral"),
                        ("3", "Sky"),
                        ("4", "White"),
                    ]),
                ),
            ],
        )],
    },
    Group {
        switch: "m.world_trash",
        name: "Delete Worlds To Trash",
        sprite: "deleteworldstotrash",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Move deleted worlds to a recoverable folder next to saves.",
        tabs: &[(
            "Delete Worlds To Trash",
            &[
                row("Move Deleted Worlds to Trash", "m.world_trash", Check),
                row("Show Trash Folder Button", "m.trash_button", Check),
                row("Place Trash Button on Left", "m.trash_left", Check),
                row("Confirm Successful Moves", "m.trash_report", Check),
                row("Swap Move and Cancel", "m.trash_flip", Check),
            ],
        )],
    },
    Group {
        switch: "m.simple_packs",
        name: "Simple Datapacks",
        sprite: "simple_datapacks",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Select data packs from the game datapacks directory or Downloads without moving them.",
        tabs: &[(
            "Simple Datapacks",
            &[
                row("Shared Data Packs", "m.simple_packs", Check),
                row("Check Downloads for Packs", "m.download_packs", Check),
                row("Check Shared Data Packs Folder", "m.pack_shared", Check),
                row("Load Pack Icons", "m.pack_icons", Check),
                row("Label Pack Sources", "m.pack_labels", Check),
                row(
                    "Show in Picker",
                    "m.pack_files",
                    Choice(&[
                        ("0", "ZIPs & Folders"),
                        ("1", "ZIPs Only"),
                        ("2", "Folders Only"),
                    ]),
                ),
                row(
                    "New Pack Priority",
                    "m.pack_order",
                    Choice(&[("0", "Top"), ("1", "Bottom")]),
                ),
            ],
        )],
    },
    Group {
        switch: "m.fast_quit",
        name: "FastQuit",
        sprite: "fastquit",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Return to the main menu during a local save. Wait for the save before entering another world or quitting.",
        tabs: &[(
            "FastQuit",
            &[
                row("Save in Background", "m.fast_quit", Check),
                row("Show Saving Status", "m.save_notice", Check),
                row(
                    "Status Position",
                    "m.save_pos",
                    Choice(&[
                        ("0", "Top Right"),
                        ("1", "Top Left"),
                        ("2", "Bottom Right"),
                        ("3", "Bottom Left"),
                        ("4", "Top Center"),
                    ]),
                ),
                row("Status Background", "m.save_back", Check),
                row("Animate Ellipsis", "m.save_dots", Check),
                row("Show Elapsed Time", "m.save_timer", Check),
            ],
        )],
    },
    Group {
        switch: "m.better_f3",
        name: "BetterF3",
        sprite: "betterf3",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Customize the F3 overlay. Press F3 + M to edit both columns, modules, lines and colors.",
        tabs: &[(
            "BetterF3",
            &[
                row("BetterF3", "m.better_f3", Check),
                row("Auto Start", "m.debug_auto", Check),
                row("Space Modules", "m.debug_spaces", Check),
                row("Performance Optimizations", "m.debug_cache", Check),
                row("Shadow Text", "m.debug_shadow", Check),
                row("Enable Animations", "m.debug_animate", Check),
                row("Animation Speed", "m.debug_speed", Range(100, 300, 5, "%")),
                row("Font Scale", "m.debug_scale", Range(10, 200, 5, "%")),
                row("Hide the Debug Crosshair", "m.debug_crosshair", Check),
                row("Hide Sidebar", "m.debug_sidebar", Check),
                row("Hide Bossbar", "m.debug_bossbar", Check),
                row("Always Enable the Profiler", "m.debug_profiler", Check),
                row("Always Enable the TPS Graph", "m.debug_tps", Check),
                row("Always Enable the Ping Graph", "m.debug_ping", Check),
                row("Background Alpha", "m.debug_alpha", Range(0, 255, 1, "")),
                row("Background Red", "m.debug_bg_r", Range(0, 255, 1, "")),
                row("Background Green", "m.debug_bg_g", Range(0, 255, 1, "")),
                row("Background Blue", "m.debug_bg_b", Range(0, 255, 1, "")),
                row(
                    "Color Palette",
                    "m.debug_colors",
                    Choice(&[
                        ("0", "Module Colors"),
                        ("1", "Pastel"),
                        ("2", "Sunset"),
                        ("3", "Mint"),
                        ("4", "Monochrome"),
                    ]),
                ),
                row("Default Column Sides", "m.debug_sides", Check),
                row(
                    "Extra Module Spacing",
                    "m.debug_gap",
                    Range(0, 12, 1, " px"),
                ),
                row("Screen Margin", "m.debug_margin", Range(0, 16, 1, " px")),
                row("Memory Usage Colors", "m.debug_memory", Check),
                row(
                    "Time Format",
                    "m.debug_clock",
                    Choice(&[("0", "24-hour"), ("1", "12-hour"), ("2", "24-hour (short)")]),
                ),
            ],
        )],
    },
    Group {
        switch: "m.fancy_toasts",
        name: "Fancy Toasts",
        sprite: "fancytoasts",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Display advancement cards with configurable colors, placement, motion and sounds.",
        tabs: &[(
            "Fancy Toasts",
            &[
                row("Fancy Toasts", "m.fancy_toasts", Check),
                row(
                    "Theme",
                    "m.toast_skin",
                    Choice(&[
                        ("0", "Vanilla"),
                        ("1", "Modern"),
                        ("2", "Nature"),
                        ("3", "Neon"),
                        ("4", "OG"),
                        ("5", "Steamy"),
                        ("6", "Terracraft"),
                        ("7", "Landspaper"),
                    ]),
                ),
                row("Animate Toasts", "m.toast_animation", Check),
                row(
                    "Animation",
                    "m.toast_motion",
                    Choice(&[
                        ("0", "Standard"),
                        ("1", "Playful"),
                        ("2", "Quirky"),
                        ("3", "Old-Like"),
                    ]),
                ),
                row("Animation Speed", "m.toast_speed", Range(50, 200, 10, "%")),
                row(
                    "Position",
                    "m.toast_anchor",
                    Choice(&[
                        ("0", "Top"),
                        ("1", "Bottom"),
                        ("2", "Top Left"),
                        ("3", "Top Right"),
                    ]),
                ),
                row("Transparent in Menus", "m.toast_transparent", Check),
                row("Task and Goal Sounds", "m.toast_sound", Check),
                row("Toast Width", "m.toast_width", Range(130, 230, 2, " px")),
                row("Toast Height", "m.toast_height", Range(32, 84, 2, " px")),
                row("Spacing", "m.toast_padding", Range(0, 12, 1, " px")),
                row("Show Description", "m.toast_desc", Check),
                row("Sound Volume", "m.toast_volume", Range(0, 100, 5, "%")),
                row("Sound Pitch", "m.toast_pitch", Range(50, 150, 5, "%")),
            ],
        )],
    },
    Group {
        switch: "m.better_stats",
        name: "Better Statistics Screen",
        sprite: "betterstats",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Find, sort and group your stats. Browse local snapshots without changing your world.",
        tabs: &[(
            "Better Statistics Screen",
            &[
                row("Statistics browser", "m.better_stats", Check),
                row("Render mob previews", "m.stat_models", Check),
                row(
                    "Default Tab",
                    "m.stats_start",
                    Choice(&[("0", "General"), ("1", "Items"), ("2", "Mobs")]),
                ),
                row(
                    "Default Sort",
                    "m.stats_sort",
                    Choice(&[("0", "A - Z"), ("1", "Highest"), ("2", "Lowest")]),
                ),
                row("Hide Zero Values by Default", "m.stats_active", Check),
                row("Group by Default", "m.stats_group", Check),
                row("Show Tooltips", "m.stats_tips", Check),
                row("Rows per Wheel Step", "m.stats_scroll", Range(1, 8, 1, "")),
                row(
                    "Live Refresh Interval",
                    "m.stats_refresh",
                    Range(1, 10, 1, " sec"),
                ),
            ],
        )],
    },
    Group {
        switch: "m.better_advancements",
        name: "Better Advancements",
        sprite: "betteradvancements",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Expand and zoom the advancement tree. Hover to see progress and individual requirements.",
        tabs: &[(
            "Better Advancements",
            &[
                row("Better Advancements", "m.better_advancements", Check),
                row("Window size", "m.adv_size", Range(50, 100, 5, "%")),
                row("Default zoom", "m.adv_zoom", Range(50, 200, 10, "%")),
                row("Fade on hover", "m.adv_fade", Check),
                row("Show title", "m.adv_title", Check),
                row(
                    "Criteria",
                    "m.adv_details",
                    Choice(&[("0", "All"), ("1", "Remaining"), ("2", "Hidden")]),
                ),
                row(
                    "Tab order",
                    "m.adv_order",
                    Choice(&[("0", "Default"), ("1", "A - Z")]),
                ),
                row(
                    "Connections",
                    "m.adv_lines",
                    Choice(&[("0", "Default"), ("1", "Direct"), ("2", "Hidden")]),
                ),
                row(
                    "Colors",
                    "m.adv_tint",
                    Choice(&[
                        ("0", "Default"),
                        ("1", "Emerald"),
                        ("2", "Aqua"),
                        ("3", "Violet"),
                    ]),
                ),
                row("Zoom Step", "m.adv_step", Range(5, 50, 5, "%")),
                row("Reverse Scroll Zoom", "m.adv_invert", Check),
                row("Advancement Tooltips", "m.adv_tips", Check),
                row("Show Descriptions", "m.adv_descriptions", Check),
                row("Show Requirement Counts", "m.adv_counts", Check),
                row("Tooltip Delay", "m.adv_delay", Range(0, 1500, 50, " ms")),
            ],
        )],
    },
    Group {
        switch: "m.soul_fire",
        name: "Soul Fire'd",
        sprite: "soulfired",
        pixels: 16.,
        accent: 0xff94e4d3,
        light: 0xffcafded,
        dark: 0xff7a9e9d,
        description: "Soul fire burns blue and deals extra burn damage in local worlds. Ordinary fire stays unchanged.",
        tabs: &[(
            "Soul Fire'd",
            &[
                row("Soul Fire'd", "m.soul_fire", Check),
                row("Blue Flames", "m.soul_visual", Check),
                row("Extra Burn Damage", "m.soul_damage", Check),
                row("Transfer Soul Fire", "m.soul_spread", Check),
                row("Soul Enchantments (reload)", "m.soul_enchantments", Check),
                row("First-Person Blue Flames", "m.soul_first", Check).gap(),
                row("Player Flames", "m.soul_players", Check),
                row("Mob Flames", "m.soul_mobs", Check),
                row("Dropped Item Flames", "m.soul_items", Check),
                row("Projectile Flames", "m.soul_arrows", Check),
                row(
                    "Burn Damage Multiplier",
                    "m.soul_scale",
                    Range(100, 400, 25, "%"),
                )
                .gap(),
                row("Transfer via Arrows", "m.soul_arrow_transfer", Check),
                row("Transfer via Melee", "m.soul_mob_transfer", Check),
            ],
        )],
    },
];
