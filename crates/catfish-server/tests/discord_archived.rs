#[path = "common/discord.rs"]
mod discord;

use catfish_server::{discord::archived_threads, store::MIGRATOR};
use discord::{bot, thread_json};
use serde_json::json;
use sqlx::PgPool;
use twilight_model::id::Id;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers};

/// Answers one page of the list at `url` with one thread.
async fn page(server: &MockServer, url: &str, before: Option<&str>, thread: u64, more: bool) {
    let mut thread = thread_json(thread, 123);
    thread["thread_metadata"] = json!({ "archived": true, "auto_archive_duration": 60,
        "archive_timestamp": "2026-01-02T03:04:05.000000+00:00", "locked": false });
    let list = json!({ "threads": [thread], "members": [], "has_more": more });
    let mock = Mock::given(matchers::path(format!("/api/v10/channels/123/{url}")));
    let mock = match before {
        Some(before) => mock.and(matchers::query_param("before", before)),
        None => mock.and(matchers::query_param_is_missing("before")),
    };
    let mock = mock.respond_with(ResponseTemplate::new(200).set_body_json(list));
    mock.expect(1).mount(server).await;
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn lists_every_page_of_public_and_private_threads(pool: PgPool) {
    let server = MockServer::start().await;
    let archived_at = "2026-01-02T03:04:05.000000Z";
    page(&server, "threads/archived/public", None, 9, true).await;
    page(
        &server,
        "threads/archived/public",
        Some(archived_at),
        8,
        false,
    )
    .await;
    page(&server, "users/@me/threads/archived/private", None, 7, true).await;
    page(
        &server,
        "users/@me/threads/archived/private",
        Some("7"),
        6,
        false,
    )
    .await;

    let bot = bot(&pool, &server);
    let threads = archived_threads(&bot, Id::new(123)).await.unwrap();
    let ids: Vec<_> = threads.iter().map(|thread| thread.id.get()).collect();
    assert_eq!(ids, [9, 8, 7, 6]);
}
