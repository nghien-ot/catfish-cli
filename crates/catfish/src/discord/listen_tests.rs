use std::{num::NonZeroU64, ops::RangeInclusive, time::Duration};

use serde_json::{Value, json};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::query_param};

use super::{Client, ListenArgs, listen};

fn page(cursors: RangeInclusive<i64>) -> ResponseTemplate {
    let event = |cursor| {
        json!({ "cursor": cursor, "kind": "message", "channel": "123", "message": "1",
                "self": false, "text": "two\nlines", "at": "2026-01-02T03:04:05Z" })
    };
    ResponseTemplate::new(200).set_body_json(cursors.map(event).collect::<Vec<_>>())
}

/// Answers one request that asks for events after `after`.
async fn once(server: &MockServer, after: &str, response: ResponseTemplate) {
    let mock = Mock::given(query_param("after", after)).respond_with(response);
    mock.up_to_n_times(1).expect(1).mount(server).await;
}

async fn run(server: &MockServer, from_cursor: i64) -> (anyhow::Result<()>, Vec<Value>) {
    let client = Client::new(server.uri(), "token".into()).unwrap();
    let args = ListenArgs {
        channel: NonZeroU64::new(123).unwrap(),
        from_cursor,
    };
    let mut out = vec![];
    let result = listen(&client, &args, Duration::ZERO, &mut out).await;
    let lines = String::from_utf8(out).unwrap();
    (result, lines.lines().map(|l| l.parse().unwrap()).collect())
}

#[tokio::test]
async fn stops_after_a_full_page() {
    let server = MockServer::start().await;
    once(&server, "0", page(1..=100)).await;

    let (result, lines) = run(&server, 0).await;
    assert!(result.is_ok());
    assert_eq!(lines.len(), 101);
    assert_eq!(lines[100], json!({ "more": true, "next_cursor": 100 }));
}

#[tokio::test]
async fn keeps_its_cursor_through_an_outage() {
    let server = MockServer::start().await;
    once(&server, "7", page(8..=9)).await;
    once(&server, "9", ResponseTemplate::new(502)).await;
    once(&server, "9", ResponseTemplate::new(502)).await;
    once(&server, "9", page(10..=10)).await;
    once(&server, "10", ResponseTemplate::new(401)).await;

    let (result, lines) = run(&server, 7).await;
    assert!(result.unwrap_err().to_string().contains("401"));
    let seen: Vec<_> = lines
        .iter()
        .map(|l| l.get("cursor").or(l.get("status")).unwrap())
        .collect();
    assert_eq!(
        seen,
        [
            &json!(8),
            &json!(9),
            &json!("offline"),
            &json!("online"),
            &json!(10)
        ]
    );
}
