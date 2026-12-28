mod archived;
mod backfill;
mod channels;
mod convert;
mod ingest;
mod text;

use std::sync::Arc;

use sqlx::PgPool;
use twilight_http::error::{Error, ErrorType};
use twilight_model::id::{Id, marker::UserMarker};

pub use archived::archived_threads;
pub use backfill::backfill_guild;
pub use convert::{delete_event, edit_event, message_event, snowflake};
pub use ingest::handle;

/// What it takes to turn Discord data into stored events.
#[derive(Clone)]
pub struct Bot {
    pub pool: PgPool,
    pub http: Arc<twilight_http::Client>,
    /// The bot's own user, to mark its messages.
    pub me: Id<UserMarker>,
}

/// True if the bot may not see something, or it is gone. Retrying cannot help.
fn is_hidden(error: &Error) -> bool {
    matches!(error.kind(), ErrorType::Response { status, .. } if matches!(status.get(), 403 | 404))
}
