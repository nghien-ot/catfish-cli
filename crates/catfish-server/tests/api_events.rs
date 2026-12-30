mod common;
#[path = "common/discord.rs"]
mod discord;

use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use catfish_server::{
    api::{AppState, Tokens, router},
    store::{MIGRATOR, append, upsert_channel},
};
use common::message;
use sqlx::PgPool;
use tower::ServiceExt;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

async fn get(pool: &PgPool, path: &str, token: &str) -> (u16, String) {
    let state = AppState {
        bot: discord::bot(pool, &wiremock::MockServer::start().await),
        tokens: std::sync::Arc::new(Tokens::parse(TOKEN).unwrap()),
    };
    let request = Request::get(path)
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = router(state).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn needs_a_valid_token(pool: PgPool) {
    let path = "/v1/discord/channels/1/events";
    assert_eq!(get(&pool, path, "wrong").await.0, 401);
    assert_eq!(get(&pool, "/health", "wrong").await.0, 200);
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn lists_events_after_the_cursor(pool: PgPool) {
    upsert_channel(&pool, 1, None, "code-review").await.unwrap();
    upsert_channel(&pool, 5, Some(1), "PR 42").await.unwrap();
    let first = append(&pool, &message(1, None, 10)).await.unwrap().unwrap();
    append(&pool, &message(1, Some(5), 11)).await.unwrap();

    let path = format!("/v1/discord/channels/1/events?after={first}");
    let (status, body) = get(&pool, &path, TOKEN).await;
    let events: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!((status, events.as_array().unwrap().len()), (200, 1));
    assert_eq!(
        (&events[0]["channel"], &events[0]["thread"]),
        (&"1".into(), &"5".into())
    );
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn explains_a_wrong_channel(pool: PgPool) {
    upsert_channel(&pool, 5, Some(1), "PR 42").await.unwrap();
    let (status, body) = get(&pool, "/v1/discord/channels/5/events", TOKEN).await;
    assert_eq!(status, 404);
    assert!(body.contains("5 is a thread, use its channel 1"));
    assert_eq!(
        get(&pool, "/v1/discord/channels/9/events", TOKEN).await.0,
        404
    );
}
