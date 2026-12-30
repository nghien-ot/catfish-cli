mod auth;
mod error;
mod events;
mod reply;

use std::sync::Arc;

use axum::{
    Router, middleware,
    routing::{get, post},
};

pub use auth::Tokens;

use crate::discord::Bot;

#[derive(Clone)]
pub struct AppState {
    pub bot: Bot,
    pub tokens: Arc<Tokens>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/discord/channels/{channel}/events", get(events::list))
        .route("/v1/discord/channels/{channel}/messages", post(reply::post))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_token,
        ))
        .route("/health", get(|| async { "ok" }))
        .with_state(state)
}
