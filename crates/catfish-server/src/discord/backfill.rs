use twilight_model::{
    channel::{Channel, ChannelType},
    guild::Guild,
    id::Id,
};

use super::{Bot, archived::archived_threads, is_hidden, message_event, snowflake};
use crate::store::{append_in, backfilled_to, route, set_backfilled};

const PAGE: u16 = 100;

/// Fetches what was posted while the bot was away, in every channel and thread.
///
/// Call it after the gateway connected: newer messages then arrive live, and
/// storing a message twice has no effect. Edits and deletes cannot be recovered.
pub async fn backfill_guild(bot: &Bot, guild: &Guild) -> anyhow::Result<()> {
    for channel in guild.channels.iter().chain(&guild.threads) {
        if has_messages(channel.kind) {
            backfill_channel(bot, channel).await?;
        }
        if has_threads(channel.kind) {
            for thread in archived_threads(bot, channel.id).await? {
                bot.save_channel(&thread).await?;
                let stored = backfilled_to(&bot.pool, snowflake(thread.id)).await?;
                if thread
                    .last_message_id
                    .is_none_or(|last| snowflake(last) > stored)
                {
                    backfill_channel(bot, &thread).await?;
                }
            }
        }
    }
    Ok(())
}

async fn backfill_channel(bot: &Bot, channel: &Channel) -> anyhow::Result<()> {
    let id = snowflake(channel.id);
    let Some(route) = route(&bot.pool, id).await? else {
        return Ok(());
    };
    let mut last = backfilled_to(&bot.pool, id).await?;
    loop {
        let after = Id::new(last.max(1).cast_unsigned());
        let request = bot
            .http
            .channel_messages(channel.id)
            .after(after)
            .limit(PAGE);
        let mut messages = match request.await {
            Ok(response) => response.model().await?,
            Err(error) if is_hidden(&error) => {
                tracing::warn!(%channel.id, "cannot read the history of a channel");
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        // Discord sends the newest first.
        messages.sort_by_key(|message| message.id);
        let Some(newest) = messages.last() else {
            return Ok(());
        };
        last = snowflake(newest.id);

        let mut tx = bot.pool.begin().await?;
        for message in &messages {
            append_in(&mut tx, &message_event(message, route, bot.me)).await?;
        }
        set_backfilled(&mut tx, id, last).await?;
        tx.commit().await?;
        if messages.len() < usize::from(PAGE) {
            return Ok(());
        }
    }
}

fn has_messages(kind: ChannelType) -> bool {
    use ChannelType::{GuildAnnouncement, GuildStageVoice, GuildText, GuildVoice};
    kind.is_thread()
        || matches!(
            kind,
            GuildText | GuildAnnouncement | GuildVoice | GuildStageVoice
        )
}

fn has_threads(kind: ChannelType) -> bool {
    use ChannelType::{GuildAnnouncement, GuildForum, GuildMedia, GuildText};
    matches!(
        kind,
        GuildText | GuildAnnouncement | GuildForum | GuildMedia
    )
}
