mod minimap;
mod recipes;
mod zoom;
use horizon_mod_sdk::{
    Mod, Registration, browser, game, hud, input, render, storage,
    ui::{self, ButtonWidget, Widget},
};
use minimap::Minimap;
use recipes::Recipes;
use zoom::Zoom;

const OPTIONS: [(&str, &str, bool); 10] = [
    ("hud", "Debug HUD", false),
    ("xyz", "Coordinates", true),
    ("chunk", "Chunk and local position", true),
    ("facing", "Facing", true),
    ("dimension", "Dimension", true),
    ("target", "Target block", true),
    ("fps", "Frame counter", false),
    ("map", "Minimap", true),
    ("magnify", "Zoom", true),
    ("items", "Recipe browser", true),
];
struct Mobile {
    flags: [bool; 10],
    map: Minimap,
    zoom: Zoom,
    recipes: Recipes,
}
impl Mobile {
    fn page(&self) {
        let mut rows = Vec::new();
        for (i, (_, label, _)) in OPTIONS.iter().enumerate() {
            if (1..=6).contains(&i) && !self.flags[0] {
                continue;
            }
            rows.push(Widget::Button(ButtonWidget {
                id: 100 + i as u32,
                label: format!("{}: {}", label, if self.flags[i] { "ON" } else { "OFF" }),
            }));
            if self.flags[i] {
                match i {
                    7 => rows.extend(self.map.buttons()),
                    8 => {
                        rows.push(Widget::Button(ButtonWidget {
                            id: 40,
                            label: if self.zoom.active() {
                                "Stop zoom"
                            } else {
                                "Start zoom"
                            }
                            .into(),
                        }));
                        rows.extend(self.zoom.buttons())
                    }
                    9 => rows.extend(self.recipes.buttons()),
                    _ => {}
                }
            }
        }
        ui::set_settings(&rows);
    }
    fn change(&mut self, i: usize, on: bool) -> Result<(), String> {
        storage::set(OPTIONS[i].0, if on { b"true" } else { b"false" })?;
        self.flags[i] = on;
        match i {
            7 => {
                if on {
                    self.map.show()
                } else {
                    render::set_minimap(None)
                }
            }
            8 if !on => self.zoom.toggle(false),
            9 if !on => self.recipes.clear(),
            0..=6 => self.panel(),
            _ => {}
        }
        self.page();
        Ok(())
    }
    fn panel(&self) {
        if !self.flags[0] {
            hud::clear();
            return;
        }
        let Some(p) = game::get_player() else {
            hud::clear();
            return;
        };
        let mut lines = vec![];
        let mut push = |text, color| lines.push(hud::Line { text, color });
        if self.flags[6] {
            push(format!("{} fps", render::frame_stats().fps), 0x8bffa1);
        }
        if self.flags[1] {
            push(
                format!("XYZ: {:.2} / {:.2} / {:.2}", p.x, p.y, p.z),
                0xffffff,
            );
        }
        if self.flags[2] {
            let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
            push(
                format!(
                    "Chunk: {} {} {} [{} {} {}]",
                    x >> 4,
                    y >> 4,
                    z >> 4,
                    x & 15,
                    y & 15,
                    z & 15
                ),
                0xffdb79,
            );
        }
        if self.flags[3] {
            let dir = ["South", "West", "North", "East"]
                [((p.yaw / 90.).round() as i32).rem_euclid(4) as usize];
            push(
                format!("Facing: {dir} ({:.1} / {:.1})", p.yaw, p.pitch),
                0x80eeff,
            );
        }
        if self.flags[4] {
            push(p.dimension, 0xcda5ff);
        }
        if self.flags[5] {
            if let Some(h) = game::raycast(20.) {
                push(
                    format!("{} @ {} {} {}", h.block, h.block_x, h.block_y, h.block_z),
                    0xb5ff91,
                );
            }
        }
        if lines.is_empty() {
            hud::clear()
        } else {
            hud::set_panel(hud::Corner::TopLeft, &lines);
        }
    }
}
impl Mod for Mobile {
    fn init() -> Result<(Self, Registration), String> {
        let flags = OPTIONS.map(|(k, _, d)| storage::get(k).map_or(d, |v| v == b"true"));
        let m = Self {
            flags,
            map: Minimap::init()?.0,
            zoom: Zoom::init()?.0,
            recipes: Recipes::init()?.0,
        };
        if flags[7] {
            m.map.show();
        }
        m.page();
        Ok((
            m,
            Registration::new().on_tick().on_frame().command("sodium"),
        ))
    }
    fn tick(&mut self, t: u64) {
        if self.flags[0] && t % 4 == 0 {
            self.panel();
        }
    }
    fn frame(&mut self, t: f32) {
        if self.flags[8] {
            self.zoom.frame(t);
        } else {
            let _ = input::poll();
        }
        if self.flags[9] {
            self.recipes.frame(t);
        } else {
            let _ = browser::poll();
        }
    }
    fn ui_settings_opened(&mut self) {
        self.page();
    }
    fn ui_select(&mut self, id: u32, row: u32) {
        match id {
            100..=109 => {
                let i = (id - 100) as usize;
                if let Err(e) = self.change(i, !self.flags[i]) {
                    horizon_mod_sdk::chat::show(&e);
                }
                return;
            }
            11..=15 if self.flags[7] => self.map.ui_select(id, row),
            22..=24 if self.flags[8] => self.zoom.ui_select(id, row),
            40 if self.flags[8] => self.zoom.toggle(!self.zoom.active()),
            31 if self.flags[9] => self.recipes.ui_select(id, row),
            _ => return,
        }
        self.page();
    }
    fn command(&mut self, _: &str, args: &str) -> Result<Option<String>, String> {
        let words: Vec<_> = args.split_whitespace().collect();
        if let [key, state @ ("on" | "off")] = words.as_slice() {
            let on = *state == "on";
            if *key == "zoom" && self.flags[8] {
                self.zoom.toggle(on);
                self.page();
            } else if let Some(i) = OPTIONS.iter().position(|o| o.0 == *key) {
                self.change(i, on)?;
            } else {
                return Err("Unknown or disabled option".into());
            }
            return Ok(Some(format!("{key} {state}")));
        }
        Ok(Some(
            "/sodium hud|xyz|chunk|facing|dimension|target|fps|map|magnify|zoom|items on|off"
                .into(),
        ))
    }
}
horizon_mod_sdk::export_mod!(Mobile);
