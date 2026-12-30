use catfish_proto::discord::EventKind;
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;

/// Advisory lock key held while appending. Any constant works.
const APPEND_LOCK: i64 = 0x0063_6174_6669_7368;

#[derive(Debug, Clone)]
pub struct NewEvent {
    pub kind: EventKind,
    pub channel_id: i64,
    pub thread_id: Option<i64>,
    pub message_id: i64,
    pub revision: i64,
    pub author_id: Option<i64>,
    pub author_name: Option<String>,
    pub is_self: bool,
    pub text: String,
    pub created_at: OffsetDateTime,
    pub raw: serde_json::Value,
}

/// Stores an event. Returns its cursor, or `None` if it was already stored.
pub async fn append(pool: &PgPool, event: &NewEvent) -> sqlx::Result<Option<i64>> {
    let mut tx = pool.begin().await?;
    let seq = append_in(&mut tx, event).await?;
    tx.commit().await?;
    Ok(seq)
}

/// Like [`append`], inside the caller's transaction.
///
/// Appends run one at a time. Otherwise 11 could commit before 10, and a client
/// that reads in between would move its cursor past 10 and never see it.
pub async fn append_in(tx: &mut PgConnection, event: &NewEvent) -> sqlx::Result<Option<i64>> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(APPEND_LOCK)
        .execute(&mut *tx)
        .await?;
    sqlx::query_scalar(
        "INSERT INTO discord_events (kind, channel_id, thread_id, message_id, revision,
             author_id, author_name, is_self, text, created_at, raw)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
         ON CONFLICT (message_id, kind, revision) DO NOTHING
         RETURNING seq",
    )
    .bind(kind_str(event.kind))
    .bind(event.channel_id)
    .bind(event.thread_id)
    .bind(event.message_id)
    .bind(event.revision)
    .bind(event.author_id)
    .bind(&event.author_name)
    .bind(event.is_self)
    .bind(&event.text)
    .bind(event.created_at)
    .bind(&event.raw)
    .fetch_optional(&mut *tx)
    .await
}

fn kind_str(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Message => "message",
        EventKind::Edit => "edit",
        EventKind::Delete => "delete",
    }
}
