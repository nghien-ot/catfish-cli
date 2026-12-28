pub mod auth;
pub mod error;

use std::sync::Arc;

use axum::{Router, routing::get};
use sqlx::PgPool;

pub use auth::Tokens;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub tokens: Arc<Tokens>,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .with_state(state)
}
