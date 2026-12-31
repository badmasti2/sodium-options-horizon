//! Guard the original Reset Keys button without intercepting individual key changes.
use super::Game;
use horizon_client::{Result, options_ui::Page, widgets};
use std::ops::ControlFlow::{self, Break, Continue};
use winit::keyboard::KeyCode;

thread_local! {
    static MOVED_FOCUS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

pub fn intercept(game: &Game<'_>, key: Option<KeyCode>) -> ControlFlow<Result<()>> {
    if game.ui.options.page() != Page::KeyBinds
        || game.ui.options.selected_key.is_some()
        || !sodium_options::features::enabled("confirm_reset_keys")
    {
        return Continue(());
    }
    let (w, h) = game.gui_size();
    let (x, y) = ((w * 0.5).floor() - 154., h - 27.);
    if let Some(key) = key {
        match key {
            KeyCode::Tab
            | KeyCode::ArrowUp
            | KeyCode::ArrowDown
            | KeyCode::ArrowLeft
            | KeyCode::ArrowRight => {
                MOVED_FOCUS.set(Some(game.frames));
                return Continue(());
            }
            KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                // A focus change and Enter can arrive before the next widget snapshot.
                if MOVED_FOCUS.get() == Some(game.frames) {
                    return Break(Ok(()));
                }
            }
            _ => return Continue(()),
        }
    } else {
        let (mx, my) = game.cursor.input();
        if !(x..x + 150.).contains(&mx) || !(y..y + 20.).contains(&my) {
            return Continue(());
        }
    }
    // Match the native footer in GUI units so localization cannot change the guard.
    let reset = widgets::last()
        .into_iter()
        .find(|b| b.x == x && b.y == y && b.w == 150. && b.h == 20.);
    if key.is_some() && reset.as_ref().is_some_and(|b| !b.focused) {
        return Continue(());
    }
    if reset.is_some_and(|b| b.enabled) {
        sodium_options::ask_reset_keys();
    }
    Break(Ok(()))
}
