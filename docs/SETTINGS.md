# Customizing Sodium Options

Open **Mods** on the title screen or pause menu. Use the switch in a row or its detail panel. Select the sliders icon for settings. The filter cycles through installed files, built-in integrations and enabled or disabled entries. A switch saves immediately. Other changes use **Apply**. **Undo** discards pending edits. **Defaults** stages the mod defaults for the current page and keeps native graphics preferences.

## Switches and recovery

- Each of the 44 built-in integrations has its own switch. Mod Menu still lists separate Horizon mods. Manage those files and the native package itself in Horizon Launcher.
- To recover after switching off Mod Menu, open the stock **Mods** screen from the title screen and use **Integrations** at the bottom. Find Mod Menu and turn it on.
- Turning off Sodium, Iris or BetterF3 restores the corresponding Horizon screen. Disabling a menu keeps the native graphics choices you made there.
- The 3D Skin Layers, Distant Horizons, LambdaBetterGrass and Sodium Dynamic Lights switches control Horizon settings directly. The LOD and grass switches remember the previous distance and mode.
- Pack-dependent integration changes reload resources when applied. **F3 + T** also reloads manually. Reopen the world for shared data pack and soul enchantment registration changes. A pack with its own base textures keeps those textures when effects are off.
- Keep Delete Worlds To Trash enabled if you want recoverable deletion. Turning it off restores permanent deletion after the normal confirmation. Turning off Confirm Reset Keys removes its additional prompt.
- The Distant Horizons screen also exposes CPU Load and Enable Cloud Rendering using Horizon controls. Distant Generator Plan and Show Generation Progress are read-only because Horizon owns terrain generation.

## Maps, riding, animations and packs

- **Better Mount HUD** keeps hunger below mount health and can show experience until a jump charges. AppleSkin hides its extra overlays on horseback and restores them after dismounting.
- **Minimap and World Map** have separate switches. Press **Y** for minimap settings, hold **Z** to enlarge, **M** for the world map, **B** for a waypoint and **U** for the list. Rebind keys in Controls.
- **Fancy World Animations** has separate door, trapdoor and gate switches. Each speed ranges from 50% to 400%. Choose easing and a visible range of 8 to 128 blocks.
- **Entity Model Features** controls custom geometry and model rules. **Entity Texture Features** controls random textures, blinking, emissive textures, legacy folders and blink timing. Each can be disabled independently. See [known limitations](../MISSING_API.md#entity-rendering-and-resource-packs).

## BetterF3

Press **F3** to display diagnostics. **F3 + M** opens the editor. General Settings controls shadows, animations, spacing, background, charts and visibility. Choose a column to add a module, edit its lines or colors, or change its position. You can use Shift with the up and down arrows. Select Done in the column list to commit. A module can appear more than once, with different settings each time. The Empty module reserves between 1 and 20 lines. System has per-copy clock and memory color choices.

**F3 + F** increments render distance. Hold Ctrl to change simulation distance or Shift to decrease it. Horizon handles F3 + 1, 2 and 3 for graphs. Restricted debug mode hides sensitive information.

Horizon supplies native process memory, renderer and hardware data. It has no JVM or Java chunk builder buffer pool. Available Buffers shows N/A. Server light and slime checks require a local world. Clock formats use presets. The editor follows BetterF3 20.0.0 with Horizon controls.

## Audio

Open **Mods**, search for **Sound Physics Remastered** or **Presence Footsteps**, and select the gear. Both integrations default to on. The two top-level switches operate independently. Changes use the same Apply and Done workflow as the other integrations.

| Integration | Settings that affect playback |
| --- | --- |
| Sound Physics Remastered · General | On/off, reverb gain, brightness, distance and minimum reflected distance, block absorption, occlusion variation, default reflectivity and occlusion, air absorption, underwater filtering and ambient sound evaluation, proximity voice effects and Hear yourself |
| Sound Physics Remastered · Performance | Environment rays and bounces, partial-block occlusion, occlusion ray and absorption limits, strict occlusion and maximum processing distance |
| Sound Physics Remastered · Debug | Render sound bounces and render occlusion, both off by default |
| Presence Footsteps · Volume | On/off, global volume, local and other player gains, hostile and passive gains, running adjustment, wet ground and foliage |
| Presence Footsteps · Footsteps | Footwear, multiplayer player sounds, entity selection and horse gallop suppression |

### Voice routing

Enable **Simple Voice Chat integration** and use matching output selections in the game and voice chat. Incoming proximity speech uses the existing stereo voice output with a separate mono reflection signal sent to Horizon. A device mismatch suppresses the reflection signal. Group playback and the microphone test stay out of the room effects. The separate **Hear yourself** switch defaults to off. Use headphones. It adds only reflections of audio you transmit in an active session. It cannot be used as an offline microphone test.

### Example footstep resource pack

Start with a resource pack compatible with your game. Under `assets/presencefootsteps/`, add these four files.

| Relative path | Contents |
| --- | --- |
| `config/blockmap.json` | `{"minecraft:stone":"teststep"}` |
| `config/acoustics/teststep.json` | `{"type":"events","walk":{"type":"basic","name":"fixture.step_test","volume":65,"pitch":105}}` |
| `sounds.json` | `{"fixture.step_test":{"sounds":["presencefootsteps:fixture/step_test"]}}` |
| `sounds/fixture/step_test.ogg` | A short mono Ogg Vorbis footstep you are licensed to use |

Apply the pack in **Resource Packs** and walk on stone. Remove it and reload to return to the bundled profiles. The adapter also accepts supported mappings in `config/primitivemap.json` and named profiles in the `contents` object of `config/acoustics.json`. The winning file per path overrides bundled entries. Some Java tags, acoustic types and pack stacking rules are unsupported. See [audio limitations](../MISSING_API.md#audio-in-210).

## Settings by integration

These tables reflect the packaged catalog. A dash in the default column means Horizon maintains the value. Some settings depend on the selected renderer, pack or parent switch.

### Sodium

Display, quality and performance options for Horizon.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Render Distance | 2–128 chunks | — |
| Simulation Distance | 5–32 chunks | — |
| Brightness | 0–100% | — |
| GUI Scale | 0–8x | — |
| Fullscreen Mode | On or off | — |
| VSync | On or off | — |
| Max Framerate | 10–260 fps in steps of 10 | — |
| Attack Indicator | Off, Crosshair, Hotbar | — |
| Autosave Indicator | On or off | — |
| Horizon Graphics... | Open screen | — |
| Fog | On or off | — |
| Clouds | Off, Fast, Fancy | — |
| Cloud Distance | 2–128 chunks | — |
| Weather | On or off | — |
| Leaves | Fast, Fancy | — |
| Particles | All, Decreased, Minimal | — |
| Smooth Lighting | On or off | — |
| Biome Blend | 0–7 | — |
| Entity Distance | 50–500% in steps of 25 | — |
| Entity Shadows | On or off | — |
| Vignette | On or off | — |
| Improved Transparency | On or off | — |
| Mipmap Levels | 0–4 | — |
| Resolution Scale | 50–200% | — |
| FXAA | On or off | — |
| Temporal Anti-Aliasing | On or off | — |
| Dither Cutout Mipmaps | On or off | — |
| Opaque Ice | On or off | — |
| Upscaling Sharpness | 0–100% | — |
| Chunk Update Threads | 0–64 | — |
| Use Cave Culling | On or off | On |
| Use Entity Culling | Off, Synchronous, Asynchronous | — |
| Particle Culling | Off, Synchronous, Asynchronous | — |
| Chunk Upload Budget | 0–65536 KiB in steps of 256 | — |
| Chunk Updates per Frame | 0–512 | — |
| GPU Culling | Auto, On, Off | — |
| Greedy Meshing | On or off | — |
| Frame Pacing | Efficient, Precise | — |
| Dynamic Resolution | On or off | — |
| Target Framerate | 30–240 fps in steps of 5 | — |

### Animatica Refabricated

Plays compatible texture animations from active resource packs.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Animated Textures | On or off | — |
| Custom Texture Animations | On or off | On |
| OptiFine Animations | On or off | On |
| MCPatcher Animations | On or off | On |
| Animatica Animations | On or off | On |
| Playback Speed | 25–400% in steps of 25 | 100% |
| Frame Interpolation | Pack Default, On, Off | Pack Default |
| Partial Texture Animations | On or off | On |

### BBE

Limit the draw distance of individual block entity types. Zero keeps Horizon’s normal range.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Enable BBE | On or off | On |
| Simplify Distant Decorations | Off, 8 blocks, 16 blocks, 24 blocks, 32 blocks, 48 blocks | — |
| Signs | 0–256 blocks in steps of 4 | 0 blocks |
| Chests | 0–256 blocks in steps of 4 | 0 blocks |
| Banners | 0–256 blocks in steps of 4 | 0 blocks |
| Shulker Boxes | 0–256 blocks in steps of 4 | 0 blocks |
| Decorated Pots | 0–256 blocks in steps of 4 | 0 blocks |
| Bells | 0–256 blocks in steps of 4 | 0 blocks |
| Copper Golem Statues | 0–256 blocks in steps of 4 | 0 blocks |

### Continuity

Choose connected textures using Horizon's built-in resource pack support.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Connected Textures | On or off | On |
| Full & Compact Connections | On or off | On |
| Horizontal, Vertical & Top | On or off | On |
| Overlays | On or off | On |
| Random Tiles | On or off | On |
| Repeating Patterns | On or off | On |
| Fixed Replacements | On or off | On |

### Iris

Select shader packs and configure their settings.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Shadow Cache | On or off | — |
| Pack Order | Horizon, A to Z, Z to A, Active First | Horizon |
| Pack Row Height | 14–32 px | 20 px |
| Show File Extensions | On or off | On |
| Drag and Drop Hint | On or off | On |
| Show Preview Button | On or off | On |
| Highlight Active Pack | On or off | On |

### More Culling

Use the visibility and leaf culling modes already available in Horizon.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Cave Culling | On or off | On |
| Entity Culling | Off, Synchronous, Asynchronous | — |
| Entity Culling Precheck | 0–512 | — |
| Particle Culling | Off, Synchronous, Asynchronous | — |
| GPU Culling | Auto, On, Off | — |
| Leaves Culling Mode | Default, Hidden Faces, Solid, Solid Aggressive, Hollow | — |

### Sodium Extra

Animation, particle, weather and performance display controls.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Block Animations | On or off | — |
| Hide Performance Overlay in Menus | On or off | On |
| Particles | All, Decreased, Minimal | — |
| Hide Block Particles | On or off | — |
| Sky | On or off | — |
| Weather | On or off | — |
| Hide Lightning Flashes | On or off | — |
| Fog | On or off | — |
| Entity Shadows | On or off | — |
| View Bobbing | On or off | — |
| Vignette | On or off | — |
| Simplify Distant Mobs | Off, 16 blocks, 24 blocks, 32 blocks, 48 blocks, 64 blocks | — |
| Simplify Distant Decorations | Off, 8 blocks, 16 blocks, 24 blocks, 32 blocks, 48 blocks | — |
| FPS Display | Off, FPS, Graph | — |
| 3D Skin Layers | On or off | — |

### Reese's Sodium Options

Search, navigate and edit video settings from this sidebar.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Tab Header Icons | On or off | On |
| Use Mod Colors | On or off | On |
| Collapsible Headers | On or off | On |
| Reduced Motion | On or off | Off |
| Show Donation Button | On or off | On |
| Shift + Scroll | On or off | On |
| Tooltips | On or off | On |
| Show All Mods in Sidebar | On or off | Off |
| Tooltip Delay | 0–1500 ms in steps of 50 | 500 ms |
| Sidebar Width | 120–224 px in steps of 2 | 170 px |

### 3D Skin Layers

Select which outer skin layers render in 3D, their depth and the first-person sleeve.

| Setting | Choices or range | Default |
| --- | --- | --- |
| 3D Skin Layers | On or off | — |
| First Person Sleeves | On or off | On |
| Layer Thickness | 25–150% in steps of 5 | 100% |
| Hat | On or off | On |
| Jacket | On or off | On |
| Left Sleeve | On or off | On |
| Right Sleeve | On or off | On |
| Left Trouser Leg | On or off | On |
| Right Trouser Leg | On or off | On |

### Distant Horizons

Horizon’s built-in distant terrain renderer, draw distance and disk cache.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Enable Rendering | On or off | — |
| LOD Chunk Render Distance Radius | Enter 0–4,194,304 chunks on the LOD screen. Zero disables distant terrain. | — |
| Quality Preset | Full, Reduced | — |
| LOD Disk Cache | Off, 512 MiB, 2 GiB, 8 GiB, Unlimited | — |
| LOD Zoom Detail | On or off | — |
| Simplify Distant Chunks | Off, 8 chunks, 12 chunks, 16 chunks, 20 chunks, 24 chunks, 28 chunks, 32 chunks, 40 chunks, 48 chunks, 64 chunks | — |
| Simplify Distant Lighting | Off, 8 chunks, 12 chunks, 16 chunks, 20 chunks, 24 chunks, 28 chunks, 32 chunks, 40 chunks, 48 chunks, 64 chunks | — |
| Simplify Distant Mobs | Off, 16 blocks, 24 blocks, 32 blocks, 48 blocks, 64 blocks | — |
| Simplify Distant Decorations | Off, 8 blocks, 16 blocks, 24 blocks, 32 blocks, 48 blocks | — |

### Mod Menu

Search installed Horizon mods and native video integrations.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Compact List | On or off | Off |
| Mod Badges | On or off | On |
| Descriptions in List | On or off | On |
| Mod Icons | On or off | On |
| Sort Mods | Name A–Z, Name Z–A, Enabled First, Disabled First | Name A–Z |
| Search Descriptions | On or off | Off |

### Fusion

Choose Fusion textures supported by Horizon's resource loader.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Fusion Textures | On or off | On |
| Connected Textures | On or off | On |
| Connection Overlays | On or off | On |
| Random Textures | On or off | On |
| Continuous Textures | On or off | On |
| Scrolling Textures | On or off | On |
| Emissive Materials | On or off | On |
| Pack Tinting | On or off | On |

### AppleSkin (Horizon)

Show your saturation and how much food will restore.

| Setting | Choices or range | Default |
| --- | --- | --- |
| AppleSkin | On or off | On |
| Saturation on the hunger bar | On or off | On |
| Food values in item tooltips | On or off | On |
| Show Hunger Value | On or off | On |
| Show Saturation Value | On or off | On |
| Colored Food Values | On or off | On |
| Saturation Opacity | 10–100% in steps of 5 | 100% |
| Place Above Hunger Bar | On or off | Off |
| Vertical Offset | 0–40 px | 0 px |

### Smooth Scrolling Refurbished

Turn wheel input into momentum with a soft stop at list edges.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Smooth Scrolling | On or off | On |
| Smooth Hotbar | On or off | On |
| Wheel Speed | 25–250% in steps of 5 | 100% |
| Momentum Duration | 40–200% in steps of 5 | 100% |
| Bounce at List Edges | On or off | On |
| Hotbar Speed | 10–80 | 35 |
| Hotbar Motion | Java, Smooth Exponential, Linear | Java |
| Animate Across Ends | On or off | On |

### Smooth Swapping

Animate movements between inventory slots.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Smooth Swapping | On or off | On |
| Animation Duration | 25–1000 ms in steps of 25 | 250 ms |
| Motion Curve | Linear, Ease Out, Ease In / Out | Linear |
| Split & Merged Stacks | On or off | On |
| Player Inventory | On or off | On |
| Containers | On or off | On |
| Creative Inventory | On or off | On |

### ChatAnimation

Animate incoming messages and the chat input field.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Message Animation | On or off | On |
| Message Opacity | On or off | On |
| Remove Message Indicator | On or off | On |
| Text Field Animation | On or off | On |
| Message Duration | 50–1000 ms in steps of 10 | 150 ms |
| Message Distance | 0–200% in steps of 5 | 80% |
| Slide Direction | Up, Right, Down, Left | Up |
| Input Duration | 50–1000 ms in steps of 10 | 170 ms |
| Input Distance | 0–24 px | 8 px |

### EaseGUI

Animate screen elements as menus open.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Enable Animations | On or off | On |
| Logo Animation | On or off | On |
| List Animation | On or off | On |
| Container Animation | On or off | On |
| Animation Speed | 25–250% in steps of 5 | 100% |
| Travel Distance | 0–200% in steps of 5 | 100% |
| Fade In | On or off | On |
| Overshoot | On or off | On |
| Stagger Rows | On or off | On |

### LambdaBetterGrass

Connect exposed grass sides with surrounding terrain.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Better Grass | Auto, Off, Fast, Fancy | — |
| Grass Blocks | On or off | On |
| Dirt Paths | On or off | On |
| Mycelium | On or off | On |
| Podzol | On or off | On |
| Nether Nylium | On or off | On |
| Snow-covered Sides | On or off | On |
| Layered Grass | Pack Default, On, Off | Pack Default |

### Chat Heads

Show player faces before names, indicators and message text.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Chat Heads | On or off | On |
| Draw Shadow | On or off | On |
| Show Hat Layer | On or off | On |
| Space After Head | 0–4 spaces | 1 spaces |
| Join & Leave Messages | On or off | On |
| Advancements | On or off | On |
| Death Messages | On or off | On |
| Whispers | On or off | On |

### Eating Animation

Show bites on held food while eating.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Eating Animation | On or off | On |
| Fruit & Vegetables | On or off | On |
| Meat & Fish | On or off | On |
| Bread, Cookies & Pie | On or off | On |
| Soups & Stews | On or off | On |
| Bottles, Potions & Milk | On or off | On |
| Golden Foods | On or off | On |

### Remove Reloading Screen

Keep the screen available while Horizon reloads resource packs.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Hide Reload Overlay | On or off | On |
| Show Progress | On or off | On |
| Progress Position | Bottom Right, Bottom Left, Top Right, Top Left, Bottom Center | Bottom Right |
| Progress Width | 40–240 px in steps of 5 | 100 px |
| Progress Height | 1–8 px | 2 px |
| Progress Color | White, Mint, Gold, Blue, Purple | White |
| Bar Background | On or off | On |

### Shulker Box Tooltip

Hold Shift to preview contents, Alt for a full preview and Ctrl to lock.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Show Preview | On or off | On |
| Colored Preview | On or off | On |
| Preview Mode | Shift / Alt, Always Compact, Always Full, Shift for Full | Shift / Alt |
| Other Filled Containers | On or off | On |
| Lock with Ctrl | On or off | On |
| Show Stack Counts | On or off | On |
| Abbreviate Thousands | On or off | On |
| Item Names When Locked | On or off | On |
| Compact Columns | 3–9 | 9 |

### Visuality

Add particles to rain, combat, mobs, blocks and armor.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Enable Visuality | On or off | On |
| Slime | On or off | On |
| Charge | On or off | On |
| Sparkles | On or off | On |
| Soul | On or off | On |
| Water Circles | On or off | On |
| Hit Particles | On or off | On |
| Shiny Armor | On or off | On |
| Shiny Blocks | On or off | On |
| Particle Density | 10–100% in steps of 5 | 100% |
| Particle Size | 25–200% in steps of 5 | 100% |
| Particle Lifetime | 25–150% in steps of 5 | 100% |
| Opacity | 10–100% in steps of 5 | 100% |
| Entity Effect Distance | 4–32 blocks in steps of 2 | 32 blocks |
| Full Bright Sparkles | On or off | On |
| Sprinting Soul Trails | On or off | On |
| Soul Sand & Soil Wisps | On or off | On |

### Confirm Reset Keys

Makes sure you don't accidentally reset your keys!

| Setting | Choices or range | Default |
| --- | --- | --- |
| Confirm Reset Keys | On or off | On |
| Confirmation Delay | 0–3000 ms in steps of 250 | 0 ms |
| Highlight Continue in Red | On or off | Off |
| Keyboard Confirmation | On or off | On |
| Swap Button Positions | On or off | Off |

### More Chat History

Keep up to 16,384 chat messages, lines and recall entries. Restart to apply.

| Setting | Choices or range | Default |
| --- | --- | --- |
| More Chat History | On or off | On |
| Message Limit | 100–16384 | 16384 |
| Focused Height | 0–100% | — |
| Unfocused Height | 0–100% | — |
| Line Spacing | 0–100% | — |
| Chat Width | 0–100% | — |
| Chat Scale | 0–100% | — |
| Chat Opacity | 0–100% | — |

### Sodium Dynamic Lights

Use Horizon’s native lights for held items, dropped items and burning entities.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Dynamic Lights | On or off | — |
| Player Light Source | On or off | On |
| Entity Light Sources | On or off | On |
| Water Sensitive Check | On or off | On |
| TNT Lighting | Off, Simple, Fancy | Simple |
| Creeper Lighting | Off, Simple, Fancy | Off |
| Light Strength | 10–100% in steps of 5 | 100% |
| Maximum Light Level | 1–15 | 15 |
| Source Distance | 4–128 blocks in steps of 4 | 128 blocks |
| Held & Dropped Items | On or off | On |
| Burning & Luminous Entities | On or off | On |

### Status Effect Bars

Show remaining effect time on HUD and inventory icons.

| Setting | Choices or range | Default |
| --- | --- | --- |
| HUD Bars | On or off | On |
| Inventory Bars | On or off | On |
| Use Effect Colors | On or off | On |
| Below Icons | On or off | On |
| Hide Fresh Beacon Effects | On or off | On |
| Bar Thickness | 1–4 px | 1 px |
| Bar Opacity | 10–100% in steps of 5 | 100% |
| Show Empty Track | On or off | On |
| Bar Width | 50–100% in steps of 5 | 100% |
| Drain Left to Right | On or off | Off |
| Low Time Warning | 0–30 sec | 0 sec |

### InvMove

Move while browsing inventories and containers. Typing takes priority.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Inventory Movement | On or off | On |
| Creative Inventory | On or off | On |
| Allow Jumping | On or off | On |
| Allow Sprinting | On or off | On |
| Hide Inventory Background | On or off | On |
| Forward & Back | On or off | On |
| Strafe Left & Right | On or off | On |
| Survival Inventory & Containers | On or off | On |
| Sneak Key | Flying or Crouched, Always, Never | Flying or Crouched |

### Mouse Tweaks

Transfer items with the scroll wheel or by dragging over slots.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Wheel Transfers | On or off | On |
| Right Drag to Place | On or off | On |
| Left Drag to Collect | On or off | On |
| Shift Drag Quick Move | On or off | On |
| Invert Scroll Direction | On or off | Off |
| Items per Wheel Step | 1–16 | 1 |
| Require Shift for Wheel | On or off | Off |
| Scroll Crafting Results | On or off | On |
| Pull Matching Items | On or off | On |
| Move Items Out | On or off | On |

### Cherished Worlds

Star worlds and servers to pin them and prevent accidental deletion.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Favorite Worlds and Servers | On or off | On |
| Favorite Worlds | On or off | On |
| Favorite Servers | On or off | On |
| Sort Favorites First | On or off | On |
| Show Empty Stars Only on Hover | On or off | Off |
| Star Tooltips | On or off | On |
| Star Color | Gold, Mint, Coral, Sky, White | Gold |

### Delete Worlds To Trash

Move deleted worlds to a recoverable folder next to saves.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Move Deleted Worlds to Trash | On or off | On |
| Show Trash Folder Button | On or off | On |
| Place Trash Button on Left | On or off | Off |
| Confirm Successful Moves | On or off | Off |
| Swap Move and Cancel | On or off | Off |

### Simple Datapacks

Select data packs from the game datapacks directory or Downloads without moving them.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Shared Data Packs | On or off | On |
| Check Downloads for Packs | On or off | On |
| Check Shared Data Packs Folder | On or off | On |
| Load Pack Icons | On or off | On |
| Label Pack Sources | On or off | Off |
| Show in Picker | ZIPs & Folders, ZIPs Only, Folders Only | ZIPs & Folders |
| New Pack Priority | Top, Bottom | Top |

### FastQuit

Return to the main menu during a local save. Wait for the save before entering another world or quitting.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Save in Background | On or off | On |
| Show Saving Status | On or off | On |
| Status Position | Top Right, Top Left, Bottom Right, Bottom Left, Top Center | Top Right |
| Status Background | On or off | On |
| Animate Ellipsis | On or off | Off |
| Show Elapsed Time | On or off | Off |

### BetterF3

Customize the F3 overlay. Press F3 + M to edit both columns, modules, lines and colors.

| Setting | Choices or range | Default |
| --- | --- | --- |
| BetterF3 | On or off | On |
| Auto Start | On or off | Off |
| Space Modules | On or off | Off |
| Performance Optimizations | On or off | On |
| Shadow Text | On or off | On |
| Enable Animations | On or off | On |
| Animation Speed | 100–300% in steps of 5 | 100% |
| Font Scale | 10–200% in steps of 5 | 100% |
| Hide the Debug Crosshair | On or off | Off |
| Hide Sidebar | On or off | On |
| Hide Bossbar | On or off | On |
| Always Enable the Profiler | On or off | Off |
| Always Enable the TPS Graph | On or off | Off |
| Always Enable the Ping Graph | On or off | Off |
| Background Alpha | 0–255 | 111 |
| Background Red | 0–255 | 80 |
| Background Green | 0–255 | 80 |
| Background Blue | 0–255 | 80 |
| Color Palette | Module Colors, Pastel, Sunset, Mint, Monochrome | Module Colors |
| Default Column Sides | On or off | On |
| Extra Module Spacing | 0–12 px | 0 px |
| Screen Margin | 0–16 px | 2 px |
| Memory Usage Colors | On or off | On |
| Time Format | 24-hour, 12-hour, 24-hour (short) | 24-hour |

### Fancy Toasts

Display advancement cards with configurable colors, placement, motion and sounds.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Fancy Toasts | On or off | On |
| Theme | Vanilla, Modern, Nature, Neon, OG, Steamy, Terracraft, Landspaper | Vanilla |
| Animate Toasts | On or off | On |
| Animation | Standard, Playful, Quirky, Old-Like | Standard |
| Animation Speed | 50–200% in steps of 10 | 100% |
| Position | Top, Bottom, Top Left, Top Right | Top |
| Transparent in Menus | On or off | On |
| Task and Goal Sounds | On or off | On |
| Toast Width | 130–230 px in steps of 2 | 162 px |
| Toast Height | 32–84 px in steps of 2 | 70 px |
| Spacing | 0–12 px | 3 px |
| Show Description | On or off | On |
| Sound Volume | 0–100% in steps of 5 | 100% |
| Sound Pitch | 50–150% in steps of 5 | 100% |

### Better Statistics Screen

Find, sort and group your stats. Browse local snapshots without changing your world.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Statistics browser | On or off | On |
| Render mob previews | On or off | On |
| Default Tab | General, Items, Mobs | General |
| Default Sort | A - Z, Highest, Lowest | A - Z |
| Hide Zero Values by Default | On or off | Off |
| Group by Default | On or off | Off |
| Show Tooltips | On or off | On |
| Rows per Wheel Step | 1–8 | 2 |
| Live Refresh Interval | 1–10 sec | 1 sec |

### Better Advancements

Expand and zoom the advancement tree. Hover to see progress and individual requirements.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Better Advancements | On or off | On |
| Window size | 50–100% in steps of 5 | 100% |
| Default zoom | 50–200% in steps of 10 | 100% |
| Fade on hover | On or off | On |
| Show title | On or off | On |
| Criteria | All, Remaining, Hidden | All |
| Tab order | Default, A - Z | Default |
| Connections | Default, Direct, Hidden | Default |
| Colors | Default, Emerald, Aqua, Violet | Default |
| Zoom Step | 5–50% in steps of 5 | 10% |
| Reverse Scroll Zoom | On or off | Off |
| Advancement Tooltips | On or off | On |
| Show Descriptions | On or off | On |
| Show Requirement Counts | On or off | On |
| Tooltip Delay | 0–1500 ms in steps of 50 | 0 ms |

### Soul Fire'd

Soul fire burns blue and deals extra burn damage in local worlds. Ordinary fire stays unchanged.

| Setting | Choices or range | Default |
| --- | --- | --- |
| Soul Fire'd | On or off | On |
| Blue Flames | On or off | On |
| Extra Burn Damage | On or off | On |
| Transfer Soul Fire | On or off | On |
| Soul Enchantments (reload) | On or off | On |
| First-Person Blue Flames | On or off | On |
| Player Flames | On or off | On |
| Mob Flames | On or off | On |
| Dropped Item Flames | On or off | On |
| Projectile Flames | On or off | On |
| Burn Damage Multiplier | 100–400% in steps of 25 | 200% |
| Transfer via Arrows | On or off | On |
| Transfer via Melee | On or off | On |
