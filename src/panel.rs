//! Horizon identifies a native screen by its owning mod. The editors in
//! this bundle share that ID, but only one of them may draw or receive input.
use mod_api::ClientHost;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[repr(u8)]
#[derive(Copy, Clone, PartialEq)]
pub enum Panel {
    Zoom = 1,
    Voice,
    Replay,
    Atlas,
    Jei,
}

static RETURN_TO_OPTIONS: AtomicBool = AtomicBool::new(false);
static OPEN_REPLAYS: AtomicBool = AtomicBool::new(false);
static OWNER: AtomicU8 = AtomicU8::new(0);

impl Panel {
    pub fn active(self, host: &dyn ClientHost) -> bool {
        self.owns(host.mod_screen())
    }

    pub fn owns(self, owner: Option<&str>) -> bool {
        owner == Some(crate::ID) && OWNER.load(Ordering::Relaxed) == self as u8
    }

    pub fn from_menu(key: &str) -> Option<Self> {
        match key {
            "open_zoom" if crate::features::enabled("zoomify") => Some(Self::Zoom),
            "open_voice" if crate::features::enabled("voice_chat") => Some(Self::Voice),
            "open_jei" if crate::features::enabled("jei") => Some(Self::Jei),
            "open_replay" if crate::features::enabled("replay_mod") => Some(Self::Replay),
            _ => None,
        }
    }

    pub fn opened_from_menu(self) {
        self.select();
        RETURN_TO_OPTIONS.store(true, Ordering::Relaxed);
        match self {
            Self::Voice => voicechat_engine::menu_settings(),
            Self::Replay => OPEN_REPLAYS.store(true, Ordering::Relaxed),
            _ => (),
        }
    }

    pub fn from_options() -> bool {
        RETURN_TO_OPTIONS.load(Ordering::Relaxed)
    }

    pub fn take_return() -> bool {
        RETURN_TO_OPTIONS.swap(false, Ordering::Relaxed)
    }

    pub fn take_browser() -> bool {
        OPEN_REPLAYS.swap(false, Ordering::Relaxed)
    }

    pub fn select(self) {
        RETURN_TO_OPTIONS.store(false, Ordering::Relaxed);
        OPEN_REPLAYS.store(false, Ordering::Relaxed);
        OWNER.store(self as u8, Ordering::Relaxed);
    }

    pub fn open(self, host: &mut dyn ClientHost) -> bool {
        if host.mod_screen().is_some() || !host.mod_screen_open(crate::ID) {
            return false;
        }
        self.select();
        true
    }

    pub fn close(self, host: &mut dyn ClientHost) {
        if self.active(host) {
            host.mod_screen_close(crate::ID);
        }
    }
}

#[test]
fn map_only_claims_its_own_screen() {
    Panel::Zoom.opened_from_menu();
    assert!(!Panel::Atlas.owns(Some(crate::ID)));
    assert!(!Panel::Zoom.owns(None));
    assert!(Panel::Zoom.owns(Some(crate::ID)));
    assert!(Panel::take_return());
    assert!(!Panel::take_return());
    Panel::Replay.opened_from_menu();
    assert!(Panel::take_browser());
    assert!(!Panel::take_browser());
    Panel::Atlas.select();
    assert!(!Panel::take_return());
    assert!(Panel::Atlas.owns(Some(crate::ID)));
    assert!(!Panel::Atlas.owns(Some("another_mod")));
}
