#[path = "common/discord.rs"]
mod discord;

use catfish_server::store::{MIGRATOR, Route, route};
use discord::{bot, thread_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use twilight_model::id::Id;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

async fn discord_with(channel: u64, status: u16, body: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(path(format!("/api/v10/channels/{channel}")))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;
    server
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn looks_up_an_unknown_thread_once(pool: PgPool) {
    let server = discord_with(456, 200, thread_json(456, 123)).await;
    let thread = Some(Route {
        channel_id: 123,
        thread_id: Some(456),
    });
    for _ in 0..2 {
        assert_eq!(
            bot(&pool, &server).route(Id::new(456)).await.unwrap(),
            thread
        );
    }
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn a_category_is_not_a_parent(pool: PgPool) {
    let text = json!({ "id": "123", "type": 0, "name": "code-review", "parent_id": "5" });
    let server = discord_with(123, 200, text).await;
    bot(&pool, &server).route(Id::new(123)).await.unwrap();
    assert_eq!(route(&pool, 123).await.unwrap().unwrap().thread_id, None);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn a_hidden_channel_is_skipped_but_an_error_is_not(pool: PgPool) {
    let error = json!({ "code": 50001, "message": "Missing Access" });
    let hidden = discord_with(1, 403, error.clone()).await;
    assert_eq!(bot(&pool, &hidden).route(Id::new(1)).await.unwrap(), None);
    let broken = discord_with(1, 400, error).await;
    assert!(bot(&pool, &broken).route(Id::new(1)).await.is_err());
}
