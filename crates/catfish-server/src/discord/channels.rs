use twilight_model::{
    channel::Channel,
    id::{Id, marker::ChannelMarker},
};

use super::{Bot, is_hidden, snowflake};
use crate::store::{Route, route, upsert_channel};

impl Bot {
    pub async fn save_channels(&self, channels: &[Channel]) -> sqlx::Result<()> {
        for channel in channels {
            self.save_channel(channel).await?;
        }
        Ok(())
    }

    pub async fn save_channel(&self, channel: &Channel) -> sqlx::Result<()> {
        // The parent of a normal channel is its category, which is not a route.
        let parent = channel.parent_id.filter(|_| channel.kind.is_thread());
        let name = channel.name.as_deref().unwrap_or_default();
        upsert_channel(
            &self.pool,
            snowflake(channel.id),
            parent.map(snowflake),
            name,
        )
        .await
    }

    /// Asks Discord about channels not seen yet, such as a thread that was
    /// archived when the bot connected. `None` if the bot cannot see it.
    pub async fn route(&self, id: Id<ChannelMarker>) -> anyhow::Result<Option<Route>> {
        if let Some(known) = route(&self.pool, snowflake(id)).await? {
            return Ok(Some(known));
        }
        match self.http.channel(id).await {
            Ok(response) => self.save_channel(&response.model().await?).await?,
            Err(error) if is_hidden(&error) => {
                tracing::warn!(%id, "the bot cannot see a channel");
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        }
        Ok(route(&self.pool, snowflake(id)).await?)
    }
}
