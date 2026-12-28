mod common;

use catfish_server::store::{MIGRATOR, append, append_in, events_after};
use common::message;
use sqlx::PgPool;

#[sqlx::test(migrator = "MIGRATOR")]
async fn threads_are_part_of_their_channel(pool: PgPool) -> sqlx::Result<()> {
    append(&pool, &message(1, None, 10)).await?;
    append(&pool, &message(1, Some(5), 11)).await?;
    append(&pool, &message(2, None, 12)).await?;

    let events = events_after(&pool, 1, 0).await?;
    let seen: Vec<_> = events
        .iter()
        .map(|e| (e.channel.as_str(), e.thread.as_deref(), e.message.as_str()))
        .collect();
    assert_eq!(seen, [("1", None, "10"), ("1", Some("5"), "11")]);
    Ok(())
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn pages_of_100_cover_everything(pool: PgPool) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    for id in 1..=250 {
        append_in(&mut tx, &message(1, None, id)).await?;
    }
    tx.commit().await?;
    let (mut cursor, mut sizes) = (0, vec![]);
    loop {
        let page = events_after(&pool, 1, cursor).await?;
        let Some(last) = page.last() else { break };
        cursor = last.cursor;
        sizes.push(page.len());
    }
    assert_eq!(sizes, [100, 100, 50]);
    Ok(())
}
