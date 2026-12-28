mod common;

use std::time::Duration;

use catfish_proto::discord::EventKind;
use catfish_server::store::{MIGRATOR, append, append_in};
use common::message;
use sqlx::PgPool;

#[sqlx::test(migrator = "MIGRATOR")]
async fn stores_a_message_once(pool: PgPool) -> sqlx::Result<()> {
    let event = message(1, None, 10);
    assert!(append(&pool, &event).await?.is_some());
    assert_eq!(append(&pool, &event).await?, None);
    Ok(())
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn keeps_each_edit_of_a_message(pool: PgPool) -> sqlx::Result<()> {
    let mut event = message(1, None, 10);
    let created = append(&pool, &event).await?;
    event.kind = EventKind::Edit;
    event.revision = 1;
    let first = append(&pool, &event).await?;
    event.revision = 2;
    let second = append(&pool, &event).await?;
    assert!(created < first && first < second);
    Ok(())
}

/// If the second append could finish first, a client would skip the first one.
#[sqlx::test(migrator = "MIGRATOR")]
async fn cursors_become_visible_in_order(pool: PgPool) -> sqlx::Result<()> {
    let mut slow = pool.begin().await?;
    let first = append_in(&mut slow, &message(1, None, 10)).await?;

    let other = pool.clone();
    let mut second = tokio::spawn(async move { append(&other, &message(1, None, 11)).await });
    let early = tokio::time::timeout(Duration::from_millis(300), &mut second).await;
    assert!(early.is_err(), "second append overtook the first");

    slow.commit().await?;
    assert!(first < second.await.unwrap()?);
    Ok(())
}
