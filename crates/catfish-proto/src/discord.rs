use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Most events a client can get in one request.
pub const MAX_EVENTS: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Message,
    Edit,
    Delete,
}

/// Something that happened in a channel or one of its threads.
///
/// IDs are strings because Discord IDs do not fit in a JSON number safely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    pub cursor: i64,
    pub kind: EventKind,
    pub channel: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// True when catfish itself wrote the message.
    #[serde(rename = "self")]
    pub is_self: bool,
    pub text: String,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

/// A message to post. Goes to the channel itself without a `thread`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reply {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<String>,
    /// The only role that the text may ping.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ping_role: Option<String>,
    pub text: String,
}

/// A thread to open on a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewThread {
    pub name: String,
}

/// The ID of an opened thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opened {
    pub thread: String,
}

/// The ID of a posted message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Posted {
    pub message: String,
}

#[cfg(test)]
#[path = "discord_tests.rs"]
mod tests;
