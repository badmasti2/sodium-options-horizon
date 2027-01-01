fn after_skin_upload(done: (), game: &mut Game<'_>) {
    use sodium_options::capes::online;
    if game.replay.standalone || !online::begin_skin_pass() {
        return done;
    }
    // Keep profile names separate from formatted tab names and nicknames.
    let provide = |game: &mut Game<'_>, id: &str, rgba: &[u8], fresh: bool| {
        if fresh || !game.again_skin(id) {
            game.store_skin(id.to_owned(), rgba.to_vec())
        }
        game.again_skin(id)
    };
    if game.player_model.is_some()
        && game.settings.file.bool("modelPart_cape")
        && let Some(r) = game.remote.as_ref()
    {
        let (uuid, name) = (r.profile, r.profile_name.clone());
        let wings = game.armor[1]
            .as_ref()
            .is_some_and(|x| &*x.item == "minecraft:elytra");
        if let Some(id) = online::resolve(uuid, &name, true, wings, |id, data, fresh| {
            provide(game, id, data, fresh)
        }) && let Some(player) = game.player_model.as_mut()
        {
            player.cape = Some(id);
        }
    }
    if let Some(r) = game.remote.as_ref() {
        let players: Vec<_> = game
            .mobs
            .iter()
            .enumerate()
            .filter_map(|(i, m)| {
                if &*m.kind.id != "minecraft:player" {
                    return None;
                }
                let (uuid, name) = r.level_player(m.id as i32)?;
                if uuid == r.profile {
                    return None;
                }
                Some((
                    i,
                    uuid,
                    name?.to_owned(),
                    m.extra.equipment[4]
                        .as_ref()
                        .is_some_and(|x| &*x.item == "minecraft:elytra"),
                ))
            })
            .take(64)
            .collect();
        for (i, uuid, name, wings) in players {
            if let Some(id) = online::resolve(uuid, &name, false, wings, |id, data, fresh| {
                provide(game, id, data, fresh)
            }) {
                game.mobs[i].cape = Some(id);
            }
        }
    }
    online::end_skin_pass();
    done
}
