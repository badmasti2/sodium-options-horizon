fn readable_debug(draws: &mut [hud_layout::GuiDraw], batch: &HudBatch) {
    if let Some(hud_layout::GuiDraw::Push(operations)) = draws.first()
        && let Some(hud_layout::PoseOp::Scale(scale, _)) = operations.first()
    {
        let width = (batch.width / scale).floor() as i32;
        crate::game::sodium_debug::style(draws, width);
    }
}
