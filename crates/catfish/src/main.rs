mod cli;
mod discord;

use clap::Parser;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    match cli::Cli::parse().command {
        cli::Command::Discord(args) => discord::run(args).await,
    }
}
