#[path = "common/discord.rs"]
mod discord;

use catfish_server::{
    discord::{backfill_guild, handle},
    store::{MIGRATOR, events_after},
};
use discord::{bot, message_json, thread_json};
use serde_json::json;
use sqlx::PgPool;
use twilight_model::{
    gateway::{event::Event, payload::incoming::GuildCreate},
    guild::Guild,
};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{path, query_param},
};

/// Fake history: messages of `channel` newer than `after`.
async fn history(server: &MockServer, channel: u64, after: u64, ids: &[u64]) {
    let messages: Vec<_> = ids
        .iter()
        .rev()
        .map(|id| message_json(channel, *id, "hi"))
        .collect();
    Mock::given(path(format!("/api/v10/channels/{channel}/messages")))
        .and(query_param("after", after.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(messages))
        .expect(1)
        .mount(server)
        .await;
}

/// Channel 123 has the archived thread 456.
async fn connect(server: &MockServer) -> Guild {
    for (kind, threads) in [("public", vec![thread_json(456, 123)]), ("private", vec![])] {
        let list = json!({ "threads": threads, "members": [], "has_more": false });
        let private = if kind == "private" { "users/@me/" } else { "" };
        let url = format!("/api/v10/channels/123/{private}threads/archived/{kind}");
        let mock =
            Mock::given(path(url)).respond_with(ResponseTemplate::new(200).set_body_json(list));
        mock.mount(server).await;
    }
    serde_json::from_str(include_str!("common/guild.json")).unwrap()
}

async fn backfill(pool: &PgPool, server: &MockServer, guild: &Guild) {
    let bot = bot(pool, server);
    let connected = GuildCreate::Available(guild.clone());
    handle(&bot, &Event::GuildCreate(Box::new(connected)))
        .await
        .unwrap();
    backfill_guild(&bot, guild).await.unwrap();
}

async fn stored(pool: &PgPool) -> Vec<String> {
    let events = events_after(pool, 123, 0).await.unwrap();
    events.into_iter().map(|event| event.message).collect()
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn a_live_message_does_not_hide_the_gap_before_it(pool: PgPool) {
    let first = MockServer::start().await;
    history(&first, 123, 1, &[10]).await;
    history(&first, 456, 1, &[11]).await;
    let guild = connect(&first).await;
    backfill(&pool, &first, &guild).await;
    assert_eq!(stored(&pool).await, ["10", "11"]);

    // Offline: 20 and 21 are posted. Back online: 30 arrives before the backfill.
    let second = MockServer::start().await;
    history(&second, 123, 10, &[20, 30]).await;
    history(&second, 456, 11, &[21]).await;
    let guild = connect(&second).await;
    let live = serde_json::from_value(message_json(123, 30, "hi")).unwrap();
    let live = Event::MessageCreate(Box::new(live));
    handle(&bot(&pool, &second), &live).await.unwrap();
    backfill(&pool, &second, &guild).await;
    assert_eq!(stored(&pool).await, ["10", "11", "30", "20", "21"]);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn reads_long_history_in_pages(pool: PgPool) {
    let server = MockServer::start().await;
    history(&server, 123, 1, &(2..=101).collect::<Vec<_>>()).await;
    history(&server, 123, 101, &[102]).await;
    history(&server, 456, 1, &[]).await;
    let guild = connect(&server).await;
    backfill(&pool, &server, &guild).await;

    let page = events_after(&pool, 123, 0).await.unwrap();
    assert_eq!((page.len(), page[0].message.as_str()), (100, "2"));
    let rest = events_after(&pool, 123, page[99].cursor).await.unwrap();
    assert_eq!((rest.len(), rest[0].message.as_str()), (1, "102"));
}
