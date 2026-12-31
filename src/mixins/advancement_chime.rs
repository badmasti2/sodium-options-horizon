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
        let volume = sodium_options::features::number("toast_volume") as f32 / 100.;
        let pitch = sodium_options::features::number("toast_pitch") as f32 / 100.;
        if volume > 0. {
            game.audio.play(sound, None, volume, pitch);
        }
    }
}
