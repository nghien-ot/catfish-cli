use twilight_gateway::Event;
use twilight_model::{
    gateway::payload::incoming::GuildCreate,
    id::{
        Id,
        marker::{ChannelMarker, MessageMarker},
    },
};

use super::{Bot, delete_event, edit_event, message_event};
use crate::store::append;

/// Stores what one gateway event says.
pub async fn handle(bot: &Bot, event: &Event) -> anyhow::Result<()> {
    match event {
        Event::GuildCreate(guild) => {
            if let GuildCreate::Available(guild) = &**guild {
                bot.save_channels(&guild.channels).await?;
                bot.save_channels(&guild.threads).await?;
            }
        }
        Event::ChannelCreate(channel) => bot.save_channel(channel).await?,
        Event::ChannelUpdate(channel) => bot.save_channel(channel).await?,
        Event::ThreadCreate(thread) => bot.save_channel(thread).await?,
        Event::ThreadUpdate(thread) => bot.save_channel(thread).await?,
        Event::ThreadListSync(sync) => bot.save_channels(&sync.threads).await?,
        Event::MessageCreate(message) => {
            if let Some(route) = bot.route(message.channel_id).await? {
                append(&bot.pool, &message_event(message, route, bot.me)).await?;
            }
        }
        Event::MessageUpdate(message) => {
            if let Some(route) = bot.route(message.channel_id).await?
                && let Some(edit) = edit_event(message, route, bot.me)
            {
                append(&bot.pool, &edit).await?;
            }
        }
        Event::MessageDelete(gone) => bot.delete(gone.channel_id, &[gone.id]).await?,
        Event::MessageDeleteBulk(gone) => bot.delete(gone.channel_id, &gone.ids).await?,
        _ => {}
    }
    Ok(())
}

impl Bot {
    async fn delete(
        &self,
        channel: Id<ChannelMarker>,
        messages: &[Id<MessageMarker>],
    ) -> anyhow::Result<()> {
        if let Some(route) = self.route(channel).await? {
            for id in messages {
                append(&self.pool, &delete_event(*id, route)).await?;
            }
        }
        Ok(())
    }
}
