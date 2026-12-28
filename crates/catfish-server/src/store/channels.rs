use sqlx::{PgConnection, PgPool};

/// Where a Discord channel ID lives in catfish: a channel, or a thread in one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    pub channel_id: i64,
    pub thread_id: Option<i64>,
}

/// Adds or renames a channel. `parent_id` is only for threads, not categories.
pub async fn upsert_channel(
    pool: &PgPool,
    id: i64,
    parent_id: Option<i64>,
    name: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO discord_channels (id, parent_id, name) VALUES ($1, $2, $3)
         ON CONFLICT (id) DO UPDATE SET parent_id = excluded.parent_id, name = excluded.name",
    )
    .bind(id)
    .bind(parent_id)
    .bind(name)
    .execute(pool)
    .await?;
    Ok(())
}

/// Translates a Discord channel ID. `None` if the bot has not seen it.
pub async fn route(pool: &PgPool, id: i64) -> sqlx::Result<Option<Route>> {
    let parent: Option<Option<i64>> =
        sqlx::query_scalar("SELECT parent_id FROM discord_channels WHERE id = $1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(parent.map(|parent| match parent {
        Some(channel_id) => Route {
            channel_id,
            thread_id: Some(id),
        },
        None => Route {
            channel_id: id,
            thread_id: None,
        },
    }))
}

/// Every message up to the returned ID is stored. 0 if backfill never ran.
pub async fn backfilled_to(pool: &PgPool, id: i64) -> sqlx::Result<i64> {
    let last = sqlx::query_scalar("SELECT last_message_id FROM discord_channels WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(last.unwrap_or(0))
}

/// Records backfill progress. Never moves backwards.
///
/// Live messages must not call this: one arriving after a reconnect would mark
/// the messages missed during the outage as stored.
pub async fn set_backfilled(tx: &mut PgConnection, id: i64, message_id: i64) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE discord_channels SET last_message_id = GREATEST(last_message_id, $2) WHERE id = $1",
    )
    .bind(id)
    .bind(message_id)
    .execute(tx)
    .await?;
    Ok(())
}
