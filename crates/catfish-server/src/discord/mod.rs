mod archived;
mod backfill;
mod channels;
mod convert;
mod gateway;
mod ingest;
mod text;

use std::sync::Arc;

use anyhow::Context as _;
use sqlx::PgPool;
use twilight_http::{
    api_error::ApiError,
    error::{Error, ErrorType},
};
use twilight_model::{
    channel::message::{AllowedMentions, MentionType},
    id::{Id, marker::UserMarker},
};

pub use archived::archived_threads;
pub use backfill::backfill_guild;
pub use convert::{delete_event, edit_event, message_event, snowflake};
pub use gateway::listen;
pub use ingest::handle;

/// What it takes to turn Discord data into stored events.
#[derive(Clone)]
pub struct Bot {
    pub pool: PgPool,
    pub http: Arc<twilight_http::Client>,
    /// The bot's own user, to mark its messages.
    pub me: Id<UserMarker>,
}

impl Bot {
    /// Logs in, which also checks the token.
    pub async fn connect(pool: PgPool, token: String) -> anyhow::Result<Self> {
        // Agents write the text, so it must not be able to ping everyone.
        let mentions = AllowedMentions {
            parse: vec![MentionType::Users],
            ..AllowedMentions::default()
        };
        let http = twilight_http::Client::builder()
            .token(token)
            .default_allowed_mentions(mentions)
            .build();
        let user = http.current_user().await.context("Discord login failed")?;
        let me = user.model().await?.id;
        let http = Arc::new(http);
        Ok(Self { pool, http, me })
    }
}

/// True if the bot may not see something, or it is gone. Retrying cannot help.
pub(crate) fn is_hidden(error: &Error) -> bool {
    // Discord answers 400, not 404, when a thread is opened on a missing message.
    const UNKNOWN_MESSAGE: u64 = 10008;
    let ErrorType::Response { status, error, .. } = error.kind() else {
        return false;
    };
    matches!(status.get(), 403 | 404)
        || matches!(error, ApiError::General(general) if general.code == UNKNOWN_MESSAGE)
}
