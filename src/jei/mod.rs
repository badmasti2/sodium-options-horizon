mod brewing;
mod catalog;
mod creative;
mod model;
pub mod plugins;
mod render;
mod smithing;
mod special_crafting;
mod stations;
mod ui;

use crate::panel::Panel;
use mod_api::{
    self, ClientDisconnectingEvent, ClientHost, ClientModifiers, ClientResourcesReloadedEvent,
    ClientTickPostEvent, DatapackSyncEvent, Flow, Hooks, HostTransaction, KeyConflictContext,
    KeyRegistration, RecipesReceivedEvent, Registrar, RegistrationContext, ScreenCharTypedPreEvent,
    ScreenClosingEvent, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    ScreenView, ServerHost,
};
use std::sync::{Mutex, MutexGuard, atomic::{AtomicBool, Ordering}};

// InvMove runs from a gameplay mixin. Publish only focus, never the UI mutex.
static TAKING_INPUT: AtomicBool = AtomicBool::new(false);
pub fn taking_input() -> bool {
    crate::features::enabled("jei") && TAKING_INPUT.load(Ordering::Relaxed)
}

#[derive(Default)]
pub(super) struct Jei(Mutex<ui::State>);

impl Jei {
    fn input(&self, command: impl FnOnce(&mut ui::State) -> bool) -> bool {
        let mut state = self.state();
        let result = command(&mut state);
        TAKING_INPUT.store(state.searching || state.config_open, Ordering::Relaxed);
        result
    }

    fn state(&self) -> MutexGuard<'_, ui::State> {
        self.0.lock().unwrap_or_else(|err| err.into_inner())
    }
}

fn active(host: &dyn ClientHost, screen: &ScreenView<'_>) -> bool {
    crate::features::enabled("jei")
        && (matches!(screen.id, "inventory" | "creative") || Panel::Jei.active(host))
}

fn consumed(value: bool) -> Flow {
    if value { Flow::Cancel } else { Flow::Continue }
}

#[mod_api::horizon_mod]
impl Hooks for Jei {
    /// The mod's keys on Options > Controls, with JEI's defaults. The player's
    /// binding is read back through `host.mod_key` where a key is handled.
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for key in model::KEYS {
            r.register_key_mapping(
                KeyRegistration::new(key.id, key.key)
                    .label(key.label)
                    .modifiers(ClientModifiers::new(key.modifiers))
                    .context(KeyConflictContext::Gui),
            );
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if active(host, event.screen) {
            self.state().draw(host, event.screen, event.draw);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        consumed(
            active(host, event.screen)
                && self.input(|s| s.click(host, event.screen.mouse, event.button, event.modifiers)),
        )
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        consumed(active(host, event.screen) && self.state().release(event.button))
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        consumed(
            active(host, event.screen) && self.state().scroll(event.screen.mouse, event.scroll[1]),
        )
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        consumed(
            active(host, event.screen)
                && self.input(|s| s.key(
                    host,
                    event.screen.mouse,
                    event.key,
                    event.modifiers,
                    event.repeat,
                )),
        )
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        consumed(active(host, event.screen) && self.state().character(event.c))
    }

    fn screen_closing(&self, _: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        self.state().close();
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if crate::features::enabled("jei") {
            if Panel::Jei.active(host) {
                let close = {
                    let state = self.state();
                    state.standalone && !state.config_open
                };
                if close {
                    Panel::Jei.close(host);
                }
                return;
            }
            self.state().hide_key_press(host);
            let action = self.state().pending.take();
            if let Some(action) = action {
                let transfer = !matches!(&action, ui::Action::Give(..));
                match action.run(host) {
                    Ok(()) if transfer => {
                        let mut state = self.state();
                        state.recipes.close();
                        state.status = None;
                    }
                    Ok(()) => (),
                    Err(error) => self.state().status = Some((error, std::time::Instant::now())),
                }
            }
        }
    }

    fn client_disconnecting(&self, _: &dyn ClientHost, _: &mut ClientDisconnectingEvent) {
        self.state().invalidate();
    }

    fn client_resources_reloaded(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        self.state().invalidate();
    }

    fn recipes_received(&self, _: &mut dyn ClientHost, _: &mut RecipesReceivedEvent<'_>) {
        self.state().invalidate();
    }

    fn datapack_sync(&self, _host: &mut dyn ServerHost, event: &mut DatapackSyncEvent<'_>) {
        if !crate::features::enabled("jei") {
            return;
        }
        let vanilla = catalog::RECIPE_TYPES
            .iter()
            .map(|(kind, _)| (*kind).to_owned());
        let machines = plugins::machines()
            .into_iter()
            .map(|machine| machine.recipe_type);
        for kind in vanilla.chain(machines) {
            if !event.recipe_types.contains(&kind) {
                event.recipe_types.push(kind);
            }
        }
    }

    /// `/jei give <item> [integer]`: the server-side way to give an item, which the
    /// client's cheat mode uses where `host.give` only works in creative. Operators
    /// only, as vanilla's own `/give`.
    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut mod_api::RegisterCommandsEvent<'_>,
    ) {
        if !crate::features::enabled("jei") {
            return;
        }
        if event
            .commands
            .iter()
            .all(|command| !command.usage.starts_with("jei "))
        {
            event.commands.push(mod_api::Command::op(
                "jei give <item:item> [amount:integer]",
                2,
            ));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::RunModCommandEvent<'_>,
    ) -> Flow {
        if !crate::features::enabled("jei") {
            return Flow::Continue;
        }
        let invocation = event.command;
        if invocation.literals.first().map(String::as_str) != Some("jei")
            || invocation.literals.get(1).map(String::as_str) != Some("give")
        {
            return Flow::Continue;
        }
        let mut count = 1;
        let mut item = None;
        for argument in &invocation.arguments {
            match &argument.value {
                mod_api::CommandArgumentValue::Item(stack) => item = Some(stack.clone()),
                mod_api::CommandArgumentValue::Integer(value) => count = (*value).clamp(1, 64 * 9),
                _ => {}
            }
        }
        let Some(stack) = item else {
            return Flow::Continue;
        };
        let player = match event.source {
            mod_api::CommandSource::Player { player, .. } => *player,
            _ => {
                // The console has no inventory to fill.
                let _ = host
                    .commands()
                    .feedback(plain("Only a player can be given items."));
                return Flow::Cancel;
            }
        };
        let mut stack = stack;
        let given = count as u32;
        let _ = stack.set_count(given.min(64));
        let resource = mod_api::ItemResource::of(&stack);
        let place = mod_api::ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: 0,
        };
        let moved =
            host.transaction(|host, tx| Ok::<u32, ()>(place.insert(host, tx, &resource, given)));
        let moved = moved.unwrap_or(0);
        let name = stack.item().id(host);
        let line = if moved == 0 {
            plain("No room in the inventory.")
        } else {
            plain(&format!("Gave {moved} × {name}"))
        };
        let _ = host.commands().feedback(line);
        Flow::Cancel
    }
}

/// A plain text component, for command feedback.
fn plain(text: &str) -> mod_api::Text {
    mod_api::Text::literal(text)
}

#[test]
fn text_focus_suspends_inventory_movement_only_until_release() {
    let jei = Jei::default();
    for config in [false, true] {
        jei.input(|ui| {
            ui.searching = !config;
            ui.config_open = config;
            true
        });
        assert!(taking_input());
        jei.state().close();
        assert!(!taking_input());
    }
}
