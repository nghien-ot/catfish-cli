use twilight_model::channel::Message;

/// The message as plain text, including what bots put in embeds (GitHub
/// announces pull requests that way) and links to attachments.
pub fn message_text(message: &Message) -> String {
    let mut parts = vec![message.content.clone()];
    for embed in &message.embeds {
        parts.extend(
            [&embed.title, &embed.url, &embed.description].map(|p| p.clone().unwrap_or_default()),
        );
        parts.extend(
            embed
                .fields
                .iter()
                .map(|f| format!("{}: {}", f.name, f.value)),
        );
    }
    parts.extend(
        message
            .attachments
            .iter()
            .map(|a| format!("[{}] {}", a.filename, a.url)),
    );
    parts.retain(|part| !part.is_empty());
    parts.join("\n")
}
