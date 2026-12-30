use catfish_proto::discord::EventKind;
use time::OffsetDateTime;
use twilight_model::{
    channel::Message,
    id::{
        Id,
        marker::{MessageMarker, UserMarker},
    },
    util::Timestamp,
};

use super::text::message_text;
use crate::store::{NewEvent, Route};

/// Discord IDs use 63 bits, so they fit a Postgres `bigint`.
pub fn snowflake<T>(id: Id<T>) -> i64 {
    id.get().cast_signed()
}

/// `me` is the bot, to mark its own messages.
pub fn message_event(message: &Message, route: Route, me: Id<UserMarker>) -> NewEvent {
    NewEvent {
        kind: EventKind::Message,
        channel_id: route.channel_id,
        thread_id: route.thread_id,
        message_id: snowflake(message.id),
        revision: 0,
        author_id: Some(snowflake(message.author.id)),
        author_name: Some(message.author.name.clone()),
        is_self: message.author.id == me,
        text: message_text(message),
        created_at: datetime(message.timestamp),
        raw: serde_json::to_value(message).unwrap_or_default(),
    }
}

/// `None` if nobody edited the text. Discord also sends updates when it adds a
/// link preview, for example.
pub fn edit_event(message: &Message, route: Route, me: Id<UserMarker>) -> Option<NewEvent> {
    let edited = message.edited_timestamp?;
    Some(NewEvent {
        kind: EventKind::Edit,
        revision: edited.as_micros(),
        created_at: datetime(edited),
        ..message_event(message, route, me)
    })
}

/// Discord only tells which message was deleted, not its text or author.
pub fn delete_event(id: Id<MessageMarker>, route: Route) -> NewEvent {
    NewEvent {
        kind: EventKind::Delete,
        channel_id: route.channel_id,
        thread_id: route.thread_id,
        message_id: snowflake(id),
        revision: 0,
        author_id: None,
        author_name: None,
        is_self: false,
        text: String::new(),
        created_at: OffsetDateTime::now_utc(),
        raw: serde_json::Value::Null,
    }
}

fn datetime(timestamp: Timestamp) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(timestamp.as_micros()) * 1000)
        .unwrap_or(OffsetDateTime::UNIX_EPOCH)
}
