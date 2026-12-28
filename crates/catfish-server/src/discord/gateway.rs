use std::time::Duration;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt as _};
use twilight_model::{gateway::payload::incoming::GuildCreate, guild::Guild};

use super::{Bot, backfill_guild, handle};

const INTENTS: Intents = Intents::GUILDS
    .union(Intents::GUILD_MESSAGES)
    .union(Intents::MESSAGE_CONTENT);
const EVENTS: EventTypeFlags = EventTypeFlags::GUILD_CREATE
    .union(EventTypeFlags::CHANNEL_CREATE)
    .union(EventTypeFlags::CHANNEL_UPDATE)
    .union(EventTypeFlags::THREAD_CREATE)
    .union(EventTypeFlags::THREAD_UPDATE)
    .union(EventTypeFlags::THREAD_LIST_SYNC)
    .union(EventTypeFlags::GUILD_MESSAGES);
const BACKFILL_RETRY: Duration = Duration::from_secs(30);

/// Stores events until Discord refuses the bot or the database fails.
///
/// An error must stop the server: after a restart the backfill fetches the
/// event that could not be stored, while continuing would lose it.
pub async fn listen(bot: &Bot, token: String) -> anyhow::Result<()> {
    let (guilds, queue) = unbounded_channel();
    tokio::try_join!(store_events(bot, token, guilds), run_backfills(bot, queue))?;
    Ok(())
}

async fn store_events(
    bot: &Bot,
    token: String,
    guilds: UnboundedSender<Guild>,
) -> anyhow::Result<()> {
    let mut shard = Shard::new(ShardId::ONE, token, INTENTS);
    while let Some(event) = shard.next_event(EVENTS).await {
        let event = match event {
            Ok(event) => event,
            // The shard reconnects by itself.
            Err(error) => {
                tracing::warn!(?error, "gateway error");
                continue;
            }
        };
        handle(bot, &event).await?;
        // Sent for each server when a new session starts. A resumed session
        // gets the missed events from Discord instead.
        if let Event::GuildCreate(guild) = event
            && let GuildCreate::Available(guild) = *guild
        {
            guilds.send(guild)?;
        }
    }
    anyhow::bail!("Discord refused the bot: check its token and the Message Content intent")
}

async fn run_backfills(bot: &Bot, mut queue: UnboundedReceiver<Guild>) -> anyhow::Result<()> {
    while let Some(guild) = queue.recv().await {
        while let Err(error) = backfill_guild(bot, &guild).await {
            tracing::error!(?error, guild = %guild.id, "backfill failed, trying again");
            tokio::time::sleep(BACKFILL_RETRY).await;
        }
        tracing::info!(guild = %guild.id, "backfill done");
    }
    Ok(())
}
