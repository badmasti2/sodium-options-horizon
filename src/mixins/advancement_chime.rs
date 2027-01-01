fn advancement_chime(admitted: bool, game: &mut Game<'_>, toast: &mut Toast) -> bool {
    use sodium_options::features::{enabled, number};
    if !admitted || toast.is_recipe() || !enabled("fancy_toasts") {
        return admitted;
    }
    if enabled(match toast.frame {
        Frame::Task => "toast_ignore_task",
        Frame::Goal => "toast_ignore_goal",
        Frame::Challenge => "toast_ignore_challenge",
    }) {
        return false;
    }

    // Match the original display once, on admission. Leave edits from earlier
    // listeners and ambiguous pack entries alone. Horizon queues only the
    // announcement and title, dropping the description before this point.
    let motion = number("toast_motion");
    let title = number("toast_title");
    let subtitle = number("toast_subtitle");
    if (motion != 0 || title != 0 || subtitle != 0)
        && toast.title == Text::translate(toast_label(toast.frame).0, &[])
        && let Some(name) = &toast.description
    {
        let mut matches = game
            .adv
            .tree
            .list
            .iter()
            .filter_map(|a| a.display.as_ref())
            .filter(|d| {
                d.show_toast
                    && d.frame == toast.frame
                    && d.icon == toast.icon
                    && text_of(&d.title) == *name
            });
        if let Some(d) = matches.next()
            && matches.next().is_none()
        {
            let detail = text_of(&d.description);
            if !detail.plain().is_empty() {
                let line = |kind, ordinary| match if kind == 0 { ordinary } else { kind } {
                    1 => name.clone(),
                    2 => detail.clone(),
                    _ => toast.title.clone(),
                };
                let heading = line(title, if motion == 1 { 1 } else { 3 });
                let body = line(subtitle, if motion == 0 { 1 } else { 2 });
                toast.title = heading;
                toast.description = Some(body);
            }
        }
    }
    if enabled("toast_sound") && toast.frame != Frame::Challenge {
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
    true
}
