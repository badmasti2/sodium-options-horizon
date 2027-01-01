// Bobby's game-side code: a `[[native.module]]` (see horizon-mod.toml) mirrored into
// `horizon_client::game::remote_chunks` as `fnr_bobby`. It is compiled inside the game crate
// by `horizon-launcher native-build`, never by the mod's own `cargo check`, and only the
// mixin helpers in src/mixins/ call it. It talks to the mod's hooks through
// `sodium_options::bobby::bridge`; it cannot use `mod_api`.
//
// Paths and fields used here were read from Horizon f1bb66f's source:
// - Game: crates/horizon-client/src/game.rs (`remote`, `world`, `streaming`, `pack`, `res`)
// - Remote: game/network/remote/mod.rs (`session.address`, `level`, `hashed_seed`,
//   `dimension`, `chunk_center`)
// - save::encode_with / save::decode_lit: crates/horizon-client/src/save.rs
// - World::install_chunk_block_entities, BlockEntities::{in_chunk,get}: crates/horizon-client-render/src/{world,block_entities}.rs
// - Streaming::insert_remote, Streaming::radius: crates/horizon-client-render/src/streaming.rs
// - the streaming radius cap: game/network/remote/apply_packet.rs (`SetChunkCacheRadius`)

use sodium_options::bobby::bridge;
use std::io::{Read, Write};

/// zlib level: chunk NBT shrinks well already at the fast level.
fn compress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut e = flate2::write::ZlibEncoder::new(
        Vec::with_capacity(bytes.len() / 4),
        flate2::Compression::fast(),
    );
    e.write_all(bytes)?;
    e.finish()
}

fn decompress(bytes: &[u8]) -> std::io::Result<Vec<u8>> {
    let max = horizon_core::nbt::Limits::saved().max_bytes;
    let mut out = Vec::with_capacity(bytes.len().saturating_mul(4).min(max));
    flate2::read::ZlibDecoder::new(bytes)
        .take(max as u64 + 1)
        .read_to_end(&mut out)?;
    if out.len() > max {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(out)
}

/// Every frame, before the world updates: tells the hooks where the player is, then puts a
/// few cached columns into the level.
pub fn on_update(game: &mut crate::game::Game<'_>) {
    let config = bridge::config();
    if !config.enabled && bridge::context().is_none() {
        return;
    }
    let Some(remote) = game.remote.as_ref() else {
        bridge::clear_context();
        return;
    };
    if game.replay.playing() {
        bridge::clear_context();
        return;
    }
    bridge::update_context(
        &remote.session.address,
        &remote.level,
        remote.hashed_seed,
        remote.chunk_center,
    );
    let native_radius = game.streaming_render_distance(Some(remote.view_distance));
    let mut expired: horizon_client::fast_hash::FxHashSet<_> =
        bridge::expired().into_iter().collect();
    if !expired.is_empty() {
        game.forget_remote_columns(&mut expired, true);
    }
    if !config.enabled {
        game.streaming.radius = native_radius;
        bridge::clear_context();
        return;
    }
    let Some(remote) = game.remote.as_ref() else {
        return;
    };
    let wanted = game.settings.render_distance.min(config.distance);
    if game.streaming.radius < wanted {
        game.streaming.radius = wanted;
    }
    if bridge::inject_room() == bridge::INJECT_QUEUE_MAX {
        return;
    }
    let dimension = format!("{}@{}", remote.level, remote.hashed_seed);
    let shape = &remote.dimension;
    let layout = horizon_client::chunk::ColumnLayout::of_level(shape.min_y, shape.height);
    let sky_light = shape.has_skylight;
    let center = remote.chunk_center;

    for blob in bridge::take_inject(bridge::INJECT_PER_FRAME) {
        if blob.server != remote.session.address
            || blob.dimension != dimension
            || bridge::chunk_distance(center, blob.chunk) > config.distance
            || game
                .world
                .chunks
                .contains_key(&(blob.chunk[0], blob.chunk[1]))
        {
            continue;
        }
        let nbt = match decompress(&blob.bytes) {
            Ok(nbt) => nbt,
            Err(e) => {
                log::warn!("bobby: cached column {:?} is not zlib: {e}", blob.chunk);
                continue;
            }
        };
        let tag = match horizon_core::nbt::read_named(&nbt, horizon_core::nbt::Limits::saved()) {
            Ok((tag, _)) => tag,
            Err(e) => {
                log::warn!("bobby: cached column {:?} is not NBT: {e:?}", blob.chunk);
                continue;
            }
        };
        let Some(mut chunk) = horizon_client::save::decode_lit(
            &tag,
            &game.pack.assets.registry,
            game.res.biomes(),
            layout,
            sky_light,
        ) else {
            log::warn!("bobby: cached column {:?} did not decode", blob.chunk);
            continue;
        };
        if (chunk.x, chunk.z) != (blob.chunk[0], blob.chunk[1]) {
            continue;
        }
        // The decoded block entities (chests, signs, beds, banners...) go into the client's
        // store before the column, as a saved world's columns load theirs. When the server
        // sends the real column, its packet path unloads the column's block entities first.
        if config.no_block_entities {
            chunk.block_entities.clear();
        }
        game.world.install_chunk_block_entities(&mut chunk);
        game.streaming.insert_remote(&mut game.world, chunk);
        bridge::mark_fake(&blob.dimension, blob.chunk);
    }
}

/// At the start of `forget_remote_columns_body`, the one place every column leaves by.
/// While the level stays (`keep_terrain`), columns within Bobby's distance are kept instead
/// of freed. Every real column that does leave is captured for the cache first.
pub fn on_forget(
    game: &mut crate::game::Game<'_>,
    gone: &mut horizon_client::fast_hash::FxHashSet<(i32, i32)>,
    keep_terrain: bool,
) {
    let config = bridge::config();
    let Some(remote) = game.remote.as_ref() else {
        return;
    };
    if !config.enabled || game.replay.playing() {
        return;
    }
    let dimension = format!("{}@{}", remote.level, remote.hashed_seed);
    let keep = |x, z| {
        keep_terrain && bridge::chunk_distance(remote.chunk_center, [x, z]) <= config.distance
    };

    let d = &remote.dimension;
    let shape = horizon_client::chunk::LevelShape {
        sky_light: d.has_skylight,
        has_ceiling: d.has_ceiling,
        min_y: d.min_y,
        height: d.height,
        logical_height: d.logical_height,
    };
    let registry = &game.pack.assets.registry;
    let biomes = game.res.biomes();
    for &(x, z) in gone.iter() {
        if bridge::is_fake(&dimension, [x, z]) {
            if !keep(x, z) {
                bridge::mark_real(&dimension, [x, z]);
            }
            continue;
        }
        let Some(chunk) = game.world.chunks.get(&(x, z)) else {
            continue;
        };
        // Save at server release, even if Bobby still displays this column.
        // A client close need not issue a second unload for retained terrain.
        if keep(x, z) {
            bridge::mark_fake(&dimension, [x, z]);
        }
        // A remote column keeps its block entities in the client's store, not in the column:
        // copy them in so the save codec writes them (as `chunks_with_block_entities` does).
        let store = &game.world.block_entities;
        let entities: Vec<_> = if config.no_block_entities {
            Vec::new()
        } else {
            store
                .in_chunk((x, z))
                .filter_map(|p| store.get(p).map(|e| (*p, e.clone())))
                .collect()
        };
        let with_entities;
        let chunk: &horizon_client::chunk::Chunk = if entities.is_empty() {
            chunk
        } else {
            let mut c = (**chunk).clone();
            c.block_entities = entities;
            with_entities = c;
            &with_entities
        };
        let tag = horizon_client::save::encode_with(chunk, registry, biomes, None, shape);
        let bytes = horizon_core::nbt::write_named(&tag, horizon_core::nbt::Limits::saved())
            .map_err(|e| format!("{e:?}"))
            .and_then(|nbt| compress(&nbt).map_err(|e| e.to_string()));
        match bytes {
            Ok(bytes) => bridge::push_saved(bridge::Blob {
                server: remote.session.address.clone(),
                dimension: dimension.clone(),
                chunk: [x, z],
                bytes,
            }),
            Err(e) => log::warn!("bobby: cannot capture column {x},{z}: {e}"),
        }
    }
    if keep_terrain {
        gone.retain(|&(x, z)| !keep(x, z));
    } else {
        bridge::forget_fakes(&dimension);
    }
}
