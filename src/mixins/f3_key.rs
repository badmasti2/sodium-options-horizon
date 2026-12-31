fn f3_key(game: &mut Game<'_>, key: KeyCode, action: KeyAction) -> std::ops::ControlFlow<bool> {
    use std::ops::ControlFlow::{Break, Continue};
    if game.screen != Screen::Playing
        || game.title.is_some()
        || !game.debug_keys.modifier_down
        || !sodium_options::features::enabled("better_f3")
        || action == KeyAction::Release
    {
        return Continue(());
    }
    match key {
        KeyCode::KeyM => {
            game.debug_keys.used_debug_key_as_modifier = true;
            if action == KeyAction::Press {
                game.open_options_at(false, horizon_client::options_ui::Page::Graphics);
                // A direct F3+M has no parent pause menu. Let Horizon close and recapture the mouse.
                game.options_from_title = true;
                sodium_options::open_debug_settings();
            }
        }
        KeyCode::KeyF => {
            game.debug_keys.used_debug_key_as_modifier = true;
            let pressed = |a, b| game.physical_keys.contains(&a) || game.physical_keys.contains(&b);
            let d = if pressed(KeyCode::ShiftLeft, KeyCode::ShiftRight) {
                -1
            } else {
                1
            };
            let (key, n) = if pressed(KeyCode::ControlLeft, KeyCode::ControlRight)
                || (cfg!(target_os = "macos") && pressed(KeyCode::SuperLeft, KeyCode::SuperRight))
            {
                (
                    "simulationDistance",
                    (game.settings.simulation_distance + d).clamp(5, 32),
                )
            } else {
                (
                    "renderDistance",
                    (game.settings.render_distance + d)
                        .clamp(2, 32.max(game.settings.render_distance)),
                )
            };
            if let Ok(next) = game.settings.with_option(key, &n.to_string()) {
                game.settings = next;
                if let Err(err) =
                    game.handle_option_events(vec![horizon_client::options_ui::Event::Changed])
                {
                    eprintln!("BetterF3 distance: {err}");
                } else {
                    let which = if key == "renderDistance" {
                        "Render"
                    } else {
                        "Simulation"
                    };
                    game.debug_feedback(Text::literal(format!("{which} Distance: {n}")));
                }
            }
        }
        _ => return Continue(()),
    }
    Break(true)
}
