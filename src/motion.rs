use super::Game;
use horizon_client::hud::{HudBatch, HudVertex};
use sodium_options::features::{enabled, number};
use std::cell::RefCell;
use std::time::Instant;

#[derive(Default)]
struct Motion {
    view: String,
    container: bool,
    start: Option<Instant>,
    first: usize,
    last_seen: Option<Instant>,
    chat_first: usize,
    chat_count: u64,
    chat_top: Option<f32>,
    arrivals: std::collections::VecDeque<(Instant, f32)>,
    edit_first: usize,
    layer_first: usize,
    options: Option<horizon_client::options_ui::Page>,
}
thread_local! { static UI:RefCell<Motion>=RefCell::new(Motion::default()); }

// FrameGraph::draw runs after the debug text. Its panel starts at y=2,
// has three ten-unit lines plus four padding units, then a two-unit gap.
pub fn panel_bottom(game: &Game<'_>) -> i32 {
    use horizon_client::graphics::Overlay;
    match game.settings.horizon.overlay {
        Overlay::Off => 0,
        Overlay::Fps => 38,
        Overlay::Graph => 80,
    }
}

pub fn top_corners(game: &Game<'_>) -> [f32; 2] {
    let [left, right] = sodium_options::armor::corners();
    let mut right = right.max(panel_bottom(game)) as f32;
    let effect_bottom = if game.pvp_effects_shown() {
        0
    } else {
        game.potions
            .effects
            .list
            .iter()
            .filter(|e| e.show_icon)
            .map(|e| {
                if horizon_client_core::potions::effect(e.id).is_some_and(|d| {
                    d.category == horizon_client_core::potions::Category::Beneficial
                }) {
                    26
                } else {
                    52
                }
            })
            .max()
            .unwrap_or(0)
    };
    if effect_bottom != 0 {
        right = right.max(sodium_options::armor::layer_offset("minecraft:effects") + effect_bottom as f32);
    }
    [left as f32, right]
}

// Move just this layer, including any effect duration bars it drew.
pub fn hud_layer(layer: &str, draw: &mut HudBatch, before: bool) {
    let dy = match layer {
        "minecraft:selected_item_name" | "minecraft:overlay_message" =>
            -sodium_options::mount_hud::text_lift(),
        "minecraft:effects" | "minecraft:boss_overlay" | "minecraft:subtitle_overlay" =>
            sodium_options::armor::layer_offset(layer),
        _ => return,
    };
    if dy == 0. { return; }
    UI.with_borrow_mut(|ui| {
        if before {
            ui.layer_first = draw.vertices.len();
        } else if let Some(batch) = draw.vertices.get_mut(ui.layer_first..) {
            for v in batch { v.pos[1] += dy; }
        }
    });
}

fn fade(v: &mut HudVertex, alpha: f32) {
    if alpha < 1.0 {
        let a = ((v.color >> 24) as f32 * alpha.max(0.)).round() as u32;
        v.color = (v.color & 0x00ffffff) | (a << 24);
    }
}
fn out_back(t: f32) -> f32 {
    if enabled("ease") && !enabled("ease_bounce") {
        return out_cubic(t);
    }
    let r = t.clamp(0., 1.) - 1.;
    1. + 2.70158 * r * r * r + 1.70158 * r * r
}
fn out_cubic(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}

pub fn begin(game: &Game<'_>, draw: &HudBatch, id: &str, slots: usize) {
    if !enabled("ease") {
        return;
    }
    let page = (id == "options").then(|| game.ui.options.page());
    UI.with_borrow_mut(|ui| {
        let now = Instant::now();
        if ui.view != id
            || ui.options != page
            || ui
                .last_seen
                .is_none_or(|t| now.duration_since(t).as_millis() > 250)
        {
            ui.view.clear();
            ui.view.push_str(id);
            ui.options = page;
            ui.start = Some(now);
        }
        ui.last_seen = Some(now);
        ui.first = draw.vertices.len();
        ui.container = slots > 0 || matches!(id, "inventory" | "creative_inventory" | "container");
    })
}

pub fn finish(draw: &mut HudBatch) {
    if !enabled("ease") {
        return;
    }
    UI.with_borrow_mut(|ui| {
        let Some(start) = ui.start else { return };
        let ms = start.elapsed().as_secs_f32() * 10. * number("ease_speed") as f32;
        if ms >= 1050. {
            ui.start = None;
            return;
        }
        if matches!(ui.view.as_str(), "chat" | "playing" | "sleeping") {
            return;
        }
        let (w, h) = (draw.width.max(1.), draw.height.max(1.));
        let stagger = if enabled("ease_stagger") { 243. } else { 0. };
        let travel = number("ease_distance") as f32 / 100.;
        let fading = enabled("ease_fade");
        let list = matches!(
            ui.view.as_str(),
            "multiplayer" | "select_world" | "world_selection" | "resource_packs" | "language"
        ) || matches!(ui.options, Some(horizon_client::options_ui::Page::Mods));
        let logo = ui.view == "title" && enabled("ease_logo");
        if (ui.container && !enabled("ease_containers")) || (list && !enabled("ease_lists")) {
            return;
        }
        let Some(verts) = draw.vertices.get_mut(ui.first..) else {
            return;
        };
        // A glyph and its shadow must use the same progress. Quantize their centre to a row.
        for q in verts.chunks_mut(6) {
            let mut lo = [f32::MAX; 2];
            let mut hi = [f32::MIN; 2];
            for v in q.iter() {
                for axis in 0..2 {
                    lo[axis] = lo[axis].min(v.pos[axis]);
                    hi[axis] = hi[axis].max(v.pos[axis]);
                }
            }
            let (x, y) = ((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5);
            let width = hi[0] - lo[0];
            let height = hi[1] - lo[1];
            let row = (y / 12.).round() * 12.;
            let (offset, scale, opacity) = if width >= w - 1. && height >= h - 1. {
                (0., 1., out_cubic(ms / 300.))
            } else if ui.container {
                let k = out_cubic(ms / 250.);
                (20. * (1. - k), 1., k)
            } else if logo && (15.0..=53.).contains(&y) && (x - w / 2.).abs() < 141. {
                let k = out_back((ms - ((x - w / 2. + 137.) / 30.).floor().max(0.) * 60.) / 400.);
                (10. * (1. - k), 0.8 + 0.2 * k, k)
            } else if logo && (53.0..=69.).contains(&y) && width >= 80. {
                let k = 1. - (1. - (ms / 400.).min(1.)).powi(2);
                (5. * (1. - k), 0.9 + 0.1 * k, k)
            } else if list && y > 55. && y < h - 30. {
                let k = out_cubic((ms - stagger * row / h) / 350.);
                (15. * (1. - k), 1., k)
            } else if y < 23. && width < 15. {
                (0., 1., (ms / 300.).min(1.))
            } else {
                let k = out_back((ms - stagger * (1. - row / h).clamp(0., 1.)) / 400.);
                (15. * (1. - k), 1., k)
            };
            for v in q {
                v.pos[0] = x + (v.pos[0] - x) * scale;
                v.pos[1] = y + (v.pos[1] - y) * scale + offset * travel;
                if fading {
                    fade(v, opacity);
                }
            }
        }
    })
}

pub fn message_begin(game: &mut Game<'_>, batch: &HudBatch) {
    // Chat::add_lines clamps against the length before insertion. At the
    // oldest page that loses exactly one row. Restore the anchor once.
    if sodium_options::features::READING_OLDEST.replace(false)
        && game.screen == Screen::Chat
        && enabled("more_chat_history")
        && UI.with_borrow(|ui| ui.chat_count < game.ui.chat.received)
    {
        game.ui.chat.scroll_by(1, true);
    }
    if enabled("message_motion") {
        game.ui.chat.smooth = false;
    }
    if enabled("hide_indicator") {
        game.ui.chat.hide_indicator = true;
    }
    UI.with_borrow_mut(|ui| {
        ui.chat_first = batch.vertices.len();
        ui.chat_top = None;
        let chat = &game.ui.chat;
        let pending = chat.received.saturating_sub(ui.chat_count);
        ui.chat_count = chat.received;
        if (!enabled("message_motion") && !enabled("message_fade"))
            || sodium_options::features::READING_HISTORY.get()
        {
            ui.arrivals.clear();
        } else if pending > 0 {
            let height = batch.height as i32;
            let scale = chat.options.scale as f64;
            let bottom = ((height - 40) as f64 / scale).floor();
            let line = chat.options.line_height() as f64;
            let page = chat.lines_per_page(true);
            let rows = sodium_options::features::arriving_rows(pending, page, |row| {
                let y = (bottom - (row as f64 + 0.5) * line) * scale;
                chat.message_at(height, 4. * scale, y)
            });
            let now = Instant::now();
            for _ in 0..rows {
                ui.arrivals.push_front((now, 0.));
            }
            ui.arrivals.truncate(page);
        }
    })
}
pub fn chat_top() -> Option<f32> {
    UI.with_borrow(|ui| ui.chat_top)
}

pub fn message_end(game: &Game<'_>, batch: &mut HudBatch) {
    // Keep only passive chat above the mount rows and dismount prompt.
    // Focused chat must stay aligned with Horizon's link and hover targets.
    let lift = if game.screen == crate::game::Screen::Playing {
        sodium_options::mount_hud::text_lift()
    } else {
        0.
    };
    let shift = if lift > 0. { lift + 36. } else { 0. };
    let bottom = batch.height - 40. - shift;
    let mut chat_scale = 1.;
    if shift > 0. {
        UI.with_borrow(|ui| {
            if let Some(verts) = batch.vertices.get_mut(ui.chat_first..) {
                let mut top = bottom;
                for v in verts {
                    v.pos[1] -= shift;
                    top = top.min(v.pos[1]);
                }
                // At large GUI scales a full chat can reach the minimap.
                let available = bottom - (batch.height / 3.).ceil();
                if enabled("xaero_minimap") && bottom - top > available && available > 0. {
                    chat_scale = available / (bottom - top);
                    batch.scale_since(ui.chat_first, 0., bottom, chat_scale, chat_scale);
                }
            }
        });
    }
    // F3 and advancement cards follow chat. Measure just the lines painted this frame.
    if (game.debug && enabled("better_f3"))
        || (enabled("fancy_toasts") && game.toast_slots_used() != 0)
    {
        UI.with_borrow_mut(|ui| {
            ui.chat_top = batch.vertices.get(ui.chat_first..)
                .and_then(|vs| vs.iter().map(|v| v.pos[1]).reduce(f32::min));
        });
    }
    if !enabled("message_motion") && !enabled("message_fade") {
        return;
    }
    UI.with_borrow_mut(|ui| {
        if ui.arrivals.is_empty() { return; }
        let now = Instant::now();
        let factor = 1000. / number("chat_time") as f32;
        let age = |at| now.duration_since(at).as_secs_f32() * factor;
        while ui.arrivals.back().is_some_and(|&(at, _)| age(at) >= 1.) {
            ui.arrivals.pop_back();
        }
        let Some(&(at, _)) = ui.arrivals.front() else { return };
        let t = age(at);
        let size = game.ui.chat.options.line_height() as f32 * game.ui.chat.options.scale as f32 * chat_scale;
        let opacity = enabled("message_fade");
        for (at, alpha) in &mut ui.arrivals {
            *alpha = if opacity { (age(*at) * std::f32::consts::FRAC_PI_2).sin() } else { 1. };
        }
        let axis = number("chat_axis");
        let by = if enabled("message_motion") {
            size * number("chat_slide") as f32 / 100. * (1. - t)
        } else {
            0.
        };
        if let Some(verts) = batch.vertices.get_mut(ui.chat_first..) {
            for q in verts.chunks_mut(6) {
                let edge = q.iter().fold(f32::NEG_INFINITY, |b, v| b.max(v.pos[1]));
                let row = ((bottom - edge + 0.5) / size) as usize;
                let arrival = ui.arrivals.get(row);
                let new = arrival.is_some_and(|&(stamp, _)| stamp == at);
                for v in q {
                    match axis {
                        0 => v.pos[1] += by,
                        2 => v.pos[1] -= by,
                        1 if new => v.pos[0] -= by,
                        3 if new => v.pos[0] += by,
                        _ => {}
                    }
                    if let Some(&(_, alpha)) = arrival {
                        fade(v, alpha);
                    }
                }
            }
        }
    })
}
pub fn input_begin(batch: &HudBatch) {
    UI.with_borrow_mut(|ui| ui.edit_first = batch.vertices.len());
}
pub fn input_end(game: &Game<'_>, batch: &mut HudBatch) {
    if !enabled("input_motion") {
        return;
    }
    let Some(open) = game.ui.chat_opened else {
        return;
    };
    let t = open.elapsed().as_secs_f32() * 1000. / number("chat_field_time") as f32;
    if t >= 1. {
        return;
    }
    let dy = (1. - out_back(t)) * number("chat_field_travel") as f32 * batch.height * batch.scale
        / 1080.;
    UI.with_borrow(|ui| {
        if let Some(verts) = batch.vertices.get_mut(ui.edit_first..) {
            for v in verts {
                v.pos[1] += dy;
            }
        }
    });
}

use super::Screen;
use horizon_client::options_ui::Page;
use sodium_options::features::ScrollMotion;

#[derive(Clone, Copy, PartialEq)]
enum List {
    Options(Page),
    Worlds,
    Servers,
    Stats,
    Social,
    Links,
}
impl List {
    fn current(game: &Game<'_>) -> Option<Self> {
        if game.dragging || game.prompt_open() || game.active_editor_overlay().is_some() {
            return None;
        }
        match game.screen {
            Screen::Options => {
                let page = game.ui.options.page();
                match page {
                    Page::Video | Page::Graphics | Page::Main | Page::Mods | Page::ShaderPacks => {
                        None
                    }
                    Page::Packs
                    | Page::KeyBinds
                    | Page::Language
                    | Page::PadBinds
                    | Page::ModBrowser => Some(Self::Options(page)),
                    _ if !game.settings.extras.wheel_cycles_settings => Some(Self::Options(page)),
                    _ => None,
                }
            }
            Screen::Stats => Some(Self::Stats),
            Screen::Social => Some(Self::Social),
            Screen::ServerLinks => Some(Self::Links),
            _ if game.title_input_active() => match &game.title.as_ref()?.mode {
                horizon_client::title::Mode::Select { .. } => Some(Self::Worlds),
                horizon_client::title::Mode::Multiplayer(_) => Some(Self::Servers),
                _ => None,
            },
            _ => None,
        }
    }
    fn step(self) -> f64 {
        match self {
            Self::Links => 10.,
            Self::Worlds | Self::Servers => 18.,
            Self::Stats => 9.,
            _ => 18.,
        }
    }
}
thread_local! {
    static WHEEL:RefCell<Option<(List,(f32,f32),ScrollMotion)>>=const{RefCell::new(None)};
}
pub fn wheel(game: &Game<'_>, delta: f64, cancel: &mut bool) {
    if *cancel
        || !enabled("scroll")
        || !delta.is_finite()
        || game.pad_stick_scroll()
        || game.has_control_down()
    {
        return;
    }
    let Some(list) = List::current(game) else {
        return;
    };
    if delta.abs() * list.step() < 0.8 {
        return;
    }
    WHEEL.with_borrow_mut(|cell| {
        let pos = game.cursor.input();
        let view = cell.get_or_insert_with(|| (list, pos, ScrollMotion::default()));
        if view.0 != list {
            view.0 = list;
            view.2 = ScrollMotion::default();
        }
        view.1 = pos;
        view.2.wheel(delta * list.step());
        *cancel = true;
    });
}
pub fn move_list(game: &mut Game<'_>) {
    WHEEL.with_borrow_mut(|cell| {
        let Some((list, cursor, motion)) = *cell else {
            return;
        };
        if !enabled("scroll") || List::current(game) != Some(list) {
            *cell = None;
            return;
        }
        let mut motion = motion;
        let Some(delta) = motion.next_delta() else {
            *cell = None;
            return;
        };
        *cell = Some((list, cursor, motion));
        let amount = (delta / list.step()) as f32;
        let size = game.gui_size();
        match list {
            List::Options(_) => game
                .ui
                .options
                .scroll_at(&game.settings, size, cursor, amount),
            List::Stats => game.stats_scroll(amount),
            List::Social => game.social_scroll(amount),
            List::Links => game.server_links_scroll(amount),
            List::Worlds | List::Servers => {
                if let Some(title) = &mut game.title {
                    title.scroll_worlds(amount, cursor, size);
                }
            }
        }
    });
}

// Only translate the stock selection sprite, after Horizon has processed input
// and drawn the inventory, stack counts, selected item and attack indicator.
pub fn hotbar(game: &Game<'_>, batch: &mut HudBatch) {
    sodium_options::armor::begin_hud(panel_bottom(game));
    thread_local! {
        static LAST:std::cell::Cell<Option<(f32,Instant)>>=const{std::cell::Cell::new(None)};
    }
    if !enabled("smooth_hotbar") || game.spectator() {
        LAST.set(None);
        return;
    }
    let Some([left, top]) = batch.stock_hotbar_origin else {
        return;
    };
    let target = game.selected as f32 * 20.;
    let now = Instant::now();
    let pos = match LAST.get() {
        Some((x, _)) if !enabled("hotbar_wrap") && (target - x).abs() > 140. => target,
        Some((x, last)) => {
            sodium_options::features::hotbar_step(x, target, now.duration_since(last).as_secs_f32())
        }
        None => target,
    };
    LAST.set(Some((pos, now)));
    let dx = pos.round() - target;
    if dx == 0. {
        return;
    }
    let x = left - 1. + target;
    let y = top - 1.;
    // Anchor both corners. A pack or another mod may have removed the outline.
    if let Some(quad) = batch
        .vertices
        .chunks_exact_mut(6)
        .rev()
        .find(|q| q[0].pos == [x, y] && q[2].pos == [x + 24., y + 23.])
    {
        for v in quad {
            v.pos[0] += dx;
        }
    }
}

std::thread_local! {pub static TOAST_START: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };}
