fn swap_icon(batch: &mut HudBatch, stack: &ItemStack, slot: i32, carried: bool, x: f32, y: f32) {
    crate::game::slot_transfers::capture(batch, stack, slot, carried, x, y);
}
