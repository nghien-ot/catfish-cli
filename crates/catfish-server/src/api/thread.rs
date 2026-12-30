use axum::{
    Json,
    extract::{Path, State},
};
use catfish_proto::discord::{NewThread, Opened};
use twilight_http::error::ErrorType;
use twilight_model::id::Id;

use super::{AppState, error::ApiError};
use crate::{discord::is_hidden, store::Route};

/// Opens a thread on a message, or returns the one it has. Discord gives the
/// thread the ID of its message.
pub async fn open(
    State(state): State<AppState>,
    Path((channel, message)): Path<(i64, i64)>,
    Json(thread): Json<NewThread>,
) -> Result<Json<Opened>, ApiError> {
    let id = |raw: i64| u64::try_from(raw).ok().and_then(Id::new_checked);
    let (Some(target), Some(on)) = (id(channel), id(message)) else {
        return Err(not_found(channel, message));
    };
    let parent = Route {
        channel_id: channel,
        thread_id: None,
    };
    if state.bot.route(target).await? != Some(parent) {
        return Err(not_found(channel, message));
    }
    let opened = Opened {
        thread: message.to_string(),
    };
    let wanted = Route {
        channel_id: channel,
        thread_id: Some(message),
    };
    if state.bot.route(on).await? == Some(wanted) {
        return Ok(Json(opened));
    }

    let http = &state.bot.http;
    let request = http.create_thread_from_message(target, on.cast(), &thread.name);
    match request.await {
        Ok(response) => {
            state.bot.save_channel(&response.model().await?).await?;
            Ok(Json(opened))
        }
        Err(error) if matches!(error.kind(), ErrorType::Validation) => Err(ApiError::BadRequest(
            "Discord allows 1 to 100 characters per thread name".into(),
        )),
        Err(error) if is_hidden(&error) => Err(not_found(channel, message)),
        Err(error) => Err(error.into()),
    }
}

fn not_found(channel: i64, message: i64) -> ApiError {
    ApiError::NotFound(format!(
        "the bot sees no message {message} in channel {channel}, or may not open threads there"
    ))
}
