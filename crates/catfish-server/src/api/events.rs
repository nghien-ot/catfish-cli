use axum::{
    Json,
    extract::{Path, Query, State},
};
use catfish_proto::discord::Event;
use serde::Deserialize;

use super::{AppState, error::ApiError};
use crate::store::{Route, events_after, route};

#[derive(Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    after: i64,
}

pub async fn list(
    State(state): State<AppState>,
    Path(channel): Path<i64>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<Event>>, ApiError> {
    // An empty list would hide a mistyped ID from the caller forever.
    match route(&state.bot.pool, channel).await? {
        None => Err(ApiError::NotFound(format!(
            "the bot cannot see channel {channel}"
        ))),
        Some(Route {
            channel_id,
            thread_id: Some(_),
        }) => Err(ApiError::NotFound(format!(
            "{channel} is a thread, use its channel {channel_id}"
        ))),
        Some(_) => Ok(Json(
            events_after(&state.bot.pool, channel, query.after).await?,
        )),
    }
}
