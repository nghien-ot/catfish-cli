use axum::{
    Json,
    extract::{Path, State},
};
use catfish_proto::discord::{Posted, Reply};
use twilight_http::error::ErrorType;
use twilight_model::{
    channel::message::{AllowedMentions, MentionType},
    id::Id,
};

use super::{AppState, error::ApiError};
use crate::{
    discord::{is_hidden, snowflake},
    store::Route,
};

pub async fn post(
    State(state): State<AppState>,
    Path(channel): Path<i64>,
    Json(reply): Json<Reply>,
) -> Result<Json<Posted>, ApiError> {
    let thread = match &reply.thread {
        Some(thread) => Some(
            thread
                .parse::<i64>()
                .map_err(|_| not_found(channel, &reply))?,
        ),
        None => None,
    };
    // For Discord a thread is a channel of its own.
    let target = u64::try_from(thread.unwrap_or(channel))
        .ok()
        .and_then(Id::new_checked);
    let target = target.ok_or_else(|| not_found(channel, &reply))?;
    let wanted = Route {
        channel_id: channel,
        thread_id: thread,
    };
    if state.bot.route(target).await? != Some(wanted) {
        return Err(not_found(channel, &reply));
    }

    let roles =
        match &reply.ping_role {
            Some(role) => {
                vec![role.parse().map_err(|_| {
                    ApiError::BadRequest(format!("{role} is not a Discord role ID"))
                })?]
            }
            None => Vec::new(),
        };
    let mentions = AllowedMentions {
        parse: vec![MentionType::Users],
        roles,
        ..AllowedMentions::default()
    };
    let request = state.bot.http.create_message(target);
    let request = request
        .content(&reply.text)
        .allowed_mentions(Some(&mentions));
    match request.await {
        Ok(response) => Ok(Json(Posted {
            message: snowflake(response.model().await?.id).to_string(),
        })),
        Err(error) if matches!(error.kind(), ErrorType::Validation) => Err(ApiError::BadRequest(
            "Discord allows 1 to 2000 characters per message".into(),
        )),
        Err(error) if is_hidden(&error) => Err(ApiError::NotFound(format!(
            "the bot may not write in {target}"
        ))),
        Err(error) => Err(error.into()),
    }
}

fn not_found(channel: i64, reply: &Reply) -> ApiError {
    ApiError::NotFound(match &reply.thread {
        Some(thread) => format!("the bot sees no thread {thread} in channel {channel}"),
        None => format!("the bot sees no channel {channel}, or it is a thread"),
    })
}
