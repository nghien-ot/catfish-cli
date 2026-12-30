use std::{env, sync::Arc};

use anyhow::Context as _;
use catfish_server::{
    api::{AppState, Tokens, router},
    discord::{Bot, listen},
    store::MIGRATOR,
};
use sqlx::PgPool;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();
    if rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .is_err()
    {
        anyhow::bail!("TLS was already set up");
    }

    let tokens = Arc::new(Tokens::parse(&var("CATFISH_TOKENS")?)?);
    let discord_token = var("DISCORD_TOKEN")?;
    let pool = PgPool::connect(&var("DATABASE_URL")?)
        .await
        .context("no database")?;
    MIGRATOR.run(&pool).await?;
    let bot = Bot::connect(pool, discord_token.clone()).await?;

    let listener = TcpListener::bind("0.0.0.0:8080").await?;
    let app = router(AppState {
        bot: bot.clone(),
        tokens,
    });
    tracing::info!("listening on port 8080");
    // Both run forever. If one ends, exit so that the container restarts.
    tokio::select! {
        result = async { axum::serve(listener, app).await } => Ok(result?),
        result = listen(&bot, discord_token) => result,
    }
}

fn var(name: &str) -> anyhow::Result<String> {
    env::var(name).with_context(|| format!("{name} is not set"))
}
