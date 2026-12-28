use catfish_proto::discord::EventKind;
use catfish_server::store::NewEvent;
use time::OffsetDateTime;

pub fn message(channel_id: i64, thread_id: Option<i64>, message_id: i64) -> NewEvent {
    NewEvent {
        kind: EventKind::Message,
        channel_id,
        thread_id,
        message_id,
        revision: 0,
        author_id: Some(7),
        author_name: Some("alice".into()),
        is_self: false,
        text: format!("message {message_id}"),
        created_at: OffsetDateTime::UNIX_EPOCH,
        raw: serde_json::json!({}),
    }
}
