#[path = "common/discord.rs"]
mod discord;

use catfish_proto::discord::EventKind;
use catfish_server::{
    discord::{edit_event, message_event},
    store::Route,
};
use discord::message_json;
use serde_json::json;
use twilight_model::{channel::Message, id::Id};

const THREAD: Route = Route {
    channel_id: 123,
    thread_id: Some(456),
};

#[test]
fn keeps_the_thread_and_marks_own_messages() {
    let message: Message = serde_json::from_value(message_json(456, 1, "hi")).unwrap();
    let event = message_event(&message, THREAD, Id::new(7));
    assert_eq!((event.channel_id, event.thread_id), (123, Some(456)));
    assert!(event.is_self);
    assert!(!message_event(&message, THREAD, Id::new(8)).is_self);
}

#[test]
fn text_includes_embeds_and_attachments() {
    let mut json = message_json(456, 1, "");
    json["embeds"] =
        json!([{ "type": "rich", "title": "PR #42 opened", "url": "https://example.com/42" }]);
    json["attachments"] = json!([{ "id": "9", "filename": "log.txt", "size": 1,
        "url": "https://example.com/log.txt", "proxy_url": "https://example.com/p" }]);
    let message: Message = serde_json::from_value(json).unwrap();
    assert_eq!(
        message_event(&message, THREAD, Id::new(8)).text,
        "PR #42 opened\nhttps://example.com/42\n[log.txt] https://example.com/log.txt"
    );
}

#[test]
fn only_a_changed_text_is_an_edit() {
    let mut json = message_json(456, 1, "v2");
    let preview: Message = serde_json::from_value(json.clone()).unwrap();
    assert!(edit_event(&preview, THREAD, Id::new(8)).is_none());

    json["edited_timestamp"] = json!("2026-01-02T03:05:00.000000+00:00");
    let edited: Message = serde_json::from_value(json).unwrap();
    let event = edit_event(&edited, THREAD, Id::new(8)).unwrap();
    assert_eq!((event.kind, event.text.as_str()), (EventKind::Edit, "v2"));
    assert!(event.revision > 0);
}
