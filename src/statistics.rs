//! Input state for the statistics screen. File access stays in the game helper.
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Tab(usize),
    Search,
    Sort,
    Active,
    Group,
    Metric,
    Next,
    Save,
    Folder,
}

#[derive(Default)]
pub struct View {
    pub tab: usize,
    pub metric: usize,
    pub sort: usize,
    pub active: bool,
    pub grouped: bool,
    pub search: String,
    pub focused: bool,
    pub offset: f32,
    pub max: f32,
    pub fresh: bool,
    pub changed: bool,
    pub click: bool,
    pub request: Option<(Action, bool)>,
    pub buttons: Vec<([f32; 4], Action)>,
    pub bar: [f32; 4],
    pub dragging: bool,
    pub done: [f32; 4],
}
thread_local! {static VIEW:RefCell<View>=RefCell::default();}
pub fn with<R>(f: impl FnOnce(&mut View) -> R) -> R {
    VIEW.with_borrow_mut(f)
}
pub fn on(screen: &str) -> bool {
    screen == "stats" && crate::features::enabled("better_stats")
}

fn contains([x, y, w, h]: [f32; 4], [a, b]: [f32; 2]) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}

impl View {
    pub fn reset(&mut self) {
        *self = Self {
            tab: crate::features::number("stats_start") as usize,
            sort: crate::features::number("stats_sort") as usize,
            active: crate::features::enabled("stats_active"),
            grouped: crate::features::enabled("stats_group"),
            fresh: true,
            changed: true,
            ..Self::default()
        };
    }
    fn update(&mut self) {
        self.offset = 0.;
        self.changed = true;
    }
    pub fn scroll(&mut self, delta: f32) {
        self.offset = (self.offset - delta * crate::features::number("stats_scroll") as f32)
            .clamp(0., self.max);
    }
    pub fn drag(&mut self, p: [f32; 2]) {
        if self.dragging && self.bar[3] > 0. {
            self.offset = ((p[1] - self.bar[1]) / self.bar[3]).clamp(0., 1.) * self.max;
        }
    }
    pub fn press(&mut self, p: [f32; 2], button: i32) -> bool {
        if contains(self.done, p) && button == 0 {
            return false;
        }
        self.focused = false;
        if button == 0 && contains(self.bar, p) {
            self.dragging = true;
            self.drag(p);
            return true;
        }
        let Some(&(_, action)) = self.buttons.iter().find(|(rect, _)| contains(*rect, p)) else {
            return true;
        };
        let reverse = button == 1;
        self.click = true;
        match action {
            Action::Tab(t) => {
                self.tab = t;
                self.metric = 0;
            }
            Action::Search => {
                self.focused = true;
                if reverse {
                    self.search.clear();
                } else {
                    return true;
                }
            }
            Action::Sort => self.sort = (self.sort + if reverse { 2 } else { 1 }) % 3,
            Action::Metric => {
                let n = if self.tab == 1 { 7 } else { 3 };
                self.metric = (self.metric + if reverse { n - 1 } else { 1 }) % n;
            }
            Action::Active => self.active = !self.active,
            Action::Group => self.grouped = !self.grouped,
            _ => {
                self.request = Some((action, reverse));
                return true;
            }
        }
        self.update();
        true
    }
    pub fn type_char(&mut self, c: char) {
        if self.focused && !c.is_control() && self.search.len() < 96 {
            self.search.push(c);
            self.update();
        }
    }
    pub fn key(&mut self, k: &str, ctrl: bool) -> bool {
        match k.strip_prefix("key.keyboard.").unwrap_or(k) {
            "escape" if !self.focused => return false,
            "escape" | "enter" => self.focused = false,
            "f" if ctrl => self.focused = true,
            "backspace" if self.focused => {
                if ctrl {
                    self.search.clear()
                } else {
                    self.search.pop();
                }
                self.update();
            }
            "up" => self.scroll(0.5),
            "down" => self.scroll(-0.5),
            "page.up" => self.scroll(3.),
            "page.down" => self.scroll(-3.),
            "home" => self.offset = 0.,
            "end" => self.offset = self.max,
            "tab" => {
                self.tab = (self.tab + 1) % 3;
                self.metric = 0;
                self.update();
            }
            _ if !self.focused => return false,
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_and_scrolling_stay_in_bounds() {
        let mut v = View::default();
        v.buttons.push(([1., 2., 40., 18.], Action::Search));
        v.press([4., 4.], 0);
        v.type_char('é');
        assert!(v.key("key.keyboard.backspace", false));
        assert!(v.search.is_empty());
        assert!(v.key("key.keyboard.escape", false));
        assert!(!v.key("key.keyboard.escape", false));
        v.max = 8.;
        v.scroll(-120.);
        assert_eq!(v.offset, 8.);
        v.scroll(200.);
        assert_eq!(v.offset, 0.);
    }
}
