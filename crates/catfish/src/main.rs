mod cli;
mod discord;

use clap::Parser;

fn main() -> anyhow::Result<()> {
    match cli::Cli::parse().command {
        cli::Command::Discord(args) => discord::run(args),
    }
}
