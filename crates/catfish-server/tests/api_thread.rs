#[path = "common/discord.rs"]
mod discord;

use axum::{body::Body, http::Request};
use catfish_server::{
    api::{AppState, Tokens, router},
    store::{MIGRATOR, route, upsert_channel},
};
use discord::{bot, thread_json};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{any, body_partial_json, method, path},
};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

async fn open(pool: &PgPool, server: &MockServer, on: &str, name: &str) -> u16 {
    // Discord explains every refusal in JSON.
    let unknown = json!({ "code": 10003, "message": "Unknown Channel" });
    Mock::given(any())
        .respond_with(ResponseTemplate::new(404).set_body_json(unknown))
        .with_priority(9)
        .mount(server)
        .await;
    upsert_channel(pool, 123, None, "reviews").await.unwrap();
    let state = AppState {
        bot: bot(pool, server),
        tokens: std::sync::Arc::new(Tokens::parse(TOKEN).unwrap()),
    };
    let request = Request::post(format!("/v1/discord/channels/{on}/thread"))
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("content-type", "application/json")
        .body(Body::from(json!({ "name": name }).to_string()))
        .unwrap();
    let response = router(state).oneshot(request).await.unwrap();
    response.status().as_u16()
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn opens_one_thread_per_message(pool: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v10/channels/123/messages/456/threads"))
        .and(body_partial_json(json!({ "name": "PR 42" })))
        .respond_with(ResponseTemplate::new(201).set_body_json(thread_json(456, 123)))
        .expect(1)
        .mount(&server)
        .await;
    for _ in 0..2 {
        assert_eq!(open(&pool, &server, "123/messages/456", "PR 42").await, 200);
    }
    // A reply to the thread works at once, before the gateway reports it.
    let stored = route(&pool, 456).await.unwrap().unwrap();
    assert_eq!((stored.channel_id, stored.thread_id), (123, Some(456)));
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn refuses_a_wrong_target_or_name(pool: PgPool) {
    let server = MockServer::start().await;
    upsert_channel(&pool, 789, Some(123), "PR 1").await.unwrap();
    let missing = json!({ "code": 10008, "message": "Unknown Message" });
    Mock::given(path("/api/v10/channels/123/messages/457/threads"))
        .respond_with(ResponseTemplate::new(400).set_body_json(missing))
        .expect(1)
        .mount(&server)
        .await;
    for on in [
        "123/messages/456",
        "123/messages/457",
        "123/messages/0",
        "789/messages/456",
    ] {
        assert_eq!(open(&pool, &server, on, "PR 42").await, 404, "{on}");
    }
    for name in [String::new(), "x".repeat(101)] {
        assert_eq!(open(&pool, &server, "123/messages/456", &name).await, 400);
    }
}
