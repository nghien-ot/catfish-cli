use catfish_server::store::{
    MIGRATOR, Route, backfilled_to, route, set_backfilled, upsert_channel,
};
use sqlx::PgPool;

#[sqlx::test(migrator = "MIGRATOR")]
async fn a_thread_routes_to_its_parent(pool: PgPool) -> sqlx::Result<()> {
    upsert_channel(&pool, 123, None, "code-review").await?;
    upsert_channel(&pool, 456, Some(123), "PR 42").await?;

    let channel = Route {
        channel_id: 123,
        thread_id: None,
    };
    let thread = Route {
        channel_id: 123,
        thread_id: Some(456),
    };
    assert_eq!(route(&pool, 123).await?, Some(channel));
    assert_eq!(route(&pool, 456).await?, Some(thread));
    assert_eq!(route(&pool, 789).await?, None);
    Ok(())
}

#[sqlx::test(migrator = "MIGRATOR")]
async fn backfill_progress_never_goes_back(pool: PgPool) -> sqlx::Result<()> {
    upsert_channel(&pool, 123, None, "old name").await?;
    assert_eq!(backfilled_to(&pool, 123).await?, 0);

    let mut conn = pool.acquire().await?;
    set_backfilled(&mut conn, 123, 50).await?;
    set_backfilled(&mut conn, 123, 40).await?;
    upsert_channel(&pool, 123, None, "new name").await?;
    assert_eq!(backfilled_to(&pool, 123).await?, 50);
    Ok(())
}
