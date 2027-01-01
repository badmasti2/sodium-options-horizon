use crate::features::{enabled, number};
use mod_api::{
    ClientHost, ContainerMouseInput, ContainerMouseInputPreEvent, Flow, ItemStack, MenuClick,
    MenuRef, MenuSlotBacking,
    MouseButton::{self, Left, Right},
};
use std::cell::Cell;

#[derive(Default)]
struct Gesture {
    menu: Option<MenuRef>,
    button: Option<i32>,
    last: Option<usize>,
    start: Option<usize>,
    replaced: bool,
    wheel: f64,
    loot: Option<([f32; 2], Vec<usize>)>,
}
thread_local! {static GESTURE: Cell<Gesture> = Cell::default();}

fn pickup(slot: usize, button: MouseButton) -> MenuClick {
    MenuClick::Pickup {
        slot: Some(slot),
        button,
    }
}
fn steps(remainder: &mut f64, delta: f64) -> i32 {
    if !delta.is_finite() || delta == 0. {
        return 0;
    }
    if delta.signum() != remainder.signum() {
        *remainder = 0.;
    }
    *remainder += delta;
    let ticks = remainder.trunc().clamp(-64., 64.) as i32;
    *remainder = remainder.fract();
    ticks
}

// A player inventory scrolls between the hotbar and the main grid. With another
// container open, both of those belong to the player side.
fn side(player_menu: bool, backing: Option<MenuSlotBacking>) -> Option<bool> {
    match backing {
        Some(MenuSlotBacking::Player(i)) if i < 36 => Some(!player_menu || i < 9),
        Some(MenuSlotBacking::Player(_)) => None,
        _ => Some(false),
    }
}

// Mouse Tweaks counts the opposite inventory's slots, so a split or
// nonstandard layout can choose a direction without a hard-coded Y cutoff.
fn other_above(h: &dyn ClientHost, m: MenuRef, slot: usize) -> bool {
    let Some(boxes) = m.slot_boxes(h) else {
        return false;
    };
    let Some(Some([_, y, _, _])) = boxes.get(slot) else {
        return false;
    };
    let player = matches!(m.slot_backing(h, 0), Some(MenuSlotBacking::CraftResult));
    let Some(ours) = side(player, m.slot_backing(h, slot)) else {
        return false;
    };
    let mut balance = 0;
    for (i, rect) in boxes.iter().enumerate() {
        if let Some([_, top, _, _]) = rect
            && side(player, m.slot_backing(h, i)) == Some(!ours)
        {
            balance += if top < y { 1 } else { -1 };
        }
    }
    balance > 0
}

fn wheel_units(remainder: &mut f64, delta: f64, one: bool, count: i32) -> i32 {
    if !delta.is_finite() || delta == 0. {
        return 0;
    }
    if one {
        *remainder = 0.;
        delta.signum() as i32
    } else {
        (steps(remainder, delta) * count).clamp(-64, 64)
    }
}

fn room(h: &dyn ClientHost, m: MenuRef, slot: usize, stack: &ItemStack) -> Option<u32> {
    let limit = m.slot_holds(h, slot, stack)?;
    match m.slot(h, slot)? {
        None => Some(limit),
        Some(s) if s.is_stackable_with(stack) => Some(limit.saturating_sub(s.count())),
        _ => None,
    }
}

fn wheel(h: &mut dyn ClientHost, m: MenuRef, slot: usize, ticks: i32) {
    if ticks == 0 || !matches!(m.carried(h), Some(None)) {
        return;
    }
    let Some(item) = m.slot(h, slot).flatten() else {
        return;
    };
    let count = ticks.unsigned_abs();
    if ticks < 0 {
        if m.slot_gives(h, slot) != Some(true) {
            return;
        }
        let Some(destinations) = m.quick_move_landing(h, slot) else {
            return;
        };
        let result = m.slot_holds(h, slot, &item) == Some(0);
        if result && !enabled("wheel_output") {
            return;
        }
        let mut remaining = if result {
            item.count()
        } else {
            count.min(item.count())
        };
        let mut ops = vec![pickup(slot, Left)];
        for to in destinations {
            if to == slot {
                continue;
            }
            let n = remaining.min(room(h, m, to, &item).unwrap_or(0));
            if n == 0 {
                continue;
            }
            if n == item.count() {
                ops.push(pickup(to, Left));
            } else {
                ops.extend((0..n).map(|_| pickup(to, Right)));
            }
            remaining -= n;
            if remaining == 0 {
                break;
            }
        }
        if ops.len() == 1 || (result && remaining != 0) {
            return;
        }
        if remaining > 0 || (!result && count < item.count()) {
            ops.push(pickup(slot, Left));
        }
        m.click(h, &ops);
    } else {
        let mut remaining = count.min(room(h, m, slot, &item).unwrap_or(0));
        if remaining == 0 {
            return;
        }
        // Container IDs are server-only. The client exposes the player crafting result.
        let player_menu = matches!(m.slot_backing(h, 0), Some(MenuSlotBacking::CraftResult));
        let Some(ours) = side(player_menu, m.slot_backing(h, slot)) else {
            return;
        };
        let mut ops = Vec::new();
        let slots = m.slot_count(h).unwrap_or_default();
        let last_first = number("wheel_order") == 1;
        for i in 0..slots {
            let from = if last_first { slots - 1 - i } else { i };
            if side(player_menu, m.slot_backing(h, from)) != Some(!ours) {
                continue;
            }
            let Some(stack) = m.slot(h, from).flatten() else {
                continue;
            };
            if !stack.is_stackable_with(&item) || m.slot_gives(h, from) != Some(true) {
                continue;
            }
            let n = remaining.min(stack.count());
            if n < stack.count() && m.slot_holds(h, from, &stack).unwrap_or(0) == 0 {
                continue;
            }
            ops.push(pickup(from, Left));
            if n == stack.count() {
                ops.push(pickup(slot, Left));
            } else {
                ops.extend((0..n).map(|_| pickup(slot, Right)));
                ops.push(pickup(from, Left));
            }
            remaining -= n;
            if remaining == 0 {
                break;
            }
        }
        if !ops.is_empty() {
            m.click(h, &ops);
        }
    }
}

fn place_one(h: &mut dyn ClientHost, m: MenuRef, slot: usize) {
    if let Some(stack) = m.carried(h).flatten()
        && room(h, m, slot, &stack).unwrap_or(0) > 0
    {
        m.click(h, &[pickup(slot, Right)]);
    }
}

fn collect(h: &mut dyn ClientHost, m: MenuRef, slot: usize, shift: bool) -> bool {
    let Some(stack) = m.slot(h, slot).flatten() else {
        return false;
    };
    if m.slot_gives(h, slot) != Some(true) {
        return false;
    }
    match m.carried(h) {
        Some(None) if shift && enabled("mouse_shift") => {
            m.click(h, &[MenuClick::QuickMove { slot }])
        }
        Some(Some(cursor)) if enabled("mouse_collect") && cursor.is_stackable_with(&stack) => {
            if shift {
                return m.click(h, &[MenuClick::QuickMove { slot }]);
            }
            let total = cursor.count().saturating_add(stack.count());
            if total > m.stack_limit(h, &cursor).unwrap_or(0) {
                return false;
            }
            match m.slot_holds(h, slot, &cursor) {
                Some(0) => m.click(h, &[pickup(slot, Left)]),
                Some(max) if total <= max => m.click(h, &[pickup(slot, Left), pickup(slot, Left)]),
                _ => false,
            }
        }
        _ => false,
    }
}

// Mouse samples can skip entire slots. Clip the swept segment against each visible slot.
fn entry(from: [f32; 2], to: [f32; 2], rect: [f32; 4]) -> Option<f32> {
    let (mut begin, mut end) = (0.0_f32, 1.0_f32);
    for i in 0..2 {
        let d = to[i] - from[i];
        let lo = rect[i] - from[i];
        let hi = lo + rect[i + 2];
        if d == 0.0 {
            if lo > 0.0 || hi <= 0.0 {
                return None;
            }
        } else {
            begin = begin.max((lo / d).min(hi / d));
            end = end.min((lo / d).max(hi / d));
        }
    }
    (begin < end).then_some(begin)
}

fn shift_held(h: &dyn ClientHost, modifiers: u32) -> bool {
    modifiers & 1 != 0
        || h.is_key_down("key.keyboard.left.shift")
        || h.is_key_down("key.keyboard.right.shift")
}

impl Gesture {
    fn sweep(
        &mut self,
        h: &mut dyn ClientHost,
        m: MenuRef,
        slot: Option<usize>,
        shifted: bool,
    ) -> bool {
        if let Some((pos, seen)) = &mut self.loot {
            let to = h.cursor();
            let from = std::mem::replace(pos, to);
            self.last = slot;
            if !shifted || !matches!(m.carried(h), Some(None)) {
                return self.replaced;
            }
            if from == to {
                return self.replaced;
            }
            let mut hits = Vec::new();
            if let Some(boxes) = m.slot_boxes(h) {
                for (i, rect) in boxes.into_iter().enumerate() {
                    if let Some(t) = rect.and_then(|r| entry(from, to, r)) {
                        hits.push((t, i));
                    }
                }
                hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            let player = matches!(m.slot_backing(h, 0), Some(MenuSlotBacking::CraftResult));
            let source = side(player, m.slot_backing(h, seen[0]));
            for i in hits.into_iter().map(|(_, i)| i).chain(slot) {
                if !seen.contains(&i)
                    && source.is_some()
                    && side(player, m.slot_backing(h, i)) == source
                {
                    seen.push(i);
                    self.replaced |= collect(h, m, i, true);
                }
            }
            return self.replaced;
        }
        self.replaced
    }
    fn input(&mut self, h: &mut dyn ClientHost, event: &ContainerMouseInputPreEvent) -> bool {
        let m = event.menu;
        if self.menu != Some(m) {
            *self = Self {
                menu: Some(m),
                ..Self::default()
            };
        }
        let slot = m.hovered_slot(h);
        match event.input {
            ContainerMouseInput::Scroll([_, delta]) if enabled("mouse_wheel") => {
                let Some(i) = slot else { return false };
                // Preserve normal bundle navigation and any in-progress clicks.
                if self.button.is_some() || m.carried(h).flatten().is_some() {
                    return false;
                }
                if (enabled("wheel_shift") && !shift_held(h, event.modifiers))
                    || !delta.is_finite()
                    || delta == 0.
                {
                    return false;
                }
                let flip =
                    enabled("wheel_invert") ^ (enabled("wheel_position") && other_above(h, m, i));
                if !enabled(if (delta < 0.) ^ flip {
                    "wheel_push"
                } else {
                    "wheel_pull"
                }) {
                    return false;
                }
                // Accumulate physical wheel events before choosing the transfer
                // direction. An incomplete gesture must not also scroll the menu.
                let ticks = wheel_units(
                    &mut self.wheel,
                    delta,
                    number("wheel_scale") == 1,
                    number("wheel_count"),
                );
                wheel(h, m, i, if flip { -ticks } else { ticks });
                true
            }
            ContainerMouseInput::Button {
                button,
                pressed: true,
            } => {
                self.button = match (button, m.carried(h)) {
                    (0, Some(None)) if enabled("mouse_collect") || enabled("mouse_shift") => {
                        Some(0)
                    }
                    (1, Some(Some(_))) if enabled("mouse_place") && slot.is_some() => Some(1),
                    _ => None,
                };
                self.loot = if self.button == Some(0)
                    && shift_held(h, event.modifiers)
                    && enabled("mouse_shift")
                {
                    slot.map(|i| (h.cursor(), vec![i]))
                } else {
                    None
                };
                self.start = slot;
                self.last = slot;
                self.replaced = false;
                false
            }
            ContainerMouseInput::Button {
                button,
                pressed: false,
            } if self.button == Some(button) => {
                // A coalesced mouse move may only become visible on release.
                if self.loot.is_some() {
                    let shift = shift_held(h, event.modifiers);
                    self.sweep(h, m, slot, shift);
                }
                self.button = None;
                self.loot = None;
                std::mem::take(&mut self.replaced)
            }
            ContainerMouseInput::Drag { button, .. } if self.button == Some(button) => {
                if self.loot.is_some() {
                    let shift = shift_held(h, event.modifiers);
                    return self.sweep(h, m, slot, shift);
                }
                if self.last == slot {
                    return self.replaced;
                }
                self.last = slot;
                if button == 1 {
                    if !self.replaced {
                        // Let single clicks go to Horizon. Take over only when
                        // the drag actually leaves its original slot.
                        m.cancel_quick_craft(h);
                        if let Some(first) = self.start {
                            place_one(h, m, first);
                        }
                        self.replaced = true;
                    }
                    if let Some(i) = slot {
                        place_one(h, m, i);
                    }
                } else if let Some(i) = slot {
                    self.replaced |= collect(h, m, i, event.modifiers & 1 != 0);
                }
                self.replaced
            }
            _ => false,
        }
    }
}
// Physical mouse motion can be coalesced between button events. Continue the
// active sweep from the screen pointer, even without a drag callback.
pub fn tick(h: &mut dyn ClientHost) {
    GESTURE.with(|cell| {
        let mut state = cell.take();
        if state.loot.is_some()
            && let Some(menu) = state.menu
        {
            if !h.is_key_down("key.mouse.left")
                || !enabled("mouse_shift")
                || h.screen_menu() != Some(menu)
            {
                state = Gesture::default();
            } else if shift_held(h, 0) {
                let slot = menu.hovered_slot(h);
                state.sweep(h, menu, slot, true);
            }
        }
        cell.set(state);
    });
}

pub fn handle(h: &mut dyn ClientHost, event: &ContainerMouseInputPreEvent) -> Flow {
    if !enabled("mouse_tweaks") {
        GESTURE.set(Gesture::default());
        return Flow::Continue;
    }
    GESTURE.with(|cell| {
        let mut state = cell.take();
        let replaced = state.input(h, event);
        cell.set(state);
        if replaced {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_loot_crosses_slots_in_both_directions() {
        let rect = [18., 0., 16., 16.];
        assert!(entry([8., 8.], [80., 8.], rect).is_some());
        assert!(entry([80., 8.], [8., 8.], rect).is_some());
        assert!(entry([26., -8.], [26., 28.], rect).is_some());
        assert!(entry([8., 26.], [80., 26.], rect).is_none());
        assert!(entry([8., 8.], [16., 8.], rect).is_none());
    }
    #[test]
    fn java_wheel_scaling_separates_physical_events_from_item_count() {
        let mut f = 0.;
        assert_eq!(wheel_units(&mut f, 0.2, false, 2), 0);
        assert_eq!(wheel_units(&mut f, 0.2, true, 8), 1);
        assert_eq!(f, 0.);
        assert_eq!(wheel_units(&mut f, -7., true, 8), -1);
        assert_eq!(wheel_units(&mut f, 3., false, 2), 6);
        assert_eq!(wheel_units(&mut f, 0., true, 1), 0);
        assert_eq!(wheel_units(&mut f, f64::NAN, true, 1), 0);
    }
    #[test]
    fn fractional_wheel_and_inventory_sides() {
        let mut f = 0.;
        assert_eq!(steps(&mut f, 0.4), 0);
        assert_eq!(steps(&mut f, 0.7), 1);
        assert_eq!(steps(&mut f, -0.8), 0);
        assert_eq!(steps(&mut f, -0.3), -1);
        let a = Some(MenuSlotBacking::Player(3));
        let b = Some(MenuSlotBacking::Player(10));
        assert_ne!(side(true, a), side(true, b));
        assert_eq!(side(false, a), side(false, b));
        assert_ne!(side(false, None), side(false, b));
        assert_eq!(side(true, Some(MenuSlotBacking::Player(40))), None);
    }
}
