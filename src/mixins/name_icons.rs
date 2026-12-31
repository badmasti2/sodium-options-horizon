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
    let mut spans = Vec::new();
    let mut offset = 0;
    let mut inserted = false;
    for span in &value.spans {
        if !inserted && start >= offset && start < offset + span.text.len() {
            let (left, right) = span.text.split_at(start - offset);
            if !left.is_empty() {
                let mut before = span.clone();
                before.text = left.into();
                spans.push(before);
            }
            let mut style = Style::default();
            let mut profile = serde_json::json!({"name":nickname});
            // Use the sender's profile when supplied, never a player mentioned in the body.
            if let Some(entity) = span.style.hover_entity.as_deref()
                && entity.get("id").and_then(|id| id.as_str()) == Some("minecraft:player")
                && let Some(uuid) = entity.get("uuid")
            {
                profile["id"] = uuid.clone();
            }
            style.inline_object = Some(crate::text::InlineObject::Player {
                profile: std::sync::Arc::new(profile),
                hat: true,
                fallback: String::new(),
            });
            if !sodium_options::features::enabled("head_shadow") {
                style.shadow_color = Some(0);
            }
            spans.push(crate::text::Span::new("\u{fffc}", style));
            let mut rest = span.clone();
            rest.text = right.into();
            spans.push(rest);
            inserted = true;
        } else {
            spans.push(span.clone());
        }
        offset += span.text.len();
    }
    Text::from_spans(spans)
}
