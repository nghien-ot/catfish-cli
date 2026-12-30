#![allow(dead_code)] // Each test file uses a part of this.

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

pub fn thread_json(id: u64, parent: u64) -> Value {
    json!({ "id": id.to_string(), "type": 11, "name": "PR 42", "parent_id": parent.to_string() })
}

/// A bot with user ID 99 that talks to a fake Discord.
pub fn bot(pool: &sqlx::PgPool, server: &wiremock::MockServer) -> catfish_server::discord::Bot {
    // Fails if another test already did it.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let http = twilight_http::Client::builder()
        .proxy(server.address().to_string(), true)
        .ratelimiter(None)
        .token("fake".into())
        .build();
    catfish_server::discord::Bot {
        pool: pool.clone(),
        http: http.into(),
        me: twilight_model::id::Id::new(99),
    }
}
