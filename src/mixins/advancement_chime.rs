fn advancement_chime(game: &mut Game<'_>, toast: &Toast) {
    if !toast.is_recipe()
        && sodium_options::features::enabled("fancy_toasts")
        && sodium_options::features::enabled("toast_sound")
        && toast.frame != Frame::Challenge
    {
        let sound = if toast.frame == Frame::Task {
            "minecraft:block.note_block.chime"
        } else {
            "minecraft:entity.firework_rocket.twinkle_far"
        };
        game.audio.play(sound, None, 1., 1.);
    }
}
