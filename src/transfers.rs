use super::{Game, ItemStack};
use horizon_client::hud::HudBatch;
use sodium_options::features::enabled;
use std::{cell::RefCell, time::Instant};

#[derive(Clone)]
struct Tile {
    slot: i32,
    pos: [f32; 2],
    stack: ItemStack,
    vertices: std::ops::Range<usize>,
}
impl Tile {
    fn matches(&self, other: &Tile) -> bool {
        self.stack.item == other.stack.item
            && self.stack.damage == other.stack.damage
            && self.stack.same_extra(&other.stack)
    }
}
struct Transfer {
    from: [f32; 2],
    start: Instant,
    amount: u32,
    to: i32,
    item: std::sync::Arc<str>,
}
#[derive(Default)]
struct Moves {
    prev: Vec<Tile>,
    current: Vec<Tile>,
    active: Vec<Transfer>,
    last: Option<Instant>,
    id: String,
    recording: bool,
    waiting: Option<Tile>,
}
thread_local! {static MOVES:RefCell<Moves>=RefCell::new(Moves::default());}

pub fn start(id: &str, slots: usize) {
    MOVES.with_borrow_mut(|m| {
        let previous = m.last.replace(Instant::now());
        m.recording = enabled("swapping")
            && enabled(match id {
                "inventory" => "swap_inventory",
                "creative_inventory" => "swap_creative",
                _ => "swap_container",
            })
            && (slots > 0 || matches!(id, "inventory" | "creative_inventory" | "container"));
        if !m.recording || m.id != id || previous.is_none_or(|t| t.elapsed().as_millis() > 300) {
            m.prev.clear();
            m.active.clear();
            m.id.clear();
            m.id.push_str(id);
        }
        m.waiting = None;
        m.current.clear();
    })
}
pub fn capture(batch: &HudBatch, stack: &ItemStack, slot: i32, carried: bool, x: f32, y: f32) {
    MOVES.with_borrow_mut(|m| {
        if !m.recording || (slot < 0 && !carried) {
            return;
        }
        let idx = batch.vertices.len();
        m.waiting = Some(Tile {
            slot: if carried { -1 } else { slot },
            pos: [x, y],
            stack: stack.clone(),
            vertices: idx..idx,
        });
    })
}
pub fn captured(batch: &HudBatch, x: f32, y: f32) {
    MOVES.with_borrow_mut(|m| {
        if let Some(mut t) = m.waiting.take()
            && t.pos == [x, y]
        {
            t.vertices.end = batch.vertices.len();
            m.current.push(t);
        }
    })
}

impl Moves {
    fn changes(&mut self, now: Instant) {
        if self.prev.is_empty() {
            return;
        }
        // Only match deltas after inventory contents actually changed.
        if self.prev.len() == self.current.len()
            && self
                .prev
                .iter()
                .zip(&self.current)
                .all(|(a, b)| a.slot == b.slot && a.stack.count == b.stack.count && a.matches(b))
        {
            return;
        }
        let mut lost = Vec::new();
        for a in &self.prev {
            let new = self
                .current
                .iter()
                .find(|b| a.slot == b.slot && a.matches(b))
                .map_or(0, |b| b.stack.count);
            if new < a.stack.count {
                lost.push((a, a.stack.count - new));
            }
        }
        for b in &self.current {
            let old = self
                .prev
                .iter()
                .find(|a| a.slot == b.slot && b.matches(a))
                .map_or(0, |a| a.stack.count);
            let mut received = b.stack.count.saturating_sub(old);
            if received == 0 {
                continue;
            }
            for (a, remaining) in &mut lost {
                if *remaining == 0 || a.slot == b.slot || !b.matches(a) {
                    continue;
                }
                let n = received.min(*remaining);
                *remaining -= n;
                received -= n;
                self.active.retain(|mv| mv.to != b.slot);
                self.active.push(Transfer {
                    from: a.pos,
                    start: now,
                    amount: n,
                    to: b.slot,
                    item: b.stack.item.clone(),
                });
                if received == 0 {
                    break;
                }
            }
        }
    }
    fn apply(&mut self, game: &Game<'_>, batch: &mut HudBatch) {
        if !self.recording {
            return;
        }
        self.recording = false;
        let now = Instant::now();
        self.changes(now);
        let duration = sodium_options::features::number("swap_time") as f32;
        let curve = sodium_options::features::number("swap_curve");
        self.active.retain(|mv| {
            let progress = now.duration_since(mv.start).as_secs_f32() * 1000. / duration;
            if progress >= 1. {
                return false;
            }
            let Some(tile) = self
                .current
                .iter()
                .find(|b| b.slot == mv.to && b.stack.item == mv.item)
            else {
                return false;
            };
            let Some(vs) = batch.vertices.get_mut(tile.vertices.clone()) else {
                return false;
            };
            if mv.amount < tile.stack.count && !enabled("swap_partial") {
                return false;
            }
            let progress = match curve {
                1 => 1. - (1. - progress).powi(3),
                2 => progress * progress * (3. - 2. * progress),
                3 => sodium_options::swap_curve::progress(progress),
                _ => progress,
            };
            let [x, y] = tile.pos;
            let dx = (mv.from[0] - x) * (1. - progress);
            let dy = (mv.from[1] - y) * (1. - progress);
            if mv.amount >= tile.stack.count {
                for v in vs {
                    v.pos[0] += dx;
                    v.pos[1] += dy;
                }
            } else {
                for v in vs {
                    v.color &= 0x00ffffff;
                }
                let mut part = tile.stack.clone();
                for (px, py, count) in [
                    (x, y, tile.stack.count - mv.amount),
                    (x + dx, y + dy, mv.amount),
                ] {
                    part.count = count;
                    game.draw_item_model(batch, &part, px, py);
                    game.paint_item_decorations(batch, &part, px, py, None);
                }
            }
            true
        });
        std::mem::swap(&mut self.current, &mut self.prev);
    }
}
pub fn finish(game: &Game<'_>, batch: &mut HudBatch) {
    MOVES.with_borrow_mut(|m| m.apply(game, batch));
}
