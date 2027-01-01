use crate::features::enabled;
use mod_api::{ContextualBar, HudStatusFacts, HudStatusLayout};
use std::sync::atomic::{AtomicI32, Ordering};

// The layer bounds API is one frame behind. Share the facts for this HUD pass instead.
static MOUNT_HEALTH: AtomicI32 = AtomicI32::new(0);
pub fn hides_saturation() -> bool {
    MOUNT_HEALTH.load(Ordering::Relaxed) > 0
}

pub fn text_lift() -> f32 {
    if !enabled("mount_hud") || !enabled("mount_food") {
        return 0.0;
    }
    let hearts = MOUNT_HEALTH.load(Ordering::Relaxed).clamp(0, 30);
    (10 * ((hearts + 9) / 10)) as f32
}

pub fn update(f: &HudStatusFacts, layout: &mut HudStatusLayout) {
    MOUNT_HEALTH.store(
        if f.riding { f.vehicle_health_hearts } else { 0 },
        Ordering::Relaxed,
    );
    if !enabled("mount_hud") || !f.riding || !f.can_hurt_player {
        return;
    }
    if f.vehicle_health_hearts > 0 && enabled("mount_food") && !layout.show_food_while_riding {
        // Horizon already raises the air row for food and all rows of mount hearts.
        layout.vehicle_health_offset -= 10;
        layout.show_food_while_riding = true;
    }
    if f.jumpable_vehicle && enabled("mount_jump") {
        let charging = f.jump_key_down || f.jump_charging;
        layout.contextual_bar = ContextualBar::next(
            f.has_waypoints,
            charging,
            charging,
            f.has_experience,
            f.experience_recent,
            f.experience_pinned,
        );
        if charging {
            layout.show_experience_level = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ride_jump_dismount() {
        let mut f = HudStatusFacts::new(
            true,
            true,
            16,
            true,
            false,
            false,
            true,
            false,
            false,
            false,
            ContextualBar::JumpableVehicle,
        );
        let run = |f: &HudStatusFacts| {
            let mut layout = HudStatusLayout::vanilla(f);
            update(f, &mut layout);
            layout
        };
        let riding = run(&f);
        assert!(hides_saturation() && riding.show_food_while_riding);
        assert_eq!(riding.vehicle_health_offset, -10);
        assert_eq!(text_lift(), 20.0);
        assert_eq!(riding.air_vehicle_health_hearts, 16);
        assert_eq!(riding.contextual_bar, ContextualBar::Experience);
        f.jump_key_down = true;
        let jump = run(&f);
        assert_eq!(jump.contextual_bar, ContextualBar::JumpableVehicle);
        assert!(!jump.show_experience_level);
        f.jump_key_down = false;
        f.jumpable_vehicle = false;
        f.vehicle_health_hearts = 0;
        f.vanilla_contextual_bar = ContextualBar::Experience;
        assert_eq!(run(&f), HudStatusLayout::vanilla(&f));
        assert!(!hides_saturation());
        assert_eq!(text_lift(), 0.0);
        f.riding = false;
        assert_eq!(run(&f), HudStatusLayout::vanilla(&f));
        assert!(!hides_saturation());
    }
}
