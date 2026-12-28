use catfish_proto::discord::{Event, EventKind, MAX_EVENTS};
use sqlx::{PgPool, Row, postgres::PgRow};

/// Up to 100 events of a channel and its threads, oldest first, after `cursor`.
pub async fn events_after(pool: &PgPool, channel: i64, cursor: i64) -> sqlx::Result<Vec<Event>> {
    sqlx::query(
        "SELECT seq, kind, channel_id, thread_id, message_id, author_id, author_name,
             is_self, text, created_at
         FROM discord_events
         WHERE channel_id = $1 AND seq > $2
         ORDER BY seq
         LIMIT $3",
    )
    .bind(channel)
    .bind(cursor)
    .bind(MAX_EVENTS)
    .fetch_all(pool)
    .await?
    .iter()
    .map(to_event)
    .collect()
}

fn to_event(row: &PgRow) -> sqlx::Result<Event> {
    let id = |id: i64| id.to_string();
    Ok(Event {
        cursor: row.try_get("seq")?,
        kind: parse_kind(row.try_get("kind")?)?,
        channel: row.try_get("channel_id").map(id)?,
        thread: row.try_get::<Option<i64>, _>("thread_id")?.map(id),
        message: row.try_get("message_id").map(id)?,
        author_id: row.try_get::<Option<i64>, _>("author_id")?.map(id),
        author: row.try_get("author_name")?,
        is_self: row.try_get("is_self")?,
        text: row.try_get("text")?,
        at: row.try_get("created_at")?,
    })
}

fn parse_kind(kind: &str) -> sqlx::Result<EventKind> {
    match kind {
        "message" => Ok(EventKind::Message),
        "edit" => Ok(EventKind::Edit),
        "delete" => Ok(EventKind::Delete),
        other => Err(sqlx::Error::Decode(
            format!("unknown event kind {other}").into(),
        )),
    }
}
