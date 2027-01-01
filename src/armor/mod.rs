//! Render uku's equipment strip in Horizon's hotbar pass, above the bar but
//! below dialogs. The game remains responsible for items and their decorations.
pub mod runtime;
use self::runtime::*;
use crate::features::{enabled, number};
use mod_api::{ClientHost, DrawContext, EquipmentSlot as Slot, ItemResource, ItemStack};
use std::cell::{Cell, RefCell};

fn settings() -> ArmorHudConfig {
    ArmorHudConfig {
        anchor: [
            Anchor::TopCenter,
            Anchor::Top,
            Anchor::VertCenter,
            Anchor::Bottom,
            Anchor::Hotbar,
        ][number("armor_anchor") as usize],
        side: if number("armor_side") == 0 {
            Side::Left
        } else {
            Side::Right
        },
        offset_x: number("armor_offset_x"),
        offset_y: number("armor_offset_y"),
        style: [
            Style::Hotbar,
            Style::RoundedCorners,
            Style::Rounded,
            Style::None,
        ][number("armor_style") as usize],
        orientation: if number("armor_vertical") == 0 {
            Orientation::Horizontal
        } else {
            Orientation::Vertical
        },
        widget_shown: [
            WidgetShown::Always,
            WidgetShown::IfAnyPresent,
            WidgetShown::NotEmpty,
            WidgetShown::DamagedPieces,
        ][number("armor_shown") as usize],
        offhand_slot_behavior: [
            OffhandSlotBehavior::AlwaysIgnore,
            OffhandSlotBehavior::Adhere,
            OffhandSlotBehavior::AlwaysLeaveSpace,
        ][number("armor_offhand_slot") as usize],
        durability_display: [
            DurabilityDisplay::Bar,
            DurabilityDisplay::Number,
            DurabilityDisplay::Percentage,
        ][number("armor_durability") as usize],
        main_hand_durability: enabled("armor_mainhand"),
        off_hand_durability: enabled("armor_offhand"),
        reversed: enabled("armor_reversed"),
        icons_shown: enabled("armor_icons"),
        warning_shown: enabled("armor_warnings"),
        play_break_sound: enabled("armor_break_sound"),
        min_durability_value: number("armor_min_durability"),
        min_durability_percentage: number("armor_min_percent") as f64 / 100.,
        warning_bob_intensity: number("armor_bob"),
        ..ArmorHudConfig::default()
    }
}

const SLOTS: [Slot; 6] = [
    Slot::Head,
    Slot::Chest,
    Slot::Legs,
    Slot::Feet,
    Slot::OffHand,
    Slot::MainHand,
];
const EMPTY: [&str; 4] = [
    "minecraft:container/slot/helmet",
    "minecraft:container/slot/chestplate",
    "minecraft:container/slot/leggings",
    "minecraft:container/slot/boots",
];

struct Piece {
    stack: ItemStack,
    max: i32,
    left: i32,
}

impl Piece {
    fn read(host: &dyn ClientHost, slot: Slot) -> Option<Self> {
        let stack = host.local_equipment(slot)?;
        let max = if ItemResource::of(&stack).damageable(host) {
            host.max_damage(stack.item()).unwrap_or(0) as i32
        } else {
            0
        };
        let left = (max - stack.damage() as i32).max(0);
        Some(Self { stack, max, left })
    }
    fn low(&self, cfg: &ArmorHudConfig) -> bool {
        self.max > 0
            && (self.left <= cfg.min_durability_value
                || self.left as f64 / self.max as f64 <= cfg.min_durability_percentage)
    }
}

struct Equipment {
    pieces: [Option<Piece>; 6],
    right: bool,
    selected: u8,
}
thread_local!(static ITEMS: RefCell<Option<Equipment>> = const {RefCell::new(None)});

// The hotbar pass precedes these three independent layers. Only one can
// share an anchor with the strip in any given frame.
thread_local! {
    static PUSH: Cell<(&'static str, i32)> = const { Cell::new(("", 0)) };
    static PANEL: Cell<i32> = const { Cell::new(0) };
    static CORNERS: Cell<[i32; 2]> = const { Cell::new([0; 2]) };
}

pub fn begin_hud(panel: i32) {
    PANEL.set(panel);
    CORNERS.set([0; 2]);
    PUSH.set(("", 0));
}

pub fn corners() -> [i32; 2] {
    CORNERS.get()
}

fn clearance(anchor: Anchor, side: Side, y: i32, height: i32) -> (&'static str, i32) {
    match (anchor, side) {
        (Anchor::TopCenter, _) => ("minecraft:boss_overlay", y + height),
        (Anchor::Top, Side::Right) => ("minecraft:effects", y + height),
        (Anchor::Bottom, Side::Right) => ("minecraft:subtitle_overlay", -(height - 25).max(0)),
        _ => ("", 0),
    }
}

pub fn layer_offset(layer: &str) -> f32 {
    let (target, shift) = PUSH.get();
    if shift != 0 && layer == target {
        shift as f32
    } else if layer == "minecraft:effects" && enabled("bar_hud") {
        PANEL.get() as f32
    } else {
        0.
    }
}

pub fn end_frame() {
    begin_hud(0);
}

pub fn clear() {
    end_frame();
    ITEMS.set(None);
}

pub fn tick(host: &dyn ClientHost) {
    if !enabled("armor_hud") {
        return clear();
    }
    let Some(player) = host.local_player() else {
        return clear();
    };
    if player.is_spectator(host).unwrap_or(false) {
        return clear();
    }
    let current = Equipment {
        pieces: SLOTS.map(|s| Piece::read(host, s)),
        right: !matches!(
            player.entity().main_arm(host),
            Some(mod_api::MainHand::Left)
        ),
        selected: host.local_selected_slot().unwrap_or(0).min(8),
    };
    // A newly loaded world, an item switch or a repair isn't wear.
    let cfg = settings();
    if cfg.play_break_sound && ITEMS.with_borrow(|last| last.as_ref().is_some_and(|old| {
        current.pieces.iter().zip(&old.pieces).enumerate().any(|(i,(a,b))| {
            if i==4 && !cfg.off_hand_durability || i==5 && (!cfg.main_hand_durability || old.selected != current.selected) {return false}
            matches!((a,b),(Some(a),Some(b)) if a.stack.item()==b.stack.item() && a.max==b.max && b.left>a.left && a.low(&cfg))
        })
    })) {
        let _=host.play_local_sound(&mod_api::SoundPlay::ui("sodium_options:armor_breaking"),0);
    }
    ITEMS.set(Some(current))
}

fn text(display: DurabilityDisplay, left: i32, max: i32) -> Option<String> {
    if max <= 0 {
        return None;
    }
    match display {
        DurabilityDisplay::Bar => None,
        DurabilityDisplay::Number => Some(left.to_string()),
        DurabilityDisplay::Percentage if left < max => {
            Some(format!("{}%", i64::from(left) * 100 / i64::from(max)))
        }
        _ => None,
    }
}

fn decorations(
    d: &mut dyn DrawContext,
    piece: &Piece,
    cfg: &ArmorHudConfig,
    x: f32,
    y: f32,
    ticks: i64,
    hand: bool,
) {
    if piece.max == 0 {
        return;
    }
    let vertical = !hand && cfg.orientation == Orientation::Vertical;
    let start = !hand && cfg.anchor.is_top();
    let extras = if cfg.anchor == Anchor::Hotbar {
        cfg.side
    } else {
        cfg.side.opposite()
    };
    let mut offset = 0.;
    let dest = |w: f32, h: f32, off: f32| {
        if vertical {
            [
                if extras == Side::Left {
                    x - w - off - 1.
                } else {
                    x + 23. + off
                },
                y + 11. - (h / 2.).floor(),
            ]
        } else {
            [
                x + 11. - (w / 2.).floor(),
                if start {
                    y + 23. + off
                } else {
                    y - h - 1. - off
                },
            ]
        }
    };
    if let Some(t) = text(cfg.durability_display, piece.left, piece.max) {
        let width = d.text_width(&t);
        let at = dest(width, 8., offset);
        let fraction = piece.left as f32 / piece.max as f32;
        let color = 0xff000000
            | (((510. * (1. - fraction)).min(255.) as u32) << 16)
            | (((510. * fraction).min(255.) as u32) << 8);
        d.text(&t, at, color, true);
        offset += if vertical { width + 2. } else { 10. };
    }
    if should_warn(piece.left, piece.max, cfg) {
        let [a, b] = dest(8., 8., offset);
        d.sprite(
            "sodium_options:armor_warning",
            [0., 0., 8., 8.],
            [a, b + warning_bob_offset(ticks, cfg) as f32, 8., 8.],
            None,
        );
    }
}

// Draw the same end caps and 20-pixel centers as the vanilla hotbar.
fn strip(d: &mut dyn DrawContext, cfg: &ArmorHudConfig, x: f32, y: f32, count: usize) {
    if cfg.style == Style::None {
        return;
    }
    let width = (SIZE + (count as i32 - 1) * STEP) as f32;
    let vertical = cfg.orientation == Orientation::Vertical;
    let mut part = |name: &str, u: f32, v: f32, tw: f32, th: f32, start: f32, w: f32| {
        if !vertical {
            d.sprite(name, [u, v, w, 22.], [x + start, y, w, 22.], None);
        } else {
            let top = y + start;
            d.sprite_quad(
                name,
                [[x + 22., top], [x + 22., top + w], [x, top + w], [x, top]],
                [
                    [u / tw, v / th],
                    [(u + w) / tw, v / th],
                    [(u + w) / tw, (v + 22.) / th],
                    [u / tw, (v + 22.) / th],
                ],
                None,
            );
        }
    };
    let bar = "minecraft:hud/hotbar";
    if cfg.style == Style::Hotbar {
        part(bar, 0., 0., 182., 22., 0., width - 3.);
        part(bar, 179., 0., 182., 22., width - 3., 3.);
    } else {
        let left = "minecraft:hud/hotbar_offhand_left";
        let right = "minecraft:hud/hotbar_offhand_right";
        part(left, 0., 1., 29., 24., 0., 3.);
        if cfg.style == Style::RoundedCorners {
            part(bar, 3., 0., 182., 22., 3., width - 6.);
        } else {
            for i in 0..count {
                let at = 3. + i as f32 * 20.;
                part(left, 3., 1., 29., 24., at, (width - at - 3.).min(20.));
            }
        }
        part(right, 26., 1., 29., 24., width - 3., 3.);
    }
}

fn fit(
    (x, y, w, h): (i32, i32, i32, i32),
    sw: i32,
    sh: i32,
    hotbar: bool,
    side: Side,
) -> (i32, i32) {
    // Very narrow windows cannot accommodate four slots beside the hotbar.
    // Keep the strip on screen, clear of the player's status rows.
    let y = if hotbar && (x < 0 || x + w > sw) {
        y.min(sh - h - 66)
    } else {
        y
    };
    let x = if hotbar && (x < 0 || x + w > sw) {
        if side == Side::Left { 1 } else { sw - w - 1 }
    } else {
        x
    };
    (x.clamp(0, (sw - w).max(0)), y.clamp(0, (sh - h).max(0)))
}

pub fn draw(host: &dyn ClientHost, d: &mut dyn DrawContext) {
    if !enabled("armor_hud") {
        return;
    }
    ITEMS.with_borrow(|equipment| {
        let Some(eq) = equipment else { return };
        let cfg = settings();
        let [w, h] = d.size();
        let ticks = (host.millis() / 50) as i64;
        let bar = host.hud_layer_bounds("minecraft:hotbar");
        let state = PlayerState {
            main_arm_right: eq.right,
            attack_indicator_hotbar: bar.is_some_and(|b| {
                if eq.right {
                    b[0] + b[2] > w * 0.5 + 100.
                } else {
                    b[0] < w * 0.5 - 100.
                }
            }),
            offhand_empty: eq.pieces[4].is_none(),
            main_hand_count: 0,
        };
        if cfg.off_hand_durability
            && let Some(off) = &eq.pieces[4]
        {
            decorations(
                d,
                off,
                &cfg,
                (w / 2.).floor() + if eq.right { -120. } else { 98. },
                h - 22.,
                ticks,
                true,
            );
        }
        if cfg.main_hand_durability
            && let Some(main) = &eq.pieces[5]
        {
            let x = (w / 2.).floor() - 91. + f32::from(eq.selected) * 20.;
            decorations(d, main, &cfg, x, h - 14., ticks, true);
        }
        let nonempty = eq.pieces[..4].iter().any(Option::is_some);
        let visible = |i: usize| match cfg.widget_shown {
            WidgetShown::Always => true,
            WidgetShown::IfAnyPresent => nonempty,
            WidgetShown::NotEmpty => eq.pieces[i].is_some(),
            WidgetShown::DamagedPieces => eq.pieces[i].as_ref().is_some_and(|s| s.low(&cfg)),
        };
        let slots = (0..4)
            .map(|i| if cfg.reversed { 3 - i } else { i })
            .filter(|&i| visible(i));
        let n = slots.clone().count();
        let Some(bounds) = get_widget_rect(&cfg, &state, n, w as i32, h as i32, 0) else {
            return;
        };
        let (x, y) = fit(
            bounds,
            w as i32,
            h as i32,
            cfg.anchor == Anchor::Hotbar,
            cfg.side,
        );
        let y = if cfg.anchor == Anchor::Top {
            let right = cfg.side == Side::Right;
            let floor = if right { PANEL.get() } else { 0 };
            let y = y.max(floor).min((h as i32 - bounds.3).max(0));
            let mut corners = [0; 2];
            corners[right as usize] = y + bounds.3;
            CORNERS.set(corners);
            y
        } else {
            y
        };
        let shift = clearance(cfg.anchor, cfg.side, y, bounds.3);
        if match shift.0 {
            "minecraft:boss_overlay" => enabled("armor_push_boss"),
            "minecraft:effects" => enabled("armor_push_status"),
            "minecraft:subtitle_overlay" => enabled("armor_push_subs"),
            _ => false,
        } {
            PUSH.set(shift);
        }
        let (x, y) = (x as f32, y as f32);
        strip(d, &cfg, x, y, n);
        for (j, i) in slots.enumerate() {
            let step = j as f32 * 20.;
            let (a, b) = if cfg.orientation == Orientation::Horizontal {
                (x + step, y)
            } else {
                (x, y + step)
            };
            if let Some(piece) = &eq.pieces[i] {
                d.item_stack(&piece.stack, [a + 3., b + 3.], 16.);
                decorations(d, piece, &cfg, a, b, ticks, false);
            } else if cfg.icons_shown {
                d.sprite(
                    EMPTY[i],
                    [0., 0., 16., 16.],
                    [a + 3., b + 3., 16., 16.],
                    None,
                );
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_modes_do_not_divide_by_zero_or_show_unworn_percent() {
        assert_eq!(text(DurabilityDisplay::Percentage, 0, 0), None);
        assert_eq!(text(DurabilityDisplay::Percentage, 111, 111), None);
        assert_eq!(
            text(DurabilityDisplay::Percentage, 2, 3).as_deref(),
            Some("66%")
        );
        assert_eq!(
            text(DurabilityDisplay::Number, 111, 111).as_deref(),
            Some("111")
        );
    }
    #[test]
    fn frame_panel_and_equipment_reserve_space_once() {
        begin_hud(80);
        assert_eq!(layer_offset("minecraft:effects"), 80.);
        PUSH.set(clearance(Anchor::Top, Side::Right, 80, 22));
        assert_eq!(layer_offset("minecraft:effects"), 102.);
        assert_eq!(layer_offset("minecraft:boss_overlay"), 0.);
        end_frame();
        assert_eq!(layer_offset("minecraft:effects"), 0.);
        assert_eq!(corners(), [0, 0]);
    }

    #[test]
    fn offsets_only_the_intersecting_layer_while_the_strip_is_visible() {
        PUSH.set(clearance(Anchor::TopCenter, Side::Left, 5, 22));
        assert_eq!(layer_offset("minecraft:boss_overlay"), 27.);
        assert_eq!(layer_offset("minecraft:effects"), 0.);
        assert_eq!(
            clearance(Anchor::Top, Side::Right, 0, 82),
            ("minecraft:effects", 82)
        );
        assert_eq!(clearance(Anchor::Top, Side::Left, 0, 82).1, 0);
        assert_eq!(clearance(Anchor::Hotbar, Side::Right, 0, 82).1, 0);
        assert_eq!(clearance(Anchor::Bottom, Side::Right, 0, 22).1, 0);
        PUSH.set(clearance(Anchor::Bottom, Side::Right, 0, 82));
        assert_eq!(layer_offset("minecraft:subtitle_overlay"), -57.);
        end_frame();
        assert_eq!(layer_offset("minecraft:subtitle_overlay"), 0.);
    }
    #[test]
    fn moves_clear_of_status_rows_only_in_narrow_windows() {
        assert_eq!(
            fit((-49, 218, 82, 22), 320, 240, true, Side::Left),
            (1, 152)
        );
        assert_eq!(
            fit((60, 248, 82, 22), 480, 270, true, Side::Left),
            (60, 248)
        );
    }
}
