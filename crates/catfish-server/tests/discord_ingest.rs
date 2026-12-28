#[path = "common/discord.rs"]
mod discord;

use catfish_proto::discord::EventKind::{Delete, Edit, Message};
use catfish_server::{
    discord::handle,
    store::{MIGRATOR, events_after},
};
use discord::{bot, message_json, thread_json};
use serde_json::{from_value, json};
use sqlx::PgPool;
use twilight_model::gateway::event::Event;
use wiremock::MockServer;

#[sqlx::test(migrator = "MIGRATOR")]
async fn stores_the_life_of_a_thread_message(pool: PgPool) {
    let bot = bot(&pool, &MockServer::start().await);
    let mut edited = message_json(456, 1, "v2");
    edited["edited_timestamp"] = json!("2026-01-02T03:05:00.000000+00:00");
    let delete = json!({ "id": "1", "channel_id": "456" });

    let thread = from_value(thread_json(456, 123)).unwrap();
    let create = from_value(message_json(456, 1, "v1")).unwrap();
    for event in [
        Event::ThreadUpdate(Box::new(thread)),
        Event::MessageCreate(Box::new(create)),
        Event::MessageUpdate(Box::new(from_value(edited).unwrap())),
        Event::MessageDelete(from_value(delete).unwrap()),
    ] {
        handle(&bot, &event).await.unwrap();
    }

    let events = events_after(&pool, 123, 0).await.unwrap();
    assert!(
        events
            .iter()
            .all(|event| event.thread.as_deref() == Some("456"))
    );
    let seen: Vec<_> = events.iter().map(|e| (e.kind, e.text.as_str())).collect();
    assert_eq!(seen, [(Message, "v1"), (Edit, "v2"), (Delete, "")]);
}
