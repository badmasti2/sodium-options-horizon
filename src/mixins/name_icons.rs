fn name_icons(value: Text) -> Text {
    if !sodium_options::features::enabled("chat_heads")
        || value.spans.iter().any(|s| s.style.inline_object.is_some())
    {
        return value;
    }
    let plain = value.plain();
    let Some((start, nickname)) = sodium_options::features::sender(&plain) else {
        return value;
    };
    // The sender's span supplies its identity, never the insertion point.
    let mut profile = serde_json::json!({"name":nickname});
    let mut remaining = start;
    for span in &value.spans {
        if remaining < span.text.len() {
            if let Some(entity) = span.style.hover_entity.as_deref()
                && entity.get("id").and_then(|id| id.as_str()) == Some("minecraft:player")
                && let Some(uuid) = entity.get("uuid")
            {
                profile["id"] = uuid.clone();
            }
            break;
        }
        remaining -= span.text.len();
    }
    let mut style = Style::default();
    style.inline_object = Some(crate::text::InlineObject::Player {
        profile: std::sync::Arc::new(profile),
        hat: sodium_options::features::enabled("head_hat"),
        fallback: String::new(),
    });
    if !sodium_options::features::enabled("head_shadow") {
        style.shadow_color = Some(0);
    }
    let mut spans = value.into_spans();
    spans.splice(
        0..0,
        [
            crate::text::Span::new("\u{fffc}", style),
            crate::text::Span::new(
                " ".repeat(sodium_options::features::number("head_gap") as usize),
                Style::default(),
            ),
        ],
    );
    Text::from_spans(spans)
}
