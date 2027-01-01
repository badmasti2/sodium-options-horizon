// The SDK exposes ordinary settings directly. Horizon-specific options are
// applied through the same validation, save and refresh path as its own menu.
fn head(game: &mut Game<'_>) {
    use horizon_client::options_ui::{Event, Page};
    crate::game::sodium_quit::poll(game);
    crate::game::atlas_bridge::frame(game);
    // Keep immutable section handles only. The audio hook has no Game borrow.
    if (sodium_options::features::enabled("sound_physics")
        || sodium_options::features::enabled("presence_footsteps"))
        && let Some(player) = game.player.as_ref()
    {
        use sodium_options::acoustics;
        std::thread_local! {static LAST_SOUND_TICK: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };}
        let tick = game.world.game_time as i64;
        if LAST_SOUND_TICK.replace(Some(tick)) != Some(tick) || acoustics::needs_states() {
            if acoustics::needs_states() {
                acoustics::states(
                    game.res
                        .facts()
                        .states
                        .iter()
                        .map(|s| {
                            (
                                s.name.to_string(),
                                acoustics::material(
                                    &s.name,
                                    &s.sounds.step,
                                    s.sturdy_full & 63 == 63,
                                ),
                            )
                        })
                        .collect(),
                );
            }
            let pos = player.position;
            let feet = [pos.x, pos.y, pos.z];
            let eye = [
                pos.x,
                pos.y + f64::from(player.dimensions.eye_height),
                pos.z,
            ];
            let [bx, by, bz] = eye.map(|x| (x.floor() as i32 >> 4) - 2);
            let air = game.world.air.0;
            let mut sections = Vec::with_capacity(125);
            for cz in bz..bz + 5 {
                for cx in bx..bx + 5 {
                    let chunk = game.world.chunks.get(&(cx, cz));
                    for cy in by..by + 5 {
                        sections.push(
                            chunk
                                .and_then(|c| c.sections.get((cy - (c.min_y() >> 4)) as usize))
                                .cloned(),
                        );
                    }
                }
            }
            acoustics::snapshot(
                eye,
                feet,
                player.sprinting,
                player.ground.on_ground,
                player.flying,
                Box::new(move |[x, y, z]| {
                    let (cx, cy, cz) = ((x >> 4) - bx, (y >> 4) - by, (z >> 4) - bz);
                    if !(0..5).contains(&cx) || !(0..5).contains(&cy) || !(0..5).contains(&cz) {
                        return air;
                    }
                    sections[(cz * 25 + cx * 5 + cy) as usize]
                        .as_ref()
                        .map_or(air, |s| {
                            s.get((((y & 15) << 8) | ((z & 15) << 4) | (x & 15)) as usize)
                        })
                }),
            );
        }
    }

    crate::game::sodium_capes::frame(game);
    sodium_options::soul::set_player(game.own_entity_id());
    crate::game::ui_motion::move_list(game);
    if sodium_options::features::enabled("better_f3") {
        crate::game::debug_lines::sodium_debug::better_f3_join(game);
    }
    if game.title.is_some() && game.screen == Screen::Playing {
        crate::game::sodium_worlds::tick(game);
    }
    // The initial stream inherits Auto before the first options event.
    // Change only the runtime choice. Never replace the saved user setting.
    if game.streaming.better_grass_mode == horizon_optifine::better_grass::Mode::Auto
        && game.settings.better_grass == horizon_optifine::better_grass::Mode::Auto
    {
        game.streaming.better_grass_mode = horizon_optifine::better_grass::Mode::Fancy;
    }
    sodium_options::grass::set_fancy(matches!(
        game.settings.better_grass,
        horizon_optifine::better_grass::Mode::Fancy | horizon_optifine::better_grass::Mode::Auto
    ));
    if game.screen != Screen::Options
        && game.title.is_some()
        && let Some(id) = sodium_options::take_title_click()
    {
        if game
            .title
            .as_ref()
            .is_some_and(|t| matches!(t.mode, horizon_client::title::Mode::Main))
        {
            game.audio.play_button_click();
            match id {
                "friends" => {
                    if let Some(mode) = horizon_client::multiplayer::title_entry()
                        && let Some(t) = &mut game.title
                    {
                        t.set_mode(horizon_client::title::Mode::Multiplayer(mode));
                    }
                }
                "language" => game.open_options_at(true, Page::Language),
                "accessibility" => game.open_options_at(true, Page::Accessibility),
                "mods" => game.open_options_at(true, Page::Mods),
                "options" => game.open_options(true),
                "quit" if !game.options.split_guest => {
                    if let Err(err) = game.begin_closing_save(true) {
                        eprintln!("Quit: {err}");
                    }
                }
                _ => {}
            }
        }
    }
    if sodium_options::take_mods_button() && game.screen == Screen::Paused && game.pause_menu {
        game.audio.play_button_click();
        game.open_options_at(false, Page::Mods);
    }
    if game.screen != Screen::Options {
        // Keep the selected integration and scroll position behind its child screen.
        if game.screen != Screen::Mod || !sodium_options::panel::Panel::from_options() {
            sodium_options::left_options();
        }
        crate::game::sodium_overlay::hide(game);
        return;
    }
    let page = game.ui.options.page();
    let name = match page {
        Page::Video | Page::Graphics => "video",
        Page::Mods => "mods",
        Page::Main if !game.options.split_guest => "main",
        Page::ShaderPacks => "iris",
        Page::KeyBinds => "key_binds",
        _ => "other",
    };
    let request = sodium_options::request(name);
    if request.history {
        let limit = if sodium_options::features::enabled("more_chat_history") {
            sodium_options::features::number("history_size") as u32
        } else {
            100
        };
        game.ui.chat.configure_history_capacity(limit);
    }
    if request.refresh_chat {
        game.ui.chat.rescale(&game.gui.atlas);
    }
    if request.reload_packs {
        game.reload_packs();
    }
    if request.click {
        game.audio.play_button_click();
    }
    if !request.edits.is_empty() {
        let mut next = game.settings.clone();
        for (key, value) in request.edits {
            let result: std::result::Result<(), String> = if let Some(key) = key.strip_prefix("g.")
            {
                horizon_client::graphics_ui::set_key(&mut next, key, &value)
            } else if let Some(key) = key.strip_prefix("v.") {
                next.with_option(key, &value).map(|updated| next = updated)
            } else {
                let on = value == "true";
                match key {
                    "x.betterGrass" => {
                        use horizon_optifine::better_grass::Mode;
                        next.better_grass = match value.as_str() {
                            "fancy" => Mode::Fancy,
                            "fast" => Mode::Fast,
                            "off" => Mode::Off,
                            _ => Mode::Auto,
                        };
                        next.extras.better_grass = next.better_grass;
                    }
                    "x.threeDSkinLayers" => next.extras.three_d_skin_layers = on,
                    "x.dynamicLights" => next.extras.dynamic_lights = on,
                    "x.hideBlockParticles" => next.extras.hide_block_particles = on,
                    "x.lodZoomDetail" => next.extras.lod_zoom_detail = on,
                    _ => {
                        sodium_options::rejected(key);
                        return;
                    }
                }
                Ok(())
            };
            if result.is_err() {
                sodium_options::rejected(key);
                return;
            }
        }
        sodium_options::grass::set_fancy(matches!(
            next.better_grass,
            horizon_optifine::better_grass::Mode::Fancy
                | horizon_optifine::better_grass::Mode::Auto
        ));
        game.settings = next;
        if game.handle_option_events(vec![Event::Changed]).is_err() {
            sodium_options::rejected("display");
            return;
        }
    }
    if let Some(key) = request.shader {
        if !key.is_empty() && !game.settings.shader_packs.iter().any(|p| p.key == key) {
            sodium_options::rejected("shader pack");
            return;
        }
        let events = game.ui.options.pick_shader_pack(&mut game.settings, key);
        if let Err(err) = game.handle_option_events(events) {
            eprintln!("Shader pack: {err}");
            sodium_options::rejected("shader pack");
            return;
        }
    }
    if request.refresh {
        if name == "iris" {
            let dir = Game::shader_packs_dir();
            for path in &request.shader_drops {
                sodium_options::import_shader(&dir, path, |native| {
                    if native {
                        horizon_shader_api::Pack::read_manifest(path).is_ok()
                    } else {
                        horizon_shaders::Pack::open(path).is_ok()
                    }
                });
            }
            game.settings.shader_packs = horizon_client::shader_pack_list::scan(&dir);
            sodium_options::shader_list(
                game.settings
                    .shader_packs
                    .iter()
                    .map(|p| {
                        (
                            p.key.clone(),
                            p.file.clone(),
                            !p.options.is_empty()
                                || matches!(
                                    p.kind,
                                    horizon_client::shader_pack_list::Kind::Classic
                                ),
                        )
                    })
                    .collect(),
                &game.settings.horizon.shader_pack,
                &game.settings.extras.last_shader_pack,
                game.title.is_none(),
            );
        }
        let mut mods = Vec::new();
        if name == "mods" {
            game.list_native_mods();
            let list = &game.settings.mods;
            for (i, item) in list.installed.iter().enumerate() {
                let title = list
                    .info
                    .get(&item.id)
                    .map(|a| &a.name)
                    .unwrap_or(&item.title);
                mods.push(sodium_options::Installed {
                    id: item.id.clone(),
                    name: title.clone(),
                    enabled: list.is_on(i),
                    detail: item.problem.as_ref().unwrap_or(&item.description).clone(),
                    config: item.native.as_ref().is_some_and(|p| !p.settings.is_empty()),
                });
            }
        }
        sodium_options::receive(
            &game.settings.serialize(),
            &game.settings.horizon.serialize(),
            &game.settings.extras.serialize(),
            mods,
        );
    }
    if let Some(id) = request.open_config {
        if let Some(index) = game.settings.mods.installed.iter().position(|x| x.id == id) {
            game.ui.options.show(Page::NativeMod(index));
        }
    } else {
        match request.go {
            Some(key @ ("open_zoom" | "open_voice" | "open_replay" | "open_jei")) => {
                if let Some(panel) = sodium_options::panel::Panel::from_menu(key) {
                    game.native_mod_screen = Some(sodium_options::zoomify::MODID.to_owned());
                    game.native_replaced_screen = None;
                    game.set_screen(Screen::Mod);
                    if game.screen == Screen::Mod {
                        panel.opened_from_menu();
                    } else {
                        game.native_mod_screen = None;
                    }
                }
            }
            Some("reset_all")
                if page == Page::KeyBinds && game.ui.options.selected_key.is_none() =>
            {
                // Same actions as Horizon's Reset Keys, including registered mod mappings.
                game.settings.reset_bindings();
                game.settings.mods.keys.clear();
                game.ui.options.layout_changed();
                if let Err(err) = game.handle_option_events(vec![Event::Changed]) {
                    eprintln!("Saving key bindings failed: {err}");
                }
            }
            Some("back") => {
                let events = game.ui.options.back(&mut game.settings);
                if let Err(error) = game.handle_option_events(events) {
                    eprintln!("Sodium Options: {error}");
                }
            }
            Some("mod_folder") => {
                if let Err(e) = game.handle_option_events(vec![Event::OpenModFolder]) {
                    eprintln!("Mods folder: {e}");
                }
            }
            Some("shader_packs") => game.ui.options.show(Page::ShaderPacks),
            Some("shader_settings") => {
                game.open_shader_options();
                game.ui.options.show(Page::ShaderOptions);
            }
            Some("shader_folder") => {
                if let Err(e) = game.handle_option_events(vec![Event::OpenShaderPackFolder]) {
                    eprintln!("Shader folder: {e}");
                }
            }
            Some("skin") => game.ui.options.show(Page::Skin),
            Some("sound") => game.ui.options.show(Page::Sound),
            Some("controls") => game.ui.options.show(Page::Controls),
            Some("language") => game.ui.options.show(Page::Language),
            Some("chat") => game.ui.options.show(Page::Chat),
            Some("accessibility") => game.ui.options.show(Page::Accessibility),
            Some("credits") => game.ui.options.show(Page::Credits),
            Some("online") => game.ui.options.show(Page::Online),
            Some("horizon") => game.ui.options.show(Page::Horizon),
            Some("video") => game.ui.options.show(Page::Graphics),
            Some("mods") => game.ui.options.show(Page::Mods),
            Some("packs") => game.ui.options.show(Page::Packs),
            _ => {}
        }
    }
    crate::game::sodium_overlay::hide(game);
}
