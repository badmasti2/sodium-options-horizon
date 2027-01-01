use super::{DrawContext, GREY, Point, Rect, WHITE, crop, fill, frame, shadow};
use crate::features::enabled;
use std::{
    cell::RefCell,
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub enum Change {
    Pin(String),
    Move(String),
    Open,
    Dismiss,
}
enum Dialog {
    Move(String, String),
    Info(String),
}
#[derive(Default)]
pub struct Worlds {
    root: PathBuf,
    stars: BTreeSet<String>,
    rows: Vec<(String, Rect)>,
    dialog: Option<Dialog>,
    buttons: Vec<(Rect, Change)>,
    next: Option<Change>,
    server: bool,
}
thread_local! {static WORLDS: RefCell<Worlds> = RefCell::default();}
pub fn with<R>(f: impl FnOnce(&mut Worlds) -> R) -> R {
    WORLDS.with_borrow_mut(f)
}

impl Worlds {
    pub fn start(&mut self, saves: &Path, server: bool) {
        if self.root != saves {
            self.root = saves.to_owned();
            self.stars.clear();
            match fs::read_to_string(self.file()) {
                Ok(data) => self.stars.extend(data.lines().map(str::to_owned)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(_) => self.info("Could not read favorites."),
            }
        }
        if self.server != server {
            self.dialog = None;
            self.next = None;
            self.server = server;
        }
        self.rows.clear();
    }
    fn file(&self) -> PathBuf {
        self.root
            .parent()
            .unwrap_or(&self.root)
            .join("config/sodium_options/cherished.txt")
    }
    pub fn info(&mut self, message: &str) {
        self.dialog = Some(Dialog::Info(message.into()));
    }
    pub fn pinned(&self, key: &str) -> bool {
        enabled("cherished")
            && enabled(if key.starts_with("world:") {
                "star_worlds"
            } else {
                "star_servers"
            })
            && self.stars.contains(key)
    }
    pub fn ask(&mut self, key: &str, label: &str) -> bool {
        if self.pinned(key) {
            self.info("Unstar this favorite before removing it.");
            true
        } else if enabled("world_trash") && key.starts_with("world:") {
            self.dialog = Some(Dialog::Move(key.into(), label.into()));
            true
        } else {
            false
        }
    }
    pub fn row(&mut self, key: String, x: f32, y: f32) {
        self.rows.push((key, Rect(x, y, 16., 16.)));
    }
    pub fn take(&mut self) -> Option<Change> {
        self.next.take()
    }
    pub fn pin(&mut self, key: String) -> io::Result<()> {
        if key.contains(['\n', '\r']) || !self.rows.iter().any(|(id, _)| *id == key) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut updated = self.stars.clone();
        if !updated.remove(&key) {
            updated.insert(key);
        }
        let path = self.file();
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("new");
        fs::write(
            &tmp,
            updated.iter().map(|k| format!("{k}\n")).collect::<String>(),
        )?;
        fs::rename(&tmp, path)?;
        self.stars = updated;
        Ok(())
    }
    fn button(&mut self, d: &mut dyn DrawContext, p: Point, b: Rect, name: &str, action: Change) {
        frame(d, b, b.contains(p), true);
        shadow(d, name, b, WHITE);
        self.buttons.push((b, action));
    }
    fn draw(&mut self, d: &mut dyn DrawContext, p: Point) {
        self.buttons.clear();
        let [w, h] = d.size();
        let center = (w * 0.5).floor();
        if let Some(dialog) = &self.dialog {
            fill(d, Rect(0., 0., w, h), 0xcf101019);
            let y = (h * 0.5).floor() - 32.;
            let (title, detail, action) = match dialog {
                Dialog::Move(key, name) => (
                    format!("Move {} to World Trash?", crop(d, name, w - 156.)),
                    "You can recover this world from the Trash folder.".to_owned(),
                    Some(Change::Move(key.clone())),
                ),
                Dialog::Info(message) => ("World Management".to_owned(), message.clone(), None),
            };
            shadow(d, &title, Rect(0., y, w, 18.), WHITE);
            let mut detail_y = y + 21.;
            if let Some(Change::Move(key)) = &action
                && let Some(folder) = key.strip_prefix("world:")
            {
                let label = crop(d, &format!("Folder: {folder}"), w - 18.);
                shadow(d, &label, Rect(0., y + 16., w, 13.), GREY);
                detail_y = y + 29.;
            }
            shadow(d, &detail, Rect(0., detail_y, w, 16.), GREY);
            if let Some(action) = action {
                let side = if enabled("trash_flip") { 2. } else { -102. };
                self.button(
                    d,
                    p,
                    Rect(center + side, y + 50., 100., 20.),
                    "Move to Trash",
                    action,
                );
                self.button(
                    d,
                    p,
                    Rect(center - 100. - side, y + 50., 100., 20.),
                    "Cancel",
                    Change::Dismiss,
                );
            } else {
                self.button(
                    d,
                    p,
                    Rect(center - 50., y + 50., 100., 20.),
                    "Back",
                    Change::Dismiss,
                );
            }
            return;
        }
        if !self.server && enabled("world_trash") && enabled("trash_button") {
            self.button(
                d,
                p,
                Rect(
                    if enabled("trash_left") {
                        (center - 148.).max(3.)
                    } else {
                        (center + 104.).min(w - 47.)
                    },
                    23.,
                    44.,
                    20.,
                ),
                "Trash",
                Change::Open,
            );
        }
        let mut tip = None;
        for (key, r) in &self.rows {
            let selected = self.pinned(key);
            let hover = r.contains(p);
            if !selected && !hover && enabled("star_hover") {
                continue;
            }
            let color = if selected {
                [0xffffd54b, 0xff94e4d3, 0xffff8277, 0xff69b5ff, WHITE]
                    [crate::features::number("star_color") as usize]
            } else if hover {
                WHITE
            } else {
                0xffb0b0b0
            };
            // A small pixel star stays legible even with a replacement font.
            let mask = [
                0x020u16, 0x020, 0x070, 0x7ff, 0x3fe, 0x1fc, 0x0f8, 0x1dc, 0x18c, 0x104,
            ];
            for (y, bits) in mask.iter().copied().enumerate() {
                for x in 0..11 {
                    if bits & (1 << x) == 0 {
                        continue;
                    }
                    let inside = y > 0
                        && y + 1 < mask.len()
                        && (bits >> 1 & bits << 1 & mask[y - 1] & mask[y + 1]) & (1 << x) != 0;
                    let pixel = Rect(r.0 + x as f32 + 2., r.1 + y as f32 + 3., 1., 1.);
                    fill(
                        d,
                        pixel,
                        if inside && !selected {
                            0x90000000
                        } else {
                            color
                        },
                    );
                }
            }
            if hover && enabled("star_tips") {
                tip = Some(if selected {
                    "Remove from favorites"
                } else {
                    "Add to favorites"
                });
            }
            self.buttons.push((*r, Change::Pin(key.clone())));
        }
        if let Some(tip) = tip {
            let _ = d.gui_tooltip(&[mod_api::Text::literal(tip)], p);
        }
    }
}
pub fn on_list(id: &str) -> bool {
    matches!(id, "world_select" | "multiplayer")
}
pub fn modal(id: &str) -> bool {
    on_list(id) && with(|s| s.dialog.is_some())
}
pub fn render(d: &mut dyn DrawContext, p: Point) {
    with(|s| s.draw(d, p));
}
pub fn press(p: Point, button: i32) -> bool {
    with(|s| {
        if button == 0
            && let Some((_, action)) = s.buttons.iter().find(|(b, _)| b.contains(p))
        {
            s.next = Some(action.clone());
            s.dialog = None;
            s.buttons.clear();
            return true;
        }
        s.dialog.is_some()
    })
}
pub fn key(key: &str) -> bool {
    with(|s| {
        if s.dialog.is_none() {
            return false;
        }
        if key.ends_with("escape") {
            s.dialog = None;
            s.buttons.clear();
            s.next = Some(Change::Dismiss);
        }
        true
    })
}

thread_local! {
    static SAVING: RefCell<Option<(std::time::Instant, String)>> = const { RefCell::new(None) };
    static COMPLETED: std::cell::Cell<Option<String>> = const { std::cell::Cell::new(None) };
}

pub fn saving(name: String) {
    SAVING.replace(Some((std::time::Instant::now(), name)));
}

fn elapsed(time: std::time::Duration) -> String {
    let secs = time.as_secs_f64().round() as u64;
    if secs < 60 {
        format!("{secs}s")
    } else {
        format!("{}min {}s", secs / 60, secs % 60)
    }
}

// A background thread stopping is not proof of a successful save. Only publish
// completion after Horizon has joined the server and checked its error channel.
pub fn finished(success: bool) {
    if let Some((t, mut name)) = SAVING.take()
        && success && enabled("fast_quit") && enabled("save_toast")
    {
        if enabled("save_timer") {
            name.push_str(&format!(" ({})", elapsed(t.elapsed())));
        }
        COMPLETED.set(Some(name));
    }
}

#[test]
fn fast_quit_reports_a_finished_save_only() {
    use std::time::Duration;
    assert_eq!(elapsed(Duration::from_millis(1499)), "1s");
    assert_eq!(elapsed(Duration::from_millis(59800)), "1min 0s");
    assert_eq!(elapsed(Duration::from_secs(93)), "1min 33s");
    saving("Test".into());
    finished(false);
    assert_eq!(COMPLETED.take(), None);
    assert!(SAVING.take().is_none());
}

pub fn indicator(host: &dyn mod_api::ClientHost, d: &mut dyn DrawContext) {
    if let Some(label) = COMPLETED.take()
        && enabled("fast_quit") && enabled("save_toast")
    {
        use mod_api::{ModToast, Text};
        let toast = ModToast::new(Text::literal("World Saved")).description(Text::literal(label));
        if let Err(e) = host.add_toast(toast) {
            eprintln!("FastQuit toast was declined: {e:?}");
        }
    }
    if let Some(t) = SAVING.with_borrow(|s| s.as_ref().map(|(t,_)| *t))
        && enabled("save_notice")
    {
        let [w, h] = d.size();
        let anchor = crate::features::number("save_pos");
        let x = match anchor {
            1 | 3 => 4.,
            4 => (w - 108.) / 2.,
            _ => w - 112.,
        };
        let b = Rect(
            x,
            if matches!(anchor, 2 | 3) { h - 22. } else { 4. },
            108.,
            18.,
        );
        if enabled("save_back") {
            fill(d, b, 0xc0000000);
        }
        let count = if enabled("save_dots") {
            (t.elapsed().as_millis() / 300 % 4) as usize
        } else {
            3
        };
        let mut text = format!("Saving World{}", &"..."[..count]);
        if enabled("save_timer") {
            text.push_str(&format!(" {}", elapsed(t.elapsed())));
        }
        shadow(d, &text, b, WHITE);
    }
}
