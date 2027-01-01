fn name_icons(value: Text, message: &Message) -> Text {
    use sodium_options::features::{enabled, number};
    if !sodium_options::chat_heads::active() || value.spans.iter().any(|s| s.style.inline_object.is_some()) {
        return value;
    }
    let plain = value.plain();
    let gap = number("head_gap") as usize;
    let Some(face) = sodium_options::chat_heads::face(
        message.id,
        message.source == ChatSource::Player,
        &message.content.plain(),
        &plain,
    ) else {
        if !enabled("head_offset") {
            return value;
        }
        let mut spans = value.into_spans();
        spans.insert(
            0,
            crate::text::Span::new(" ".repeat(2 + gap), Style::default()),
        );
        return Text::from_spans(spans);
    };
    let mut profile = serde_json::json!({});
    if let Some(name) = face.nickname {
        profile["name"] = name.into();
    }
    if let Some(uuid) = face.uuid {
        profile["id"] = serde_json::json!([
            (uuid >> 96) as i32,
            (uuid >> 64) as i32,
            (uuid >> 32) as i32,
            uuid as i32
        ]);
    } else if number("head_detection") != 2 {
        let mut start = face.name_start;
        for span in &value.spans {
            if start < span.text.len() {
                if let Some(entity) = span.style.hover_entity.as_deref()
                    && entity.get("id").and_then(|id| id.as_str()) == Some("minecraft:player")
                    && let Some(uuid) = entity.get("uuid")
                {
                    profile["id"] = uuid.clone();
                }
                break;
            }
            start -= span.text.len();
        }
    }
    let mut style = Style::default();
    style.inline_object = Some(crate::text::InlineObject::Player {
        profile: std::sync::Arc::new(profile),
        hat: enabled("head_hat"),
        fallback: String::new(),
    });
    if !enabled("head_shadow") {
        style.shadow_color = Some(0);
    }
    let mut spans = value.into_spans();
    let mut at = if number("head_position") == 1 {
        face.name_start
    } else {
        0
    };
    let mut index = 0;
    while index < spans.len() && at > 0 {
        let span = &mut spans[index];
        if at < span.text.len() && span.text.is_char_boundary(at) {
            let mut tail = span.clone();
            tail.text = span.text.split_off(at);
            spans.insert(index + 1, tail);
            index += 1;
            break;
        }
        at = at.saturating_sub(span.text.len());
        index += 1;
    }
    spans.splice(
        index..index,
        [
            crate::text::Span::new("\u{fffc}", style),
            crate::text::Span::new(" ".repeat(gap), Style::default()),
        ],
    );
    Text::from_spans(spans)
}
