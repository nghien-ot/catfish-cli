use twilight_http::{Response, error::Error};
use twilight_model::{
    channel::{Channel, thread::ThreadsListing},
    id::{Id, marker::ChannelMarker},
};

use super::{Bot, is_hidden};

const PAGE: u64 = 100;

/// Archived threads, which the gateway does not send on connect. Includes the
/// private ones the bot was added to.
pub async fn archived_threads(
    bot: &Bot,
    parent: Id<ChannelMarker>,
) -> anyhow::Result<Vec<Channel>> {
    let mut found = vec![];

    let mut before = None::<String>;
    loop {
        let mut request = bot.http.public_archived_threads(parent).limit(PAGE);
        if let Some(before) = &before {
            request = request.before(before);
        }
        let (threads, more) = page(request.await).await?;
        // Sorted by archive time, newest first.
        before = threads
            .last()
            .and_then(|thread| thread.thread_metadata.as_ref())
            .map(|metadata| metadata.archive_timestamp.iso_8601().to_string())
            // Twilight does not encode the query, and a plain "+" means a space.
            .map(|time| time.replace("+00:00", "Z"));
        found.extend(threads);
        if !more || before.is_none() {
            break;
        }
    }

    let mut before = None;
    loop {
        let mut request = bot.http.joined_private_archived_threads(parent).limit(PAGE);
        if let Some(before) = before {
            request = request.before(before);
        }
        let (threads, more) = page(request.await).await?;
        before = threads.last().map(|thread| thread.id);
        found.extend(threads);
        if !more || before.is_none() {
            return Ok(found);
        }
    }
}

/// The threads, and whether more follow. Nothing if the bot may not list them.
async fn page(
    result: Result<Response<ThreadsListing>, Error>,
) -> anyhow::Result<(Vec<Channel>, bool)> {
    match result {
        Ok(response) => {
            let listing = response.model().await?;
            Ok((listing.threads, listing.has_more.unwrap_or(false)))
        }
        Err(error) if is_hidden(&error) => Ok((vec![], false)),
        Err(error) => Err(error.into()),
    }
}
