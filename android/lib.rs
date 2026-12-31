use horizon_native_abi::{Host, NativeMod, State, export_mod, options};
use std::{collections::BTreeMap, fs, path::PathBuf};

type Settings = BTreeMap<&'static str, &'static str>;
const DEFAULTS: [(&str, &str); 8] = [
    ("hud", "off"),
    ("xyz", "on"),
    ("chunk", "on"),
    ("facing", "on"),
    ("dimension", "on"),
    ("target", "on"),
    ("culling", "default"),
    ("hide-tags", "default"),
];

fn parse(line: &str) -> Option<(&'static str, &'static str)> {
    let mut words = line.split_whitespace();
    let key = words.next()?;
    let (key, _) = DEFAULTS.into_iter().find(|(k, _)| *k == key)?;
    let choices: &[&'static str] = match key {
        "culling" => &["off", "sync", "async"],
        "hide-tags" | "hud" | "xyz" | "chunk" | "facing" | "dimension" | "target" => &["on", "off"],
        _ => return None,
    };
    let arg = words.next()?;
    let value = choices.iter().find(|&&v| v == arg)?;
    words.next().is_none().then_some((key, *value))
}

struct Mobile {
    path: PathBuf,
    settings: Settings,
}

impl Mobile {
    fn apply(&self, host: &mut Host) {
        let mode = self.settings["culling"];
        if mode != "default" {
            host.set_option(options::ENTITY_CULLING, mode);
        }
        let tags = self.settings["hide-tags"];
        if tags != "default" {
            host.set_option(
                options::HIDE_OCCLUDED_NAME_TAGS,
                if tags == "on" { "true" } else { "false" },
            );
        }
    }
}

impl NativeMod for Mobile {
    fn new(host: &mut Host) -> Self {
        let path = host.data_dir().join("settings.txt");
        let mut settings = Settings::from(DEFAULTS);
        match fs::read_to_string(&path) {
            Ok(s) => settings.extend(s.lines().filter_map(parse)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => host.log(&format!("Cannot read mobile settings: {e}")),
        }
        let mobile = Self { path, settings };
        mobile.apply(host);
        mobile
    }

    fn tick(&mut self, host: &mut Host, game: &State) {
        // The Android port can clear mod options on world changes.
        if game.ticks % 200 == 0 {
            self.apply(host);
        }
    }

    fn command(&mut self, host: &mut Host, command: &str) -> bool {
        let command = command.trim();
        let Some(args) = command.strip_prefix("sodium") else {
            return false;
        };
        if args.is_empty() {
            host.chat(&format!(
                "HUD {} | culling {} | hide-tags {}",
                self.settings["hud"], self.settings["culling"], self.settings["hide-tags"]
            ));
            host.chat("/sodium hud|xyz|chunk|dimension|facing|target|hide-tags on|off");
            host.chat("/sodium culling off|sync|async");
            return true;
        }
        if !args.starts_with(char::is_whitespace) {
            return false;
        }
        let Some((key, value)) = parse(args) else {
            host.chat("Invalid option. Type /sodium for help.");
            return true;
        };
        let mut next = self.settings.clone();
        next.insert(key, value);
        let text: String = next
            .iter()
            .filter(|(_, v)| **v != "default")
            .map(|(k, v)| format!("{k} {v}\n"))
            .collect();
        let tmp = self.path.with_extension("tmp");
        if let Err(e) = fs::write(&tmp, text).and_then(|()| fs::rename(&tmp, &self.path)) {
            host.log(&format!("Cannot save mobile settings: {e}"));
            host.chat("Could not save settings. No change applied.");
            return true;
        }
        self.settings = next;
        self.apply(host);
        host.chat(&format!("Sodium: {key} {value}"));
        true
    }

    fn hud(&mut self, host: &mut Host, game: &State) {
        let enabled = |key: &str| self.settings[key] == "on";
        if !game.in_world || !game.playing || !enabled("hud") {
            return;
        }
        let State {
            x,
            y,
            z,
            yaw,
            pitch,
            ..
        } = *game;
        if enabled("xyz") {
            host.hud_line(&format!("XYZ: {x:.2} / {y:.2} / {z:.2}"), 0x8ffff0);
        }
        if enabled("chunk") {
            let (x, z) = (x.floor() as i32, z.floor() as i32);
            host.hud_line(
                &format!(
                    "Chunk: {} {} | Local: {} {}",
                    x.div_euclid(16),
                    z.div_euclid(16),
                    x.rem_euclid(16),
                    z.rem_euclid(16)
                ),
                0xe0d1ff,
            );
        }
        if enabled("facing") {
            let facing = ["South", "West", "North", "East"]
                [(((yaw + 45.0).rem_euclid(360.0) / 90.0) as usize) % 4];
            host.hud_line(
                &format!("Facing: {facing} ({yaw:.1} / {pitch:.1})"),
                0xffd58f,
            );
        }
        if enabled("dimension") {
            let name = match game.dimension {
                0 => "Overworld",
                1 => "Nether",
                2 => "End",
                _ => "Other",
            };
            host.hud_line(
                &format!("Dimension: {name} | Min Y: {}", game.min_y),
                0xafffa8,
            );
        }
        if enabled("target") && game.aim_hit {
            let [x, y, z] = game.aim_block;
            host.hud_line(&format!("Target: {x} {y} {z}"), 0xffb5c9);
        }
    }
}

export_mod!(Mobile);

#[cfg(test)]
mod tests;
