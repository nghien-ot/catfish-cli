use serde_json::{Value, json};

/// A message as Discord sends it, written by user 7.
pub fn message_json(channel: u64, id: u64, text: &str) -> Value {
    json!({
        "id": id.to_string(), "channel_id": channel.to_string(), "content": text, "type": 0,
        "author": { "id": "7", "username": "alice", "discriminator": "0", "avatar": null },
        "timestamp": "2026-01-02T03:04:05.000000+00:00", "edited_timestamp": null,
        "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [],
        "attachments": [], "embeds": [], "pinned": false
    })
}
