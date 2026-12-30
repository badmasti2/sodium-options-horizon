fn body(
    game: &Game<'_>,
    skin: &str,
    slim: bool,
    kind: &std::sync::Arc<horizon_client::mobs::MobType>,
) -> std::ops::ControlFlow<Option<std::sync::Arc<horizon_client::mobs::Part>>> {
    use std::ops::ControlFlow::{Break, Continue};
    if !game.settings.extras.three_d_skin_layers {
        return Continue(());
    }
    let model = crate::game::sodium_layer_image::model(game, skin, slim, None, || {
        let key = if slim { "player_slim#main" } else { "main" };
        Some(kind.layer(key).unwrap_or(&kind.model).as_ref())
    });
    if model.is_some() {
        Break(model)
    } else {
        Continue(())
    }
}
