//! BetterF3 20.0.0 modules. Each copy in either column owns its line and color choices.
use std::{
    fmt::Write,
    sync::{LazyLock, RwLock},
};

pub const SETTING: &str = "debug_modules";
pub const MAX: usize = 32;
pub const DISABLED: u32 = 1 << 31;
pub const MODULES: &[(&str, &[&str])] = &[
    ("Minecraft", &["Minecraft"]),
    ("FPS", &["FPS"]),
    (
        "Graphics",
        &[
            "Render Distance",
            "Graphics",
            "Clouds",
            "Biome Blend Radius",
            "Shader",
        ],
    ),
    (
        "Server",
        &[
            "Server Tick",
            "Packets Sent",
            "Packets Received",
            "Tick Manager Status",
        ],
    ),
    (
        "Coordinates",
        &[
            "XYZ",
            "Block",
            "Chunk Relative",
            "Chunk Coordinates",
            "Velocity",
            "Absolute Velocity",
            "Horizontal Velocity",
        ],
    ),
    (
        "Chunks",
        &[
            "Chunk Sections",
            "Chunk Culling",
            "Pending Chunks",
            "Pending Uploads to GPU",
            "Available Buffers",
            "Client Chunk Cache",
            "Loaded Chunks",
            "Loaded Chunks (Server)",
            "Forceloaded Chunks",
            "Spawn Chunks",
            "Region File",
        ],
    ),
    (
        "Location",
        &[
            "Dimension",
            "Facing",
            "Rotation",
            "Light",
            "Light (Server)",
            "Highest Block",
            "Highest Block (Server)",
            "Biome",
            "Local Difficulty",
            "Current Day Ticks",
            "Days Played",
            "Slime Chunk",
        ],
    ),
    (
        "Entities",
        &[
            "Particles",
            "Entities",
            "Monsters",
            "Creatures",
            "Ambient",
            "Axolotls",
            "Underground Water Creatures",
            "Water Creatures",
            "Water Ambient",
            "Misc",
        ],
    ),
    ("Sounds", &["Sounds", "Ambient Sounds", "Mood"]),
    (
        "Help",
        &[
            "Pie Graph (F3+1)",
            "FPS / TPS (F3+2)",
            "Ping / Bandwidth (F3+3)",
            "For help",
        ],
    ),
    ("Empty", &[]),
    (
        "Misc Left",
        &["Simulation Distance", "Post Effects", "LOD Distance"],
    ),
    (
        "System",
        &[
            "Current Time",
            "Runtime",
            "Memory Usage",
            "Allocation Rate",
            "Allocated Memory",
            "CPU",
            "Display",
            "GPU",
            "GPU Utilization",
            "Graphics API",
            "GPU Driver",
        ],
    ),
    (
        "Misc Right",
        &["Resolution Scale", "Window", "Refresh Rate"],
    ),
    (
        "Targeted",
        &[
            "Targeted Block",
            "Block ID",
            "Block States",
            "Block Tags",
            "Blank Line",
            "Targeted Fluid",
            "Fluid ID",
            "Fluid States",
            "Fluid Tags",
            "Another Blank Line",
            "Targeted Entity",
        ],
    ),
];
pub const RED: u32 = 0xff5555;
pub const GREEN: u32 = 0x55ff55;
pub const GOLD: u32 = 0xffaa00;
pub const AQUA: u32 = 0x55ffff;
pub const YELLOW: u32 = 0xffff55;
pub const PALETTE: [u32; 16] = [
    0, 0x0000aa, 0x00aa00, 0x00aaaa, 0xaa0000, 0xaa00aa, GOLD, 0xaaaaaa, 0x555555, 0x5555ff, GREEN,
    AQUA, RED, 0xff55ff, YELLOW, 0xffffff,
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Module {
    pub id: usize,
    pub hidden: u32,
    pub option: u8,
    pub colors: [u32; 5],
}
impl Module {
    pub fn new(id: usize) -> Self {
        let colors = match id {
            0 => [0xa0522d, 0x00aa00, 0, 0, 0],
            1 => [GREEN, YELLOW, RED, 0, 0],
            3 => [0xaaaaaa, YELLOW, 0, 0, 0],
            4 => [RED, 0xffffff, RED, GREEN, AQUA],
            5 => [0x00aaff, YELLOW, GOLD, GREEN, RED],
            6 => [0x00aa00, AQUA, 0, 0, 0],
            7 => [RED, YELLOW, GOLD, 0, 0],
            8 => [GOLD, AQUA, 0x00aaaa, 0, 0],
            9 | 11 | 13 => [0xfdfd96, AQUA, GREEN, RED, 0],
            14 => [0x00aaff, YELLOW, 0, 0, 0],
            _ => [GOLD, AQUA, 0, 0, 0],
        };
        Self {
            id,
            colors,
            hidden: 0,
            option: 0,
        }
    }
    pub fn spaces(self) -> usize {
        usize::from(self.option.min(19)) + 1
    }
    pub fn extra_fields(self) -> usize {
        match self.id {
            10 => 1,
            12 => 2,
            _ => 0,
        }
    }
    pub fn step(self, field: usize) -> u8 {
        match (self.id, field) {
            (10, 0) => (self.option + 1) % 20,
            (12, 0) => (self.option & !3) | (((self.option & 3) + 1) % 3),
            (12, 1) => (self.option & 3) | ((((self.option >> 2) + 1) % 6) << 2),
            _ => self.option,
        }
    }
    pub fn memory_color(self, fallback: bool) -> bool {
        match self.option & 3 {
            1 => true,
            2 => false,
            _ => fallback,
        }
    }
    pub fn clock_format(self, default: i32) -> &'static str {
        let mode = match self.option >> 2 {
            0 => default + 1,
            n => i32::from(n),
        };
        match mode {
            2 => "%I:%M:%S %p",
            3 => "%H:%M",
            4 => "%H:%M:%S%.3f",
            5 => "%Y-%m-%d %H:%M",
            _ => "%H:%M:%S",
        }
    }
    pub fn visible(self, line: usize) -> bool {
        self.hidden & (DISABLED | 1 << line) == 0
    }
    pub fn color_names(self) -> &'static [&'static str] {
        match self.id {
            1 => &["FPS High Color", "FPS Medium Color", "FPS Low Color"],
            4 => &["Name Color", "Value Color", "X Color", "Y Color", "Z Color"],
            5 => &[
                "Name Color",
                "Value Color",
                "Total Color",
                "Enabled Color",
                "Disabled Color",
            ],
            7 => &["Name Color", "Value Color", "Total Color"],
            8 => &["Name Color", "Value Color", "Maximum Color"],
            9 => &[
                "Name Color",
                "Value Color",
                "Enabled Color",
                "Disabled Color",
            ],
            10 => &[],
            _ => &["Name Color", "Value Color"],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Layout(pub [Vec<Module>; 2]);
impl Default for Layout {
    fn default() -> Self {
        Self([
            (0..12).map(Module::new).collect(),
            [12, 13, 10, 14].map(Module::new).to_vec(),
        ])
    }
}

impl Layout {
    pub fn save(&self) -> String {
        let mut text = String::new();
        for (i, side) in self.0.iter().enumerate() {
            if i == 1 {
                text.push_str("|\n");
            }
            for (at, m) in side.iter().enumerate() {
                if at > 0 && at % 12 == 0 {
                    text.push('\n');
                }
                let _ = write!(
                    text,
                    "{:02x}{:08x}",
                    m.id,
                    m.hidden | (u32::from(m.option) << 16)
                );
                for rgb in m.colors {
                    let _ = write!(text, "{rgb:06x}");
                }
            }
        }
        text
    }

    fn parse(raw: &str) -> Option<Self> {
        if raw.len() > 2700 {
            return None;
        }
        let clean = raw.lines().collect::<String>();
        let (left, right) = clean.split_once('|')?;
        let mut result = Self([Vec::new(), Vec::new()]);
        for (side, part) in result.0.iter_mut().zip([left, right]) {
            if part.len() > MAX * 40
                || part.len() % 40 != 0
                || !part.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return None;
            }
            for i in (0..part.len()).step_by(40) {
                let id = usize::from_str_radix(&part[i..i + 2], 16).ok()?;
                if id >= MODULES.len() {
                    return None;
                }
                let mut m = Module::new(id);
                let bits = u32::from_str_radix(&part[i + 2..i + 10], 16).ok()?;
                m.hidden = bits & (DISABLED | 0xffff);
                let option = (bits >> 16) as u8;
                m.option = match id {
                    10 => option.min(19),
                    12 if option < 24 => option,
                    _ => 0,
                };
                for (j, color) in m.colors.iter_mut().enumerate() {
                    let start = i + 10 + j * 6;
                    *color = u32::from_str_radix(&part[start..start + 6], 16).ok()?;
                }
                side.push(m);
            }
        }
        Some(result)
    }
}
static LAYOUT: LazyLock<RwLock<Layout>> = LazyLock::new(Default::default);
pub fn layout() -> std::sync::RwLockReadGuard<'static, Layout> {
    LAYOUT.read().unwrap_or_else(|err| err.into_inner())
}
pub fn load(raw: &str) {
    *LAYOUT.write().unwrap_or_else(|err| err.into_inner()) = Layout::parse(raw).unwrap_or_default();
}

/// Keep the requested scale while both columns fit. Never force a font that
/// was legible below one physical pixel per glyph pixel.
pub fn fitting_scale(
    requested: f32,
    physical_scale: f32,
    width: i32,
    available: [i32; 2],
    columns: [[i32; 2]; 2],
) -> f32 {
    let required = columns[0][0] + columns[1][0] + 4;
    let mut fit = width as f32 / required.max(1) as f32;
    for (height, [_, lines]) in available.into_iter().zip(columns) {
        if lines > 0 {
            fit = fit.min(height.max(0) as f32 / lines as f32);
        }
    }
    requested.min(fit.max(1. / physical_scale.max(1.)))
}

#[test]
fn columns_leave_room_for_chat_and_long_hardware_names() {
    let small = [[180, 200], [260, 150]];
    assert_eq!(fitting_scale(1., 3., 500, [260, 260], small), 1.);
    assert_eq!(fitting_scale(1., 3., 500, [100, 260], small), 0.5);
    assert_eq!(fitting_scale(2., 2., 333, [300, 300], small), 0.75);
    assert_eq!(fitting_scale(0.25, 2., 250, [120, 90], small), 0.25);
    assert_eq!(fitting_scale(1., 3., 500, [0, 0], [[0, 0]; 2]), 1.);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_sides_roundtrip_including_duplicates_hidden_lines_and_empty_lists() {
        let mut l = Layout::default();
        l.0[0][4].hidden = 0x41;
        l.0[1][0].colors[0] = 0x010203;
        l.0[1][0].option = 18;
        assert!(!l.0[1][0].memory_color(true));
        assert_eq!(l.0[1][0].clock_format(1), "%H:%M:%S%.3f");
        l.0[1][2].option = 19;
        assert_eq!(l.0[1][2].spaces(), 20);
        assert_eq!(l.0[1][2].step(0), 0);
        l.0[1].push(Module::new(4));
        assert_eq!(Layout::parse(&l.save()), Some(l));
        assert_eq!(Layout::parse("|").unwrap().save(), "|\n");
        for bad in [
            "",
            "fff|",
            "||",
            "界|",
            &("1".repeat(40) + "|"),
            &("0".repeat(40 * (MAX + 1)) + "|"),
        ] {
            assert!(Layout::parse(bad).is_none());
        }
    }
}
