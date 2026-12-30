#[path = "common/discord.rs"]
mod discord;

use axum::{body::Body, http::Request};
use catfish_server::{
    api::{AppState, Tokens, router},
    store::{MIGRATOR, upsert_channel},
};
use discord::{bot, message_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, body_partial_json, method, path},
};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

async fn post(pool: &PgPool, server: &MockServer, channel: u64, body: Value) -> u16 {
    upsert_channel(pool, 123, None, "code-review")
        .await
        .unwrap();
    upsert_channel(pool, 456, Some(123), "PR 42").await.unwrap();
    let state = AppState {
        bot: bot(pool, server),
        tokens: std::sync::Arc::new(Tokens::parse(TOKEN).unwrap()),
    };
    let request = Request::post(format!("/v1/discord/channels/{channel}/messages"))
        .header("authorization", format!("Bearer {TOKEN}"))
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    router(state)
        .oneshot(request)
        .await
        .unwrap()
        .status()
        .as_u16()
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn posts_to_the_channel_or_its_thread(pool: PgPool) {
    let server = MockServer::start().await;
    for (target, text) in [(123, "to channel"), (456, "to thread")] {
        Mock::given(method("POST"))
            .and(path(format!("/api/v10/channels/{target}/messages")))
            .and(body_partial_json(json!({ "content": text })))
            .respond_with(ResponseTemplate::new(200).set_body_json(message_json(target, 1, text)))
            .expect(1)
            .mount(&server)
            .await;
    }
    assert_eq!(
        post(&pool, &server, 123, json!({ "text": "to channel" })).await,
        200
    );
    let to_thread = json!({ "text": "to thread", "thread": "456" });
    assert_eq!(post(&pool, &server, 123, to_thread).await, 200);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn pings_only_the_role_it_is_given(pool: PgPool) {
    let server = MockServer::start().await;
    let text = "<@&77> <@&78>";
    for mentions in [
        json!({ "parse": ["users"] }),
        json!({ "parse": ["users"], "roles": ["77"] }),
    ] {
        let body = json!({ "content": text, "allowed_mentions": mentions });
        Mock::given(path("/api/v10/channels/123/messages"))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(message_json(123, 1, text)))
            .expect(1)
            .mount(&server)
            .await;
    }
    let plain = json!({ "text": text });
    assert_eq!(post(&pool, &server, 123, plain).await, 200);
    let ping = json!({ "text": text, "ping_role": "77" });
    assert_eq!(post(&pool, &server, 123, ping).await, 200);
    let bad = json!({ "text": text, "ping_role": "everyone" });
    assert_eq!(post(&pool, &server, 123, bad).await, 400);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn refuses_a_wrong_target_or_length(pool: PgPool) {
    // Nothing may be posted, so the fake Discord accepts no message.
    let server = MockServer::start().await;
    let swapped = json!({ "text": "hi", "thread": "123" });
    assert_eq!(post(&pool, &server, 123, swapped).await, 404);
    assert_eq!(
        post(&pool, &server, 456, json!({ "text": "hi" })).await,
        404
    );
    let no_id = json!({ "text": "hi", "thread": "0" });
    assert_eq!(post(&pool, &server, 123, no_id).await, 404);
    let long = json!({ "text": "x".repeat(2001) });
    assert_eq!(post(&pool, &server, 123, long).await, 400);
}
