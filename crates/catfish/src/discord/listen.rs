use std::{io::Write, time::Duration};

use catfish_proto::discord::MAX_EVENTS;
use serde::Serialize;
use serde_json::json;

use super::{
    args::ListenArgs,
    client::{Client, ClientError},
};

pub const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Prints events as JSON lines until a full page arrives or the server refuses.
///
/// A full page means more may be waiting. Stopping there lets the agent handle
/// 100 events before it asks for the next ones.
pub async fn listen(
    client: &Client,
    args: &ListenArgs,
    interval: Duration,
    out: &mut impl Write,
) -> anyhow::Result<()> {
    let mut cursor = args.from_cursor;
    let mut online = true;
    loop {
        match client.events(args.channel.get(), cursor).await {
            Ok(events) => {
                if !online {
                    print(out, &json!({ "status": "online" }))?;
                    online = true;
                }
                for event in &events {
                    print(out, event)?;
                    cursor = event.cursor;
                }
                if events.len() as i64 >= MAX_EVENTS {
                    return print(out, &json!({ "more": true, "next_cursor": cursor }));
                }
            }
            Err(ClientError::Temporary(error)) => {
                if online {
                    print(out, &json!({ "status": "offline", "error": error }))?;
                    online = false;
                }
            }
            Err(ClientError::Fatal(error)) => return Err(anyhow::anyhow!(error)),
        }
        tokio::time::sleep(interval).await;
    }
}

/// Flushes each line, otherwise a pipe would hold events back.
fn print(out: &mut impl Write, line: &impl Serialize) -> anyhow::Result<()> {
    writeln!(out, "{}", serde_json::to_string(line)?)?;
    Ok(out.flush()?)
}

#[cfg(test)]
#[path = "listen_tests.rs"]
mod tests;
