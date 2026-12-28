use time::macros::datetime;

use super::{Event, EventKind};

fn event(thread: Option<&str>) -> Event {
    Event {
        cursor: 42,
        kind: EventKind::Message,
        channel: "123".into(),
        thread: thread.map(Into::into),
        message: "9007199254740993".into(),
        author_id: Some("7".into()),
        author: Some("alice".into()),
        is_self: false,
        text: "hi".into(),
        at: datetime!(2026-01-02 03:04:05 UTC),
    }
}

#[test]
fn thread_message_keeps_its_parent_channel() {
    let json = serde_json::to_string(&event(Some("456"))).unwrap();
    assert_eq!(
        json,
        r#"{"cursor":42,"kind":"message","channel":"123","thread":"456","message":"9007199254740993","author_id":"7","author":"alice","self":false,"text":"hi","at":"2026-01-02T03:04:05Z"}"#
    );
}

#[test]
fn channel_message_has_no_thread_field() {
    let json = serde_json::to_string(&event(None)).unwrap();
    assert!(!json.contains("thread"));
    assert_eq!(serde_json::from_str::<Event>(&json).unwrap(), event(None));
}
