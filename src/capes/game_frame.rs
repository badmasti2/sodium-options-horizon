//! Upload via Horizon's existing skin slots. No new draw pass or second cape model.
use super::Game;
use sodium_options::capes::online;

fn frames(data: &[u8], animated: bool, laby: bool) -> Option<Vec<Vec<u8>>> {
    // The response is bounded before this point, including the decompressed size.
    let (w, h, rgba) = horizon_client::hud::decode_bytes(data).ok()?;
    if laby
        && sodium_options::capes::handler::uuid_from_int_array(&rgba).0
            == 0xff305f81ff305f90ff305f90ff305f90
    {
        return None;
    }
    let rows = if animated { w / 2 } else { h };
    if rows == 0 || h % rows != 0 || !(1..=64).contains(&(h / rows)) {
        return None;
    }
    let len = (w * rows * 4) as usize;
    if rgba.len() != len * (h / rows) as usize {
        return None;
    }
    rgba.chunks_exact(len)
        .map(|part| horizon_client::skins::process_cape(w, rows, part))
        .collect()
}

pub(super) fn frame(game: &mut Game<'_>) {
    if online::frame(frames, |id, data| {
        game.store_skin(id.to_owned(), data.to_vec())
    }) && game.remote.is_some()
    {
        // Settings changes also restore default capes using the ordinary skin pass.
        game.update_remote_skins();
    }
}
