mod auth;
mod error;
mod events;

use std::sync::Arc;

use axum::{Router, middleware, routing::get};
use sqlx::PgPool;

pub use auth::Tokens;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub tokens: Arc<Tokens>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/discord/channels/{channel}/events", get(events::list))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth::require_token,
        ))
        .route("/health", get(|| async { "ok" }))
        .with_state(state)
}
