// SpyglassItemMixin.zoomify$shouldPlaySpyglassSound, `use`: the sound is left out, the rest of the use is not.
fn zoomify_sound_use_spyglass(game: &mut Game<'_>) -> ::core::ops::ControlFlow<()> {
    if sodium_options::zoomify::hooks::spyglass_item_sound() {
        return ::core::ops::ControlFlow::Continue(());
    }
    game.award_stat("used", "minecraft:spyglass", 1);
    game.start_using_item();
    ::core::ops::ControlFlow::Break(())
}
