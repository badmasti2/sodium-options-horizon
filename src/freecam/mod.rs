mod runtime;

use mod_api::{
    self, CameraPoseEvent, CameraType, ClientHost, ClientTickPostEvent, Flow, Hooks,
    KeyRegistration, MouseScrollingEvent, MovementInputEvent, Registrar, RegistrationContext,
};
use runtime as freecam;

pub use runtime::turn;

fn intersects_head(at: [f64; 3], eye: [f64; 3]) -> bool {
    at.into_iter()
        .zip(eye)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        < 0.25
}

pub fn hide_player(host: &dyn ClientHost, partial: f32) -> bool {
    let Some((at, _, _)) = freecam::view(partial) else {
        return false;
    };
    !crate::features::enabled("freecam_show_player") || inside_player(host, at)
}

pub(super) fn inside_player(host: &dyn ClientHost, at: [f64; 3]) -> bool {
    host.local_player()
        .and_then(|p| p.entity().eye_position(host))
        .is_some_and(|eye| intersects_head(at, eye))
}

#[test]
fn hide_only_inside_head() {
    let eye = [21.0, 65.6, 1.0];
    assert!(intersects_head(eye, eye));
    assert!(!intersects_head([21.0, 65.6, 0.3], eye));
}

const ID: &str = crate::ID;
const TOGGLE: &str = "toggle";
const VIEWS: [CameraType; 3] = [
    CameraType::FirstPerson,
    CameraType::ThirdPersonBack,
    CameraType::ThirdPersonFront,
];

#[derive(Default)]
pub(super) struct Mod;

fn settings(host: &dyn ClientHost) -> freecam::Settings {
    freecam::Settings::new(
        host.setting_bool("freecam_noclip").unwrap_or(true),
        host.setting_f64("freecam_speed").unwrap_or(100.) / 100.,
        host.setting_f64("freecam_vertical").unwrap_or(100.) / 100.,
    )
}

fn enter(host: &mut dyn ClientHost) {
    let Some(camera) = host.camera() else { return };
    let view = VIEWS
        .iter()
        .position(|v| *v == host.camera_type())
        .unwrap_or(0) as u8;
    freecam::set_settings(settings(host));
    freecam::start(camera.position, camera.yaw, camera.pitch, view);
    host.set_camera_type(CameraType::ThirdPersonBack);
}

pub(crate) fn exit(host: &mut dyn ClientHost) {
    if let Some(view) = freecam::stop() {
        host.set_camera_type(VIEWS[usize::from(view).min(VIEWS.len() - 1)]);
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(TOGGLE, "key.keyboard.f4").label("key.freecam_plus.toggle"),
        );
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if !crate::features::enabled("freecam") || host.replay_state().is_some() {
            if freecam::active() {
                exit(host);
            }
            while host.consume_click(ID, TOGGLE) {}
            return;
        }
        while host.consume_click(ID, TOGGLE) {
            if freecam::active() {
                exit(host);
            } else {
                enter(host);
            }
        }
        if !freecam::active() {
            return;
        }
        let Some(player) = host.local_player() else {
            exit(host);
            return;
        };
        let backend = mod_api::backend_of(host);
        let health = host
            .living(player.entity())
            .and_then(|v| backend?.living_health(v))
            .or_else(|| host.client_living_snapshot(player.entity())?.health);
        if host.camera_entity().is_none()
            || health.is_some_and(|h| h <= 0.)
            || (freecam::damaged(health)
                && crate::features::enabled("freecam_damage")
                && backend.and_then(|b| b.player_is_creative(player)) != Some(true))
        {
            exit(host);
            return;
        }
        if !host.playing() {
            freecam::inputs([false; 7]);
            return;
        }
        host.set_camera_type(CameraType::ThirdPersonBack);
        let current = settings(host);
        freecam::set_settings(current);
        let host = &*host;
        freecam::tick(|block| !host.block_collision(block).is_empty());
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        if freecam::active() {
            // Use Horizon's resolved controls so rebinding and alternate inputs work.
            freecam::inputs([
                event.forward_key,
                event.backward_key,
                event.left_key,
                event.right_key,
                event.jump,
                event.sneak,
                event.sprint,
            ]);
            event.forward = 0.0;
            event.strafe = 0.0;
            event.jump = false;
            event.sneak = false;
            event.forward_key = false;
            event.backward_key = false;
            event.left_key = false;
            event.right_key = false;
            event.sprint = false;
        }
    }

    fn camera_pose(&self, _: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if let Some((at, yaw, pitch)) = freecam::view(event.partial) {
            *event.position = at;
            event.yaw = yaw;
            event.pitch = pitch;
        }
    }

    fn mouse_scrolling(&self, host: &mut dyn ClientHost, event: &mut MouseScrollingEvent) -> Flow {
        let steps = event.accumulated[1];
        if steps == 0 {
            return Flow::Continue;
        }
        match freecam::wheel(steps as f32) {
            Some(changed) => {
                host.set_setting(
                    ID,
                    "freecam_speed",
                    &((changed.speed * 100.).round() as i32).to_string(),
                );
                Flow::Cancel
            }
            None => Flow::Continue,
        }
    }
}
